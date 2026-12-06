<script setup lang="ts">
import { withBase } from 'vitepress'
import { onBeforeUnmount, onMounted, ref } from 'vue'

/** The section's footer: every guide, the project's links, and the rest of erag.in. */
defineProps<{ compact?: boolean }>()

const repository = 'https://github.com/eramitgupta/laravel-pwa'

type Link = { text: string; href: string; external?: boolean; site?: boolean }

const guide = (text: string, page: string): Link => ({ text, href: withBase(page) })
const external = (text: string, href: string): Link => ({ text, href, external: true })
// Pages of erag.in outside this section: plain page loads, not this section's router.
const site = (text: string, href: string): Link => ({ text, href, site: true })

const groups: { title: string; links: Link[] }[] = [
  {
    title: 'Docs',
    links: [
      guide('Overview', '/'),
      guide('Introduction', '/introduction.html'),
      guide('Installation', '/installation.html'),
      guide('Configuration', '/configuration.html'),
    ],
  },
  {
    title: 'Usage',
    links: [
      guide('Blade directives', '/directives.html'),
      guide('Install and offline', '/install-prompt.html'),
      guide('PWA facade', '/facade.html'),
      guide('Logo upload', '/logo-upload.html'),
      guide('Frameworks', '/frameworks.html'),
    ],
  },
  {
    title: 'Help',
    links: [
      guide('Contributing', '/contributing.html'),
      external('Report an issue', `${repository}/issues`),
    ],
  },
  {
    title: 'Project',
    links: [
      external('GitHub', repository),
      external('Packagist', 'https://packagist.org/packages/erag/laravel-pwa'),
      external('Releases', `${repository}/releases`),
      external('Security policy', `${repository}/blob/main/SECURITY.md`),
    ],
  },
  {
    title: 'Web platform',
    links: [
      external('Web app manifest', 'https://developer.mozilla.org/en-US/docs/Web/Progressive_web_apps/Manifest'),
      external('Service Worker API', 'https://developer.mozilla.org/en-US/docs/Web/API/Service_Worker_API'),
      external('Laravel Blade', 'https://laravel.com/docs/blade'),
    ],
  },
  {
    title: 'ERAG',
    links: [
      site('Laravel PWA for Rust', '/laravel-rust-pwa/'),
      site('All packages', '/'),
      site('Blog', '/blog/'),
      site('About', '/about.html'),
      site('Contact', '/contact.html'),
    ],
  },
]

const year = new Date().getFullYear()

// The arrow stays on the same line as the link's last word.
const head = (text: string) => text.slice(0, text.lastIndexOf(' ') + 1)
const tail = (text: string) => text.slice(text.lastIndexOf(' ') + 1)

/* The closing word types itself out once, the first time it scrolls into view. */
const word = 'PwaHead'
const wordEl = ref<HTMLElement | null>(null)
const typed = ref(true)
let observer: IntersectionObserver | null = null

onMounted(() => {
  if (!wordEl.value || window.matchMedia('(prefers-reduced-motion: reduce)').matches) return
  if (wordEl.value.getBoundingClientRect().top < window.innerHeight) return
  typed.value = false
  observer = new IntersectionObserver((entries) => {
    if (entries.some((entry) => entry.isIntersecting)) {
      typed.value = true
      observer?.disconnect()
    }
  }, { threshold: 0.4 })
  observer.observe(wordEl.value)
})

onBeforeUnmount(() => observer?.disconnect())

const toTop = () => window.scrollTo({ top: 0, behavior: window.matchMedia('(prefers-reduced-motion: reduce)').matches ? 'auto' : 'smooth' })
</script>

