import { useRoute } from 'vitepress'
import { nextTick, onMounted, watch } from 'vue'

/**
 * Motion for this section's guide pages: the page fades in after navigation, an indicator slides
 * to the active sidebar item, callouts, code blocks and tables fade in as they scroll into view, and
 * one cursor blinks at the end of the code block in the middle of the screen.
 * Everything animates transform and opacity only, and nothing runs for reduced motion.
 */
export function useSectionMotion() {
  const route = useRoute()

  const reduced = () => window.matchMedia('(prefers-reduced-motion: reduce)').matches

  let revealObserver: IntersectionObserver | null = null
  let indicator: HTMLSpanElement | null = null
  let resizeObserver: ResizeObserver | null = null

  const sidebarNav = () => document.querySelector<HTMLElement>('.VPSidebar nav')

  const placeIndicator = () => {
    const nav = sidebarNav()
    if (!nav) return
    if (!indicator || !nav.contains(indicator)) {
      indicator = document.createElement('span')
      indicator.className = 'rd-sidebar-indicator'
      indicator.setAttribute('aria-hidden', 'true')
      nav.appendChild(indicator)
      resizeObserver?.disconnect()
      resizeObserver = new ResizeObserver(() => placeIndicator())
      resizeObserver.observe(nav)
    }
    const active = nav.querySelector<HTMLElement>('.VPSidebarItem.is-active > .item')
    if (!active || active.offsetParent === null) {
      indicator.classList.remove('is-visible')
      return
    }
    const navRect = nav.getBoundingClientRect()
    const itemRect = active.getBoundingClientRect()
    const height = 6
    const x = itemRect.left - navRect.left - 14
    const y = itemRect.top - navRect.top + (itemRect.height - height) / 2
    indicator.style.transform = `translate3d(${x}px, ${y}px, 0)`
    indicator.classList.add('is-visible')
  }

  const revealBlocks = () => {
    revealObserver?.disconnect()
    if (reduced()) return
    const fold = window.innerHeight
    const blocks = [...document.querySelectorAll<HTMLElement>(
      ".vp-doc .custom-block, .vp-doc div[class*='language-'], .vp-doc table"
    )].filter((block) => block.getBoundingClientRect().top > fold)
    if (!blocks.length) return
    revealObserver = new IntersectionObserver((entries) => {
      for (const entry of entries) {
        if (entry.isIntersecting) {
          entry.target.classList.remove('rd-hidden')
          revealObserver?.unobserve(entry.target)
        }
      }
    }, { rootMargin: '0px 0px -8% 0px', threshold: 0.05 })
    for (const block of blocks) {
      block.classList.add('rd-reveal', 'rd-hidden')
      revealObserver.observe(block)
    }
  }

  // One cursor at a time: the code block that crosses the middle of the screen gets it.
  let caretObserver: IntersectionObserver | null = null
  const watchCarets = () => {
    caretObserver?.disconnect()
    caretObserver = new IntersectionObserver((entries) => {
      for (const entry of entries) {
        if (!entry.isIntersecting) continue
        document.querySelectorAll('.vp-doc .rd-current').forEach((block) => block.classList.remove('rd-current'))
        entry.target.classList.add('rd-current')
      }
    }, { rootMargin: '-45% 0px -45% 0px' })
    document.querySelectorAll(".vp-doc div[class*='language-']").forEach((block) => caretObserver?.observe(block))
  }

  const enterPage = () => {
    if (reduced()) return
    const content = document.querySelector<HTMLElement>('.VPContent')
    if (!content) return
    content.classList.remove('rd-enter')
    void content.offsetWidth
    content.classList.add('rd-enter')
  }

  onMounted(() => {
    placeIndicator()
    revealBlocks()
    watchCarets()
    window.addEventListener('resize', placeIndicator, { passive: true })
  })

  watch(
    () => route.path,
    async () => {
      await nextTick()
      enterPage()
      // The sidebar marks the new active item after the route renders.
      requestAnimationFrame(() => {
        placeIndicator()
        revealBlocks()
        watchCarets()
      })
    }
  )
}