<template>
  <footer class="rd-footer" :class="{ 'is-compact': compact }">
    <div class="rd-footer-inner">
      <div class="rd-footer-top">
        <div class="rd-footer-brand">
          <a class="rd-footer-logo" :href="withBase('/')">
            <svg class="rd-footer-mark" viewBox="0 0 28 28" fill="none" aria-hidden="true">
              <rect x="4.75" y="2.75" width="13" height="22.5" rx="2.75" class="ink" />
              <path d="M9.25 6h4" class="ink" />
              <circle cx="20" cy="18.5" r="6.25" class="shield" />
              <path d="M20 15.4v5.3M17.75 18.6 20 20.85l2.25-2.25" class="tick" />
            </svg>
            <span>Laravel PWA</span>
            <span class="rd-title-tag">for PHP</span>
          </a>
          <p>
            Make a Laravel application an installable Progressive Web App: a web app manifest, a service
            worker, an offline page and an install button, from two Blade directives.
          </p>
          <a class="rd-footer-live" :href="withBase('/installation.html#requirements')">
            <span class="rd-pulse" aria-hidden="true"></span>
            Laravel 8 to 13, on PHP 8.0 or newer
          </a>
        </div>

        <nav class="rd-footer-links" aria-label="Footer">
          <div v-for="group in groups" :key="group.title" class="rd-footer-group">
            <p class="rd-footer-heading">{{ group.title }}</p>
            <ul>
              <li v-for="link in group.links" :key="link.text">
                <a v-if="link.external" :href="link.href" target="_blank" rel="noopener">{{ head(link.text) }}<span class="rd-nowrap">{{ tail(link.text) }}<span class="rd-out" aria-hidden="true">↗</span></span></a>
                <a v-else-if="link.site" :href="link.href" target="_self">{{ link.text }}</a>
                <a v-else :href="link.href">{{ link.text }}</a>
              </li>
            </ul>
          </div>
        </nav>
      </div>

      <p v-if="!compact" ref="wordEl" class="rd-footer-word" :class="{ 'is-typed': typed }" aria-hidden="true">
        <span class="rd-footer-call" :style="{ '--i': 0 }">@</span><span v-for="(char, index) in word" :key="index" :style="{ '--i': index + 1 }">{{ char }}</span>
      </p>

      <div class="rd-footer-bottom">
        <p>MIT License © {{ year }} <a href="https://github.com/eramitgupta" target="_blank" rel="noopener">Er Amit Gupta</a></p>
        <p class="rd-footer-legal">
          <a href="/privacy-policy.html" target="_self">Privacy</a>
          <a href="/terms-and-conditions.html" target="_self">Terms</a>
          <a href="#" class="rd-top" @click.prevent="toTop">Back to top <span aria-hidden="true">↑</span></a>
        </p>
      </div>
    </div>
  </footer>
</template>

<style scoped>
.rd-footer {
  border-top: 1px solid var(--vp-c-divider);
  background: var(--vp-c-bg);
  font-size: 13px;
  line-height: 1.6;
  color: var(--vp-c-text-2);
}

.rd-footer-inner {
  max-width: 1200px;
  margin: 0 auto;
  padding: 72px 40px 32px;
}

.rd-footer-top {
  display: grid;
  grid-template-columns: minmax(0, 4fr) minmax(0, 8fr);
  gap: 48px;
}

.rd-footer-logo {
  display: inline-flex;
  align-items: center;
  gap: 10px;
  font-size: 15px;
  font-weight: 500;
  letter-spacing: -0.015em;
  color: var(--vp-c-text-1);
  text-decoration: none;
}

.rd-footer-mark {
  width: 26px;
  height: 26px;
}

.rd-footer-mark .ink {
  stroke: var(--vp-c-text-1);
  stroke-width: 1.5;
  stroke-linecap: round;
  stroke-linejoin: round;
}

.rd-footer-mark .shield {
  fill: var(--vp-c-brand-1);
  stroke: var(--vp-c-bg);
  stroke-width: 1.75;
  stroke-linejoin: round;
}

.rd-footer-mark .tick {
  stroke: var(--vp-c-bg);
  stroke-width: 1.5;
  stroke-linecap: round;
  stroke-linejoin: round;
}

.rd-footer-brand p {
  max-width: 340px;
  margin: 16px 0 20px;
}

.rd-footer-live {
  display: inline-flex;
  align-items: center;
  gap: 10px;
  font-family: var(--vp-font-family-mono);
  font-size: 12px;
  color: var(--vp-c-text-2);
  text-decoration: none;
  transition: color 300ms ease-out;
}

.rd-footer-live:hover {
  color: var(--vp-c-text-1);
}

/* A calm "live" dot: the list really is rebuilt every day. */
.rd-pulse {
  position: relative;
  width: 7px;
  height: 7px;
  border-radius: 50%;
  background: var(--rd-live);
}

.rd-pulse::after {
  content: '';
  position: absolute;
  inset: 0;
  border-radius: 50%;
  background: var(--rd-live);
  animation: rd-pulse 2.4s cubic-bezier(0.16, 1, 0.3, 1) infinite;
}

@keyframes rd-pulse {
  from {
    opacity: 0.6;
    transform: scale(1);
  }

  to {
    opacity: 0;
    transform: scale(3);
  }
}

.rd-footer-links {
  display: grid;
  grid-template-columns: repeat(4, minmax(0, 1fr));
  gap: 36px 32px;
}

.rd-footer-heading {
  margin: 0 0 12px;
  font-family: var(--vp-font-family-mono);
  font-size: 11.5px;
  letter-spacing: 0.08em;
  text-transform: uppercase;
  color: var(--vp-c-text-3);
}

.rd-footer-group ul {
  margin: 0;
  padding: 0;
  list-style: none;
}

.rd-footer-group li + li {
  margin-top: 6px;
}

.rd-footer a {
  color: inherit;
  text-decoration: none;
  transition: color 300ms ease-out;
}

.rd-footer-group a:hover,
.rd-footer-bottom a:hover {
  color: var(--vp-c-text-1);
}

.rd-nowrap {
  white-space: nowrap;
}

.rd-out {
  display: inline-block;
  margin-left: 4px;
  font-size: 11px;
  color: var(--vp-c-text-3);
  transition: transform 300ms cubic-bezier(0.16, 1, 0.3, 1);
}

.rd-footer-group a:hover .rd-out {
  transform: translate(2px, -2px);
}

/* The head directive's own name, set large: it types itself out once. Eight characters at 0.6em
   each fill the width at a size of (width / 4.8). */
.rd-footer-word {
  margin: 72px 0 0;
  font-family: var(--vp-font-family-mono);
  font-size: min(168px, calc((100vw - 80px) / 4.8));
  font-weight: 500;
  line-height: 1;
  letter-spacing: -0.04em;
  white-space: nowrap;
  color: var(--rd-word);
  user-select: none;
}

.rd-footer-word span {
  display: inline-block;
  opacity: 0;
  transform: translate3d(0, 12px, 0);
  transition: opacity 420ms cubic-bezier(0.16, 1, 0.3, 1), transform 420ms cubic-bezier(0.16, 1, 0.3, 1);
  transition-delay: calc(var(--i) * 40ms);
}

.rd-footer-word.is-typed span {
  opacity: 1;
  transform: none;
}

.rd-footer-word .rd-footer-call {
  color: var(--vp-c-brand-1);
}

.rd-footer-bottom {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  justify-content: space-between;
  gap: 12px 24px;
  margin-top: 32px;
  padding-top: 20px;
  border-top: 1px solid var(--vp-c-divider);
}

.rd-footer-bottom p {
  margin: 0;
}

.rd-footer-bottom a {
  color: var(--vp-c-text-1);
}

.rd-footer-legal {
  display: flex;
  gap: 20px;
}

.rd-footer-legal a {
  color: var(--vp-c-text-2);
}

.rd-footer a:focus-visible {
  outline: 2px solid var(--vp-c-brand-1);
  outline-offset: 3px;
  border-radius: 4px;
}

/* Guide pages: the footer sits in the text column, under the page links. */
.rd-footer.is-compact {
  margin-top: 64px;
}

.rd-footer.is-compact .rd-footer-inner {
  padding: 48px 0 8px;
}

.rd-footer.is-compact .rd-footer-top {
  grid-template-columns: minmax(0, 1fr);
  gap: 40px;
}

/* Guide pages: three columns fit the text column. */
.rd-footer.is-compact .rd-footer-links {
  grid-template-columns: repeat(3, minmax(0, 1fr));
}

@media (max-width: 960px) {
  .rd-footer-top {
    grid-template-columns: minmax(0, 1fr);
    gap: 40px;
  }
}

@media (max-width: 640px) {
  .rd-footer-inner {
    padding: 56px 16px 28px;
  }

  .rd-footer-links,
  .rd-footer.is-compact .rd-footer-links {
    grid-template-columns: repeat(2, minmax(0, 1fr));
  }

  .rd-footer-word {
    margin-top: 56px;
    font-size: calc((100vw - 32px) / 4.8);
  }
}

@media (prefers-reduced-motion: reduce) {
  .rd-pulse::after {
    animation: none;
  }

  .rd-footer-word span {
    opacity: 1;
    transform: none;
    transition: none;
  }
}
</style>
