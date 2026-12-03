<script setup lang="ts">
import { withBase } from 'vitepress'
import { nextTick, onBeforeUnmount, onMounted, ref, watch } from 'vue'
import SiteFooter from './SiteFooter.vue'

const repository = 'https://github.com/eramitgupta/laravel-rust-pwa'
const crate = 'laravel-rust-pwa'
const installCommand = `cargo add ${crate}`
const githubPath = 'M12 2a10 10 0 0 0-3.16 19.49c.5.09.68-.22.68-.48v-1.7c-2.78.6-3.37-1.34-3.37-1.34-.45-1.16-1.11-1.47-1.11-1.47-.91-.62.07-.6.07-.6 1 .07 1.53 1.03 1.53 1.03.9 1.52 2.34 1.08 2.91.83.09-.65.35-1.08.63-1.33-2.22-.25-4.55-1.11-4.55-4.94 0-1.09.39-1.98 1.03-2.68-.1-.25-.45-1.27.1-2.64 0 0 .84-.27 2.75 1.02a9.56 9.56 0 0 1 5 0c1.91-1.29 2.75-1.02 2.75-1.02.55 1.37.2 2.39.1 2.64.64.7 1.03 1.59 1.03 2.68 0 3.84-2.34 4.68-4.57 4.93.36.31.68.92.68 1.85v2.75c0 .27.18.58.69.48A10 10 0 0 0 12 2Z'

/* ---------- Status row: today's values, refreshed from the same sources as the badges ---------- */

const status = ref({ ci: 'CI passing', version: 'v0.0.1' })

const refreshStatus = async () => {
  const read = async (url: string) => {
    const response = await fetch(url)
    if (!response.ok) throw new Error(String(response.status))
    return (await response.json()) as { message?: string }
  }
  try {
    const [ci, version] = await Promise.all([
      read(`https://img.shields.io/github/actions/workflow/status/eramitgupta/${crate}/ci.yml.json?branch=main`),
      read(`https://img.shields.io/crates/v/${crate}.json`),
    ])
    // Only real values replace the ones in the HTML, never "not found" before the first release.
    if (ci.message && /^(passing|failing)$/.test(ci.message)) status.value.ci = `CI ${ci.message}`
    if (version.message && /^v\d/.test(version.message)) status.value.version = version.message
  } catch {
    // Keep the values in the HTML.
  }
}

/* ---------- The scene: what the package serves, and what users see ---------- */

const routes = ['/manifest.json', '/sw.js', '{{ pwa_scripts() }}']

const outcomes = [
  { id: 'install', title: 'Install button', note: 'When the browser offers it' },
  { id: 'offline', title: 'Works offline', note: 'Cached pages, then /offline.html' },
  { id: 'update', title: 'Update bar', note: 'When a new version is ready' },
]

/* ---------- Code panels ---------- */

type PanelKind = 'rust' | 'html' | 'terminal'
type Panel = { id: string; file: string; kind: PanelKind; code: string; copy?: string; highlight?: number }

const escapeHtml = (text: string) => text.replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;')

const rustKeywords = new Set([
  'use', 'pub', 'fn', 'struct', 'async', 'await', 'let', 'mod', 'impl', 'for', 'in', 'return', 'self',
  'crate', 'mut', 'move', 'if', 'else', 'match', 'const', 'static', 'where', 'type', 'as', 'true', 'false',
])

const highlightRust = (line: string) => {
  const token = /(\/\/.*$)|(#!?\[[^\]]*\])|("(?:\\.|[^"\\])*")|([A-Za-z_][A-Za-z0-9_]*!?)|(\s+)|([\s\S])/g
  let html = ''
  let match: RegExpExecArray | null
  while ((match = token.exec(line))) {
    const [text, comment, attribute, string, word] = match
    if (comment) html += `<span class="t-c">${escapeHtml(text)}</span>`
    else if (attribute) html += `<span class="t-a">${escapeHtml(text)}</span>`
    else if (string) html += `<span class="t-s">${escapeHtml(text)}</span>`
    else if (word) {
      const next = line.slice(token.lastIndex).trimStart()[0]
      if (rustKeywords.has(word)) html += `<span class="t-k">${word}</span>`
      else if (word.endsWith('!') || next === '(') html += `<span class="t-f">${word}</span>`
      else if (/^[A-Z]/.test(word)) html += `<span class="t-t">${word}</span>`
      else html += word
    } else html += escapeHtml(text)
  }
  return html
}

/* Tags in the function colour, attributes in the keyword colour, values as strings, and the
   template's {{ … }} expressions in the type colour. */
const highlightHtml = (line: string) => {
  const token = /(\{\{.*?\}\})|(<\/?[A-Za-z!][\w-]*)|(\/?>)|([\w-]+)(?==)|("[^"]*")|([\s\S])/g
  let html = ''
  let match: RegExpExecArray | null
  while ((match = token.exec(line))) {
    const [text, expression, tag, close, attribute, string] = match
    if (expression) html += `<span class="t-t">${escapeHtml(text)}</span>`
    else if (tag || close) html += `<span class="t-f">${escapeHtml(text)}</span>`
    else if (attribute) html += `<span class="t-k">${escapeHtml(text)}</span>`
    else if (string) html += `<span class="t-s">${escapeHtml(text)}</span>`
    else html += escapeHtml(text)
  }
  return html
}

const highlightLine = (panel: Panel, line: string) => {
  switch (panel.kind) {
    case 'rust':
      return highlightRust(line)
    case 'html':
      return highlightHtml(line)
    case 'terminal':
      if (line.startsWith('$ ')) return `<span class="t-p">$</span> ${escapeHtml(line.slice(2))}`
      return `<span class="t-o">${escapeHtml(line)}</span>`
  }
}

// Every example is the one on its guide page, shown once.
const quickStart: { title: string; text: string; link: string; panel: Panel }[] = [
  {
    title: 'Add the crate',
    text: 'cargo add puts it in Cargo.toml. The library is imported as erag_pwa.',
    link: '/installation.html#adding-the-crate',
    panel: { id: 'cargo', file: 'Terminal', kind: 'terminal', code: `$ ${installCommand}`, copy: installCommand },
  },
  {
    title: 'Register the service provider',
    text: "Add PwaServiceProvider in your application's Application::configure(). It adds the routes, the head tags and the pwa_scripts() template function.",
    link: '/installation.html#registering-the-service-provider',
    panel: {
      id: 'provider',
      file: 'src/app.rs',
      kind: 'rust',
      highlight: 6,
      code: `use laravel::Application;
use laravel::foundation::ApplicationBuilder;

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_providers(|providers| {
            providers.add(erag_pwa::PwaServiceProvider);
        })
}`,
    },
  },
  {
    title: 'Print the scripts',
    text: 'Add pwa_scripts() right before </body> in your root view. It prints the install button, the update bar and the service worker registration.',
    link: '/pwa-scripts.html',
    panel: {
      id: 'view',
      file: 'resources/views/app.html',
      kind: 'html',
      highlight: 6,
      code: `<head>
    {{ inertia_head }}
</head>
<body>
    {{ inertia }}

    {{ pwa_scripts() }}
</body>`,
    },
  },
]

const rendered = Object.fromEntries(
  quickStart.map(({ panel }) => [
    panel.id,
    panel.code.split('\n').map((line) => {
      const indent = panel.kind === 'terminal' ? 0 : line.length - line.trimStart().length
      // Long lines may break after :: and . in code, and after / in paths, before anywhere else.
      // Only the text between tags gets break hints, never the tags themselves.
      // One pass, so a hint never lands inside a tag that another hint just added.
      const html = highlightLine(panel, line.slice(indent)).replace(/(<[^>]+>)|([^<]+)/g, (_, tag, text) =>
        tag ?? text.replace(/::|\/(?=[\w-])|([a-z)\]])\.(?=[a-z_])/g, (match: string, before?: string) =>
          match === '::' ? '<span class="nb">::</span><wbr>' : before ? `${before}.<wbr>` : '/<wbr>'
        )
      )
      return { indent, html }
    }),
  ])
)

/* ---------- Features and requirements: a key on the left, its line on the right ---------- */

const features = [
  {
    key: '/manifest.json',
    text: 'A complete web app manifest built from typed settings and PWA_* variables. Members that aren’t set are left out.',
    link: '/manifest-and-icons.html',
    linkText: 'Manifest and icons',
  },
  {
    key: '/sw.js',
    text: 'A service worker with versioned caches: pages from the network first, static files from the cache first, old caches deleted.',
    link: '/service-worker.html',
    linkText: 'Service worker and caching',
  },
  {
    key: '/offline.html',
    text: 'Shown when a page can’t load. It reloads by itself once the connection is back, and you can replace it with your own view.',
    link: '/offline-page.html',
    linkText: 'Offline page',
  },
  {
    key: '{{ pwa_scripts() }}',
    text: 'The install button, the update bar and the service worker registration, with the request’s CSP nonce.',
    link: '/install-button.html',
    linkText: 'Install button',
  },
  {
    key: '<head>',
    text: 'theme-color, the Apple web app tags, a favicon link for each icon, the Apple touch icon and the manifest link.',
    link: '/head-tags.html',
    linkText: 'Head tags',
  },
  {
    key: 'Boot checks',
    text: 'A missing 192x192 or 512x512 icon, or a start_url outside the scope, stops the application with an error that names the setting.',
    link: '/configuration.html#checks-at-boot',
    linkText: 'Configuration',
  },
]

const requirements = [
  { key: 'Rust', text: '1.99 or newer.' },
  { key: 'laravel-rust', text: '0.1, with its minijinja feature, which is on by default.' },
  { key: 'HTTPS', text: 'In production. Browsers only run service workers on secure pages; localhost counts as secure during development.' },
  { key: 'Dependencies', text: 'None beyond laravel-rust and the Rust standard library.' },
]

const sectionNav = [
  { id: 'quick-start', label: 'Quick start' },
  { id: 'features', label: 'Features' },
  { id: 'requirements', label: 'Requirements' },
]
const activeSection = ref('quick-start')

/* ---------- Copy ---------- */

const copied = ref<string | null>(null)

const copy = async (key: string, text: string) => {
  try {
    if (navigator.clipboard?.writeText) {
      await navigator.clipboard.writeText(text)
    } else {
      const textarea = document.createElement('textarea')
      textarea.value = text
      textarea.style.position = 'fixed'
      textarea.style.opacity = '0'
      document.body.appendChild(textarea)
      textarea.select()
      document.execCommand('copy')
      document.body.removeChild(textarea)
    }
    copied.value = key
    setTimeout(() => {
      if (copied.value === key) copied.value = null
    }, 2000)
  } catch {
    copied.value = null
  }
}

/* ---------- Motion ---------- */

const root = ref<HTMLElement | null>(null)
const scene = ref<HTMLElement | null>(null)
const navList = ref<HTMLElement | null>(null)
const dotY = ref(0)
const dotReady = ref(false)
const playing = ref(false)

const observers: IntersectionObserver[] = []
const cleanups: (() => void)[] = []

const onceVisible = (elements: Element[], enter: (element: Element) => void, threshold = 0.12) => {
  const observer = new IntersectionObserver((entries) => {
    for (const entry of entries) {
      if (entry.isIntersecting) {
        observer.unobserve(entry.target)
        enter(entry.target)
      }
    }
  }, { threshold })
  elements.forEach((element) => observer.observe(element))
  observers.push(observer)
}

/* The copper dot in the section nav slides to the active item. */
const placeDot = () => {
  const link = navList.value?.querySelector<HTMLElement>(`a[href="#rh-${activeSection.value}"]`)
  if (!link) return
  dotY.value = link.offsetTop + link.offsetHeight / 2 - 3
  dotReady.value = true
}

watch(activeSection, () => nextTick(placeDot))

const watchSections = () => {
  const sections = sectionNav.map((item) => document.getElementById(`rh-${item.id}`)).filter(Boolean) as HTMLElement[]
  const observer = new IntersectionObserver((entries) => {
    for (const entry of entries) {
      if (entry.isIntersecting) activeSection.value = entry.target.id.replace(/^rh-/, '')
    }
  }, { rootMargin: '-30% 0px -60% 0px' })
  sections.forEach((section) => observer.observe(section))
  observers.push(observer)
}

/* One cursor blinks at a time: in the command or code panel nearest the middle of the screen. */
const caretAt = ref('install')

const watchCarets = () => {
  if (!root.value) return
  const observer = new IntersectionObserver((entries) => {
    for (const entry of entries) {
      if (entry.isIntersecting) caretAt.value = (entry.target as HTMLElement).dataset.caret ?? caretAt.value
    }
  }, { rootMargin: '-45% 0px -45% 0px' })
  root.value.querySelectorAll('[data-caret]').forEach((element) => observer.observe(element))
  observers.push(observer)
}

/* The scene loops only while it's on screen and the tab is visible; reduced motion keeps it still. */
const watchScene = (reduced: boolean) => {
  if (!scene.value || reduced) return
  let visible = false
  const sync = () => {
    playing.value = visible && document.visibilityState !== 'hidden'
  }
  const observer = new IntersectionObserver((entries) => {
    visible = entries.some((entry) => entry.isIntersecting)
    sync()
  })
  observer.observe(scene.value)
  observers.push(observer)
  document.addEventListener('visibilitychange', sync)
  cleanups.push(() => document.removeEventListener('visibilitychange', sync))
}

onMounted(() => {
  refreshStatus()
  watchSections()
  watchCarets()
  placeDot()
  const reduced = window.matchMedia('(prefers-reduced-motion: reduce)').matches
  watchScene(reduced)
  window.addEventListener('resize', placeDot, { passive: true })
  cleanups.push(() => window.removeEventListener('resize', placeDot))
  if (!root.value || reduced) return

  const fold = window.innerHeight
  const blocks = [...root.value.querySelectorAll<HTMLElement>('[data-reveal]')].filter((block) => block.getBoundingClientRect().top > fold)
  blocks.forEach((block) => block.classList.add('rh-hidden'))
  onceVisible(blocks, (block) => block.classList.remove('rh-hidden'))
})

onBeforeUnmount(() => {
  observers.forEach((observer) => observer.disconnect())
  cleanups.forEach((cleanup) => cleanup())
})
</script>


<template>
  <div ref="root" class="rh">
    <!-- Hero -->
    <div class="rh-frame">
      <section class="rh-hero" aria-labelledby="rh-title">
        <div class="rh-hero-text">
          <p class="rh-eyebrow rh-rise">{{ crate }}</p>
          <h1 id="rh-title" class="rh-rise" style="--rh-step: 1">Installable, offline-ready apps for Laravel Rust.</h1>
          <p class="rh-hero-lead rh-rise" style="--rh-step: 2">
            A web app manifest, a service worker, an offline page and an install button for your
            Laravel for Rust application, from one service provider and one line in your root view.
          </p>
          <div class="rh-hero-actions rh-rise" style="--rh-step: 3">
            <a class="rh-button" :href="withBase('/introduction.html')">Get started <span aria-hidden="true">›</span></a>
            <a class="rh-textlink" :href="repository" target="_blank" rel="noopener">
              <svg class="rh-icon is-filled" viewBox="0 0 24 24" aria-hidden="true"><path :d="githubPath" /></svg>
              GitHub
            </a>
          </div>
        </div>
        <div class="rh-install rh-rise" style="--rh-step: 4" data-caret="install" :class="{ 'is-current': caretAt === 'install' }">
          <code><span class="rh-install-prompt" aria-hidden="true">$</span> {{ installCommand }}<span class="rh-caret" aria-hidden="true"></span></code>
          <button
            type="button"
            class="rh-copy"
            :class="{ 'is-copied': copied === 'install' }"
            :aria-label="copied === 'install' ? 'Copied' : 'Copy the install command'"
            @click="copy('install', installCommand)"
          ></button>
        </div>
      </section>
    </div>

    <!-- Scene: the package's routes flow into a phone, which shows the install button, works
         offline and offers an update -->
    <figure
      ref="scene"
      class="rh-scene ph-scene rh-rise"
      :class="{ 'is-playing': playing }"
      style="--rh-step: 4"
      @contextmenu.prevent
      @dragstart.prevent
    >
      <div class="ph-stage">
        <ul class="ph-routes" aria-hidden="true">
          <li v-for="(route, index) in routes" :key="route" :style="{ '--ph-i': index }">
            <code>{{ route }}</code>
            <span class="ph-wire"><i></i></span>
          </li>
        </ul>

        <svg
          class="ph-phone"
          viewBox="0 0 150 290"
          role="img"
          aria-label="A phone running the app. It shows the install button, keeps showing the page with the network off, then offers a new version."
        >
          <rect class="ph-body" x="1.5" y="1.5" width="147" height="287" rx="24" />
          <rect class="ph-soft" x="57" y="11" width="36" height="6" rx="3" />
          <!-- Status row: the signal, on and off -->
          <rect class="ph-soft" x="14" y="24" width="18" height="5" rx="2.5" />
          <g class="ph-wifi-on">
            <path class="ph-stroke" d="M120 27.5a9 9 0 0 1 12 0M122.6 30.4a5 5 0 0 1 6.8 0" />
            <circle class="ph-ink" cx="126" cy="33.2" r="1.4" />
          </g>
          <g class="ph-wifi-off">
            <path class="ph-stroke is-faint" d="M120 27.5a9 9 0 0 1 12 0M122.6 30.4a5 5 0 0 1 6.8 0" />
            <circle class="ph-faint" cx="126" cy="33.2" r="1.4" />
            <path class="ph-stroke is-accent" d="m119.5 23.5 13 12" />
          </g>
          <!-- The app: its bar in the theme colour, a picture and text -->
          <rect class="ph-accent" x="12" y="42" width="126" height="30" rx="7" />
          <rect class="ph-on-accent" x="20" y="51" width="12" height="12" rx="3.5" />
          <rect class="ph-on-accent is-faint" x="38" y="54" width="46" height="6" rx="3" />
          <rect class="ph-soft" x="12" y="82" width="126" height="66" rx="7" />
          <path class="ph-faint" d="M20 138l22-24 16 16 10-9 24 17Z" />
          <circle class="ph-faint" cx="112" cy="100" r="7" />
          <rect class="ph-soft" x="12" y="158" width="104" height="6" rx="3" />
          <rect class="ph-soft" x="12" y="172" width="126" height="6" rx="3" />
          <rect class="ph-soft" x="12" y="186" width="88" height="6" rx="3" />
          <rect class="ph-soft" x="12" y="206" width="56" height="18" rx="9" />
          <!-- Offline: the page still shows, from the cache -->
          <g class="ph-cached">
            <rect class="ph-ink" x="18" y="88" width="46" height="16" rx="8" />
            <path class="ph-stroke is-on-ink" d="M27 96h12M35 92.5l3.5 3.5-3.5 3.5" />
            <rect class="ph-bg" x="44" y="94" width="13" height="4" rx="2" />
          </g>
          <!-- The install button, bottom right as on a real page -->
          <g class="ph-install">
            <rect class="ph-ink" x="44" y="236" width="94" height="34" rx="10" />
            <rect class="ph-accent" x="50" y="242" width="62" height="22" rx="7" />
            <rect class="ph-on-accent" x="56" y="247" width="12" height="12" rx="3.5" />
            <rect class="ph-on-accent is-faint" x="73" y="250.5" width="32" height="5" rx="2.5" />
            <path class="ph-stroke is-on-ink" d="m121 249 8 8M129 249l-8 8" />
            <circle class="ph-tap" cx="81" cy="253" r="14" />
          </g>
          <!-- The update bar -->
          <g class="ph-update">
            <rect class="ph-ink" x="12" y="236" width="126" height="34" rx="10" />
            <rect class="ph-bg" x="22" y="250.5" width="44" height="5" rx="2.5" />
            <rect class="ph-accent" x="76" y="242" width="38" height="22" rx="7" />
            <path class="ph-stroke is-on-accent" d="M100 249.5a5 5 0 1 0 1.2 4.2M100.6 246.5v3.6H97" />
            <path class="ph-stroke is-on-ink" d="m123 249 8 8M131 249l-8 8" />
          </g>
          <rect class="ph-faint" x="60" y="279" width="30" height="3" rx="1.5" />
        </svg>

        <ul class="ph-outcomes">
          <li v-for="outcome in outcomes" :key="outcome.id" class="ph-outcome" :class="`is-${outcome.id}`">
            <span class="ph-wire" aria-hidden="true"></span>
            <span class="ph-chip">
              <svg v-if="outcome.id === 'install'" class="rh-icon" viewBox="0 0 24 24" aria-hidden="true"><path d="M12 4v11M7 10.5l5 5 5-5M5 20h14" /></svg>
              <svg v-else-if="outcome.id === 'offline'" class="rh-icon" viewBox="0 0 24 24" aria-hidden="true"><path d="M2.5 9a14 14 0 0 1 19 0M6 12.5a9 9 0 0 1 12 0M9.5 16a4 4 0 0 1 5 0M3 3l18 18" /><circle cx="12" cy="19.5" r=".6" /></svg>
              <svg v-else class="rh-icon" viewBox="0 0 24 24" aria-hidden="true"><path d="M20 12a8 8 0 1 1-2.34-5.66M20 4v5h-5" /></svg>
              <span class="ph-chip-text">
                <strong>{{ outcome.title }}</strong>
                <small>{{ outcome.note }}</small>
              </span>
            </span>
          </li>
        </ul>
      </div>
    </figure>

    <!-- Status: its lines run the full width, like the scene's -->
    <div class="rh-statusband">
      <div class="rh-frame">
        <ul class="rh-status" aria-label="Project status">
          <li>
            <a :href="`${repository}/actions/workflows/ci.yml`" target="_blank" rel="noopener">
              <svg class="rh-icon is-filled" viewBox="0 0 24 24" aria-hidden="true"><path :d="githubPath" /></svg>
              {{ status.ci }}
            </a>
          </li>
          <li>
            <a :href="`https://crates.io/crates/${crate}`" target="_blank" rel="noopener">
              <svg class="rh-icon" viewBox="0 0 24 24" aria-hidden="true"><path d="M21 8 12 3 3 8v8l9 5 9-5V8Z" /><path d="M3 8l9 5 9-5M12 13v8" /></svg>
              {{ status.version }}
            </a>
          </li>
          <li>
            <a :href="`https://docs.rs/${crate}`" target="_blank" rel="noopener">
              <svg class="rh-icon" viewBox="0 0 24 24" aria-hidden="true"><path d="M5 4h10l4 4v12H5Z" /><path d="M15 4v4h4M8.5 12.5h7M8.5 16h5" /></svg>
              docs.rs
            </a>
          </li>
          <li>
            <a :href="`${repository}/blob/main/LICENSE.md`" target="_blank" rel="noopener">
              <svg class="rh-icon" viewBox="0 0 24 24" aria-hidden="true"><path d="M12 3v18M5 21h14M6 7h12M6 7l-3 7a3 3 0 0 0 6 0L6 7ZM18 7l-3 7a3 3 0 0 0 6 0l-3-7Z" /></svg>
              MIT
            </a>
          </li>
          <li>
            <a href="https://laravel.com/rust/docs/installation" target="_blank" rel="noopener">Rust 1.99+ · laravel-rust 0.1</a>
          </li>
          <li class="rh-status-sibling">
            <a href="/#docs" target="_self">More Laravel Rust packages <span aria-hidden="true">→</span></a>
          </li>
        </ul>
      </div>
    </div>

    <div class="rh-frame">
      <!-- Body: sticky section nav and the sections -->
      <div class="rh-body">
        <nav class="rh-sectionnav" aria-label="On this page">
          <div ref="navList" class="rh-sectionnav-inner">
            <ul>
              <li v-for="(item, index) in sectionNav" :key="item.id">
                <a
                  :href="`#rh-${item.id}`"
                  :class="{ 'is-active': activeSection === item.id }"
                  :aria-current="activeSection === item.id ? 'true' : undefined"
                ><span class="rh-index">{{ String(index + 1).padStart(2, '0') }}</span>{{ item.label }}</a>
              </li>
            </ul>
            <span class="rh-navdot" :class="{ 'is-ready': dotReady }" :style="{ transform: `translate3d(0, ${dotY}px, 0)` }" aria-hidden="true"></span>
          </div>
        </nav>

        <div class="rh-content">
          <!-- Quick start -->
          <section id="rh-quick-start" class="rh-section" aria-labelledby="rh-quick-start-title" data-reveal>
            <p class="rh-eyebrow"><span class="rh-index">01</span>Quick start</p>
            <h2 id="rh-quick-start-title">Installable in three steps.</h2>
            <p class="rh-intro">Add the crate, register the provider, then print the scripts in your root view. Open the app, and the browser offers to install it.</p>
            <ol class="rh-rows">
              <li v-for="(step, index) in quickStart" :key="step.title" class="rh-row">
                <div class="rh-row-text">
                  <span class="rh-step">Step {{ index + 1 }}</span>
                  <h3>{{ step.title }}</h3>
                  <p>{{ step.text }}</p>
                  <a class="rh-more" :href="withBase(step.link)">Read more <span aria-hidden="true">›</span></a>
                </div>
                <div class="rh-panel" :data-caret="step.panel.id" :class="{ 'is-current': caretAt === step.panel.id }">
                  <div class="rh-panel-head">
                    <span class="rh-panel-file">{{ step.panel.file }}</span>
                    <button
                      type="button"
                      class="rh-copy"
                      :class="{ 'is-copied': copied === step.panel.id }"
                      :aria-label="copied === step.panel.id ? 'Copied' : `Copy: ${step.title}`"
                      @click="copy(step.panel.id, step.panel.copy ?? step.panel.code)"
                    ></button>
                  </div>
                  <pre class="rh-panel-body"><code><span v-for="(line, lineIndex) in rendered[step.panel.id]" :key="lineIndex" class="rh-ln" :class="{ 'is-hl': step.panel.highlight === lineIndex }"><span class="rh-ln-no" aria-hidden="true">{{ lineIndex + 1 }}</span><span class="rh-ln-code" :style="{ '--indent': line.indent }"><span v-html="line.html || ' '"></span><span v-if="lineIndex === rendered[step.panel.id].length - 1" class="rh-caret" aria-hidden="true"></span></span></span></code></pre>
                </div>
              </li>
            </ol>
          </section>

          <!-- Features -->
          <section id="rh-features" class="rh-section" aria-labelledby="rh-features-title" data-reveal>
            <p class="rh-eyebrow"><span class="rh-index">02</span>Features</p>
            <h2 id="rh-features-title">One provider. <span class="rh-muted">Everything a PWA needs.</span></h2>
            <p class="rh-intro">The provider registers these at the root of your site, built from one set of settings.</p>
            <dl class="ph-list">
              <div v-for="feature in features" :key="feature.key" class="ph-list-row">
                <dt><code>{{ feature.key }}</code></dt>
                <dd>
                  <p>{{ feature.text }}</p>
                  <a class="rh-more" :href="withBase(feature.link)">{{ feature.linkText }} <span aria-hidden="true">›</span></a>
                </dd>
              </div>
            </dl>
          </section>

          <!-- Requirements -->
          <section id="rh-requirements" class="rh-section" aria-labelledby="rh-requirements-title" data-reveal>
            <p class="rh-eyebrow"><span class="rh-index">03</span>Requirements</p>
            <h2 id="rh-requirements-title">What you need.</h2>
            <dl class="ph-list is-compact">
              <div v-for="item in requirements" :key="item.key" class="ph-list-row">
                <dt><code>{{ item.key }}</code></dt>
                <dd><p>{{ item.text }}</p></dd>
              </div>
            </dl>
          </section>
        </div>
      </div>

      <!-- Closing -->
      <section class="rh-closing" aria-labelledby="rh-closing-title" data-reveal>
        <div class="rh-closing-text">
          <h2 id="rh-closing-title" class="rh-display">Put your app on the home screen.</h2>
          <a class="rh-button" :href="withBase('/introduction.html')">Get started <span aria-hidden="true">›</span></a>
        </div>
        <svg class="ph-home" viewBox="0 0 264 150" role="img" aria-label="A home screen of app icons, with this app among them.">
          <g v-for="index in 12" :key="index">
            <rect
              v-if="index !== 7"
              class="ph-home-icon"
              :x="((index - 1) % 6) * 44 + 6"
              :y="Math.floor((index - 1) / 6) * 64 + 8"
              width="32"
              height="32"
              rx="9"
            />
            <rect
              class="ph-home-label"
              :x="((index - 1) % 6) * 44 + 10"
              :y="Math.floor((index - 1) / 6) * 64 + 48"
              width="24"
              height="4"
              rx="2"
            />
          </g>
          <g class="ph-home-app">
            <rect class="ph-accent" x="6" y="72" width="32" height="32" rx="9" />
            <path class="ph-stroke is-on-accent" d="M22 80v13M17 88.5l5 5 5-5" />
          </g>
        </svg>
      </section>
    </div>

    <SiteFooter />
  </div>
</template>

<style scoped>
/* ---------- Palette: the same values as the section's guide pages (theme/style.css) ---------- */
.rh {
  --rh-bg: #f7f4ee;
  --rh-line: #e2dccf;
  --rh-text: #1d1a16;      /* 15.8:1 */
  --rh-text-2: #544c42;    /* 7.7:1 */
  --rh-text-3: #6c6358;    /* 5.4:1 */
  --rh-accent: #a2451a;    /* 5.6:1 */
  --rh-pass: #4c7346;      /* 5.0:1 */
  --rh-button-bg: #1d1a16;
  --rh-button-text: #f7f4ee;
  /* The scene: darker ink than in dark mode. */
  --rh-scene-ink: #6c6358;
  --rh-scene-line: #d3cbbb;

  --tk-base: #2a2621;      /* 13.6:1 */
  --tk-k: #6a3d9c;         /* 6.9:1 */
  --tk-t: #7a5200;         /* 6.3:1 */
  --tk-f: #2b5a8a;         /* 6.5:1 */
  --tk-s: #3e6a30;         /* 5.8:1 */
  --tk-a: #6c6358;         /* 5.4:1 */
  --tk-no: #726a5e;        /* 4.9:1 */
  --tk-hl: rgba(162, 69, 26, 0.07);
  --rh-copper-line: rgba(162, 69, 26, 0.75);

  font-size: 15px;
  line-height: 1.7;
  color: var(--rh-text);
  background: var(--rh-bg);
}

.dark .rh {
  --rh-bg: #14120f;
  --rh-line: #2b2721;
  --rh-text: #f2ede5;      /* 16.0:1 */
  --rh-text-2: #b8afa2;    /* 8.6:1 */
  --rh-text-3: #968c7f;    /* 5.7:1 */
  --rh-accent: #e59a65;    /* 8.1:1 */
  --rh-pass: #a9c3a0;      /* 9.8:1 */
  --rh-button-bg: #f2ede5;
  --rh-button-text: #14120f;
  --rh-scene-ink: #968c7f;
  --rh-scene-line: #302b25;

  --tk-base: #e4ddd2;      /* 13.9:1 */
  --tk-k: #c3a9dd;         /* 8.9:1 */
  --tk-t: #dcc38c;         /* 10.9:1 */
  --tk-f: #a0bfdc;         /* 9.8:1 */
  --tk-s: #adc69e;         /* 10.1:1 */
  --tk-a: #968c7f;         /* 5.7:1 */
  --tk-no: #8a8175;        /* 4.9:1 */
  --tk-hl: rgba(229, 154, 101, 0.08);
  --rh-copper-line: rgba(229, 154, 101, 0.7);
}

:global(.VPHome) {
  margin-bottom: 0 !important;
}

/* ---------- One content width ---------- */
.rh-frame {
  max-width: 1200px;
  margin: 0 auto;
  padding: 0 40px;
}

/* ---------- Type: three heading sizes (36, 22, 15), mono for labels and numbers ---------- */
.rh h1,
.rh .rh-display {
  margin: 0;
  font-size: 36px;
  line-height: 1.12;
  font-weight: 600;
  letter-spacing: -0.025em;
  color: var(--rh-text);
  text-wrap: balance;
}

.rh h2 {
  margin: 0;
  max-width: 640px;
  font-size: 22px;
  line-height: 1.3;
  font-weight: 600;
  letter-spacing: -0.015em;
  color: var(--rh-text);
}

.rh h3 {
  margin: 0 0 8px;
  font-size: 15px;
  line-height: 1.45;
  font-weight: 600;
  color: var(--rh-text);
}

.rh-eyebrow {
  display: flex;
  align-items: baseline;
  gap: 10px;
  margin: 0 0 14px;
  font-family: var(--vp-font-family-mono);
  font-size: 11.5px;
  line-height: 1.4;
  letter-spacing: 0.08em;
  text-transform: uppercase;
  color: var(--rh-text-3);
}

.rh-index {
  font-family: var(--vp-font-family-mono);
  font-variant-numeric: tabular-nums;
  color: var(--rh-text-3);
}

.rh-muted {
  color: var(--rh-text-3);
}

.rh-intro {
  max-width: 600px;
  margin: 12px 0 0;
  color: var(--rh-text-2);
}

/* ---------- Hero ---------- */
.rh-hero {
  display: grid;
  grid-template-columns: minmax(0, 1fr) auto;
  gap: 48px;
  align-items: end;
  padding: 96px 0 56px;
}

.rh-hero h1 {
  max-width: 560px;
}

.rh-hero-lead {
  max-width: 560px;
  margin: 20px 0 28px;
  font-size: 16px;
  line-height: 1.65;
  color: var(--rh-text-2);
  text-wrap: pretty;
}

.rh-hero-actions {
  display: flex;
  align-items: center;
  gap: 24px;
}

.rh-button {
  display: inline-flex;
  align-items: center;
  gap: 8px;
  padding: 8px 14px;
  border-radius: 6px;
  font-size: 14px;
  font-weight: 500;
  line-height: 1.4;
  color: var(--rh-button-text);
  background: var(--rh-button-bg);
  text-decoration: none;
  transition: transform 300ms cubic-bezier(0.16, 1, 0.3, 1);
}

.rh-button:hover {
  transform: translateY(-1px);
}

.rh-textlink,
.rh-more {
  display: inline-flex;
  align-items: center;
  gap: 7px;
  font-size: 14px;
  font-weight: 500;
  color: var(--rh-text);
  text-decoration: none;
}

.rh-textlink:hover,
.rh-more:hover {
  text-decoration: underline;
  text-underline-offset: 4px;
}

.rh-more span,
.rh-button span {
  display: inline-block;
  transition: transform 300ms cubic-bezier(0.16, 1, 0.3, 1);
}

.rh-more:hover span,
.rh-button:hover span {
  transform: translateX(3px);
}

.rh-icon {
  flex: none;
  width: 15px;
  height: 15px;
  fill: none;
  stroke: currentColor;
  stroke-width: 1.7;
  stroke-linecap: round;
  stroke-linejoin: round;
}

.rh-icon.is-filled {
  fill: currentColor;
  stroke: none;
}

/* The install command: a slim pill, not a window. */
.rh-install {
  display: inline-flex;
  align-items: center;
  gap: 14px;
  padding: 5px 5px 5px 16px;
  border: 1px solid var(--rh-line);
  border-radius: 999px;
}

.rh-install code {
  padding: 0;
  font-variant-ligatures: none;
  font-family: var(--vp-font-family-mono);
  font-size: 13px;
  color: var(--rh-text);
  white-space: nowrap;
  background: none;
}

.rh-install-prompt {
  color: var(--rh-text-3);
}

.rh-install .rh-copy {
  border-radius: 999px;
}

/* Copy buttons: the same icon button as the guide pages' code blocks. */
.rh-copy {
  position: relative;
  flex: none;
  width: 28px;
  height: 28px;
  border: 1px solid var(--rh-line);
  border-radius: 6px;
  background: transparent var(--vp-icon-copy) center / 15px no-repeat;
  cursor: pointer;
  transition: border-color 300ms ease-out;
}

.rh-copy:hover {
  border-color: var(--rh-text-3);
}

.rh-copy.is-copied {
  background-image: none;
}

.rh-copy.is-copied::after {
  content: '✓';
  font-size: 14px;
  color: var(--rh-text);
  animation: rh-pop 240ms cubic-bezier(0.16, 1, 0.3, 1) both;
}

.rh-copy.is-copied::before {
  content: 'Copied';
  position: absolute;
  top: 50%;
  right: calc(100% + 6px);
  padding: 3px 8px;
  border-radius: 6px;
  font-size: 12px;
  font-weight: 600;
  line-height: 1.4;
  white-space: nowrap;
  color: var(--rh-bg);
  background: var(--rh-text);
  transform: translateY(-50%);
  animation: rh-label-in 240ms cubic-bezier(0.16, 1, 0.3, 1) both;
}

@keyframes rh-pop {
  from {
    opacity: 0;
    transform: scale(0.6);
  }
}

@keyframes rh-label-in {
  from {
    opacity: 0;
    transform: translate(6px, -50%);
  }
}

.rh-caret {
  display: inline-block;
  width: 0.55em;
  height: 1.15em;
  margin-left: 2px;
  vertical-align: -0.2em;
  background: var(--rh-text-3);
  visibility: hidden;
}

/* Only the current panel shows its cursor. */
.is-current .rh-caret {
  visibility: visible;
  animation: rh-blink 1.1s steps(1) infinite;
}

@keyframes rh-blink {
  50% {
    opacity: 0;
  }
}
/* ---------- Status row ---------- */
.rh-statusband {
  border-bottom: 1px solid var(--rh-line);
}

.rh-status {
  display: flex;
  flex-wrap: wrap;
  gap: 8px 28px;
  margin: 0;
  padding: 16px 0;
  list-style: none;
}

.rh-status a {
  display: inline-flex;
  align-items: center;
  gap: 7px;
  font-size: 13px;
  color: var(--rh-text-2);
  text-decoration: none;
  transition: color 300ms ease-out;
}

.rh-status a:hover {
  color: var(--rh-text);
}

/* The link to the sibling package sits at the end of the row. */
.rh-status-sibling {
  margin-left: auto;
}

.rh-status-sibling a span {
  display: inline-block;
  transition: transform 300ms cubic-bezier(0.16, 1, 0.3, 1);
}

.rh-status-sibling a:hover span {
  transform: translateX(3px);
}

/* ---------- Body: sticky section nav and content ---------- */
.rh-body {
  display: grid;
  grid-template-columns: 184px minmax(0, 1fr);
}

.rh-sectionnav {
  border-right: 1px solid var(--rh-line);
}

.rh-sectionnav-inner {
  position: sticky;
  top: calc(var(--vp-nav-height) + 40px);
  padding: 72px 0;
}

.rh-sectionnav ul {
  margin: 0;
  padding: 0;
  list-style: none;
}

.rh-sectionnav li + li {
  margin-top: 4px;
}

.rh-sectionnav a {
  display: flex;
  gap: 10px;
  padding: 3px 0 3px 2px;
  font-size: 13px;
  line-height: 1.5;
  color: var(--rh-text-3);
  text-decoration: none;
  transition: color 300ms ease-out;
}

.rh-sectionnav a .rh-index {
  font-size: 11.5px;
  line-height: 19.5px;
}

.rh-sectionnav a:hover,
.rh-sectionnav a.is-active {
  color: var(--rh-text);
}

/* The copper dot rides on the column's right-hand line. */
.rh-navdot {
  position: absolute;
  top: 0;
  right: -3.5px;
  width: 6px;
  height: 6px;
  border-radius: 50%;
  background: var(--rh-accent);
  opacity: 0;
  transition: transform 450ms cubic-bezier(0.16, 1, 0.3, 1), opacity 300ms ease-out;
}

.rh-navdot.is-ready {
  opacity: 1;
}

/* The content column is closed by a line on each side: the nav's on the left, this one on the right. */
.rh-content {
  min-width: 0;
  border-right: 1px solid var(--rh-line);
}

/* ---------- Sections ---------- */
.rh-section {
  padding: 72px 48px;
  border-bottom: 1px solid var(--rh-line);
  scroll-margin-top: var(--vp-nav-height);
}

/* ---------- Rows: text left, code right, divided by lines ---------- */
.rh-rows {
  margin: 40px 0 0;
  padding: 0;
  list-style: none;
}

.rh-row {
  display: grid;
  grid-template-columns: minmax(0, 4fr) minmax(0, 8fr);
  gap: 40px;
  align-items: start;
  padding: 32px 0;
  border-top: 1px solid var(--rh-line);
}

.rh-row:last-child {
  padding-bottom: 0;
}

.rh-row-text p {
  margin: 0 0 16px;
  font-size: 14px;
  line-height: 1.7;
  color: var(--rh-text-2);
}

.rh-step {
  display: block;
  margin-bottom: 8px;
  font-family: var(--vp-font-family-mono);
  font-size: 11.5px;
  letter-spacing: 0.08em;
  text-transform: uppercase;
  color: var(--rh-text-3);
}

/* ---------- Code panels: identical to the guide pages' code blocks ---------- */
.rh-panel {
  position: relative;
  min-width: 0;
  border: 1px solid var(--rh-line);
  border-radius: 8px;
  background: var(--rh-bg);
  overflow: hidden;
}

.rh-panel::before {
  content: '';
  position: absolute;
  inset: 0 0 auto;
  height: 1px;
  background: linear-gradient(90deg, var(--rh-copper-line), transparent 42%);
}

.rh-panel-head {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
  height: 38px;
  padding: 0 6px 0 16px;
  border-bottom: 1px solid var(--rh-line);
}

.rh-panel-file {
  overflow: hidden;
  font-family: var(--vp-font-family-mono);
  font-size: 12px;
  color: var(--rh-text-3);
  text-overflow: ellipsis;
  white-space: nowrap;
}

.rh-panel-body {
  margin: 0;
  padding: 14px 0;
  font-variant-ligatures: none;
  font-family: var(--vp-font-family-mono);
  font-size: 13px;
  line-height: 1.7;
  color: var(--tk-base);
  background: none;
}

.rh-panel-body code {
  display: block;
  padding: 0;
  font-family: inherit;
  font-size: inherit;
  color: inherit;
  background: none;
}

/* Long lines wrap under their own code, 4 characters in: nothing is cut off. */
.rh-ln {
  --rh-indent-scale: 1;
  display: flex;
  min-height: 1.7em;
  padding-right: 16px;
}

.rh-ln.is-hl {
  background: var(--tk-hl);
  box-shadow: inset 2px 0 0 var(--rh-accent);
}

.rh-ln.is-hl .rh-ln-no {
  color: var(--rh-accent);
}

.rh-ln-no {
  flex: none;
  width: 48px;
  padding-right: 14px;
  text-align: right;
  color: var(--tk-no);
  user-select: none;
}

.rh-ln-code {
  flex: 1;
  min-width: 0;
  padding-left: calc((var(--indent, 0) * var(--rh-indent-scale) + 4) * 1ch);
  text-indent: -4ch;
  white-space: pre-wrap;
  overflow-wrap: anywhere;
}

/* -> and :: never split across lines. */
.rh-panel-body :deep(.nb) { white-space: nowrap; }
.rh-panel-body :deep(.t-k) { color: var(--tk-k); }
.rh-panel-body :deep(.t-t) { color: var(--tk-t); }
.rh-panel-body :deep(.t-f) { color: var(--tk-f); }
.rh-panel-body :deep(.t-s) { color: var(--tk-s); }
.rh-panel-body :deep(.t-a),
.rh-panel-body :deep(.t-c) { color: var(--tk-a); }
.rh-panel-body :deep(.t-o) { color: var(--tk-base); }
.rh-panel-body :deep(.t-p) { color: var(--tk-no); }
.rh-panel-body :deep(.t-ok) { color: var(--tk-s); }

.rh-accent {
  color: var(--rh-accent);
}

/* ---------- Focus ---------- */
.rh a:focus-visible,
.rh button:focus-visible,
.rh summary:focus-visible {
  outline: 2px solid var(--rh-accent);
  outline-offset: 3px;
  border-radius: 4px;
}

/* ---------- Motion: transform and opacity only ---------- */
.rh-rise {
  animation: rh-rise 600ms cubic-bezier(0.16, 1, 0.3, 1) both;
  animation-delay: calc(var(--rh-step, 0) * 70ms);
}

@keyframes rh-rise {
  from {
    opacity: 0;
    transform: translate3d(0, 10px, 0);
  }
}

[data-reveal] {
  transition: opacity 600ms cubic-bezier(0.16, 1, 0.3, 1), transform 600ms cubic-bezier(0.16, 1, 0.3, 1);
}

[data-reveal].rh-hidden {
  opacity: 0;
  transform: translate3d(0, 16px, 0);
}


/* ---------- Scene: the routes flow into a phone, which installs, works offline and updates ---------- */
.rh-scene {
  margin: 0;
  border-top: 1px solid var(--rh-line);
  border-bottom: 1px solid var(--rh-line);
}

/* The scene is a picture to look at, not an image to save: no menu, no dragging, no selection. */
.ph-scene,
.ph-home {
  -webkit-user-select: none;
  user-select: none;
  -webkit-user-drag: none;
  -webkit-touch-callout: none;
}

.ph-scene {
  --ph-cycle: 12s;
  --ph-play: paused;
  position: relative;
  overflow: hidden;
}

.ph-scene.is-playing {
  --ph-play: running;
}

/* A dot grid behind the phone that fades out at both ends, as the scene's lines do. */
.ph-scene::before {
  content: '';
  position: absolute;
  inset: 0;
  background-image: radial-gradient(circle, var(--rh-scene-line) 1px, transparent 1.4px);
  background-position: center;
  background-size: 22px 22px;
  -webkit-mask-image: linear-gradient(90deg, transparent, #000 18%, #000 82%, transparent);
  mask-image: linear-gradient(90deg, transparent, #000 18%, #000 82%, transparent);
  pointer-events: none;
}

.ph-stage {
  position: relative;
  display: grid;
  grid-template-columns: minmax(0, 1fr) auto minmax(0, 1fr);
  align-items: center;
  max-width: 980px;
  height: 360px;
  margin: 0 auto;
  padding: 0 40px;
}

.ph-phone {
  display: block;
  width: auto;
  height: 300px;
  overflow: visible;
}

/* The package's routes, on the left, wired into the phone. */
.ph-routes,
.ph-outcomes {
  display: flex;
  flex-direction: column;
  margin: 0;
  padding: 0;
  list-style: none;
}

.ph-routes {
  gap: 30px;
}

.ph-routes li {
  display: flex;
  align-items: center;
  justify-content: flex-end;
  gap: 14px;
}

.ph-routes code {
  flex: none;
  padding: 4px 10px;
  border: 1px solid var(--rh-line);
  border-radius: 6px;
  font-family: var(--vp-font-family-mono);
  font-size: 12px;
  font-variant-ligatures: none;
  color: var(--rh-text-2);
  white-space: nowrap;
  background: var(--rh-bg);
}

.ph-wire {
  position: relative;
  flex: 1;
  min-width: 36px;
  height: 5px;
  overflow: hidden;
}

.ph-wire::before {
  content: '';
  position: absolute;
  top: 2px;
  right: 0;
  left: 0;
  height: 1px;
  background: var(--rh-scene-line);
}

/* A request travels along each wire. */
.ph-wire i {
  position: absolute;
  inset: 0;
  transform: translate3d(-100%, 0, 0);
}

.ph-wire i::after {
  content: '';
  position: absolute;
  top: 0;
  right: 0;
  width: 5px;
  height: 5px;
  border-radius: 50%;
  background: var(--rh-accent);
}

/* What users see, on the right. */
.ph-outcomes {
  gap: 22px;
}

.ph-outcome {
  display: flex;
  align-items: center;
}

.ph-outcome .ph-wire {
  flex: 0 0 32px;
  min-width: 0;
}

.ph-chip {
  display: inline-flex;
  align-items: center;
  gap: 10px;
  padding: 8px 14px 8px 12px;
  border: 1px solid var(--rh-line);
  border-radius: 10px;
  color: var(--rh-accent);
  background: var(--rh-bg);
}

.ph-chip-text {
  display: flex;
  flex-direction: column;
  line-height: 1.35;
}

.ph-chip strong {
  font-size: 13px;
  font-weight: 600;
  color: var(--rh-text);
  white-space: nowrap;
}

.ph-chip small {
  font-size: 12px;
  color: var(--rh-text-3);
  white-space: nowrap;
}

/* The phone's parts, in the page's colours. */
.ph-body {
  fill: var(--rh-bg);
  stroke: var(--rh-text);
  stroke-width: 1.5;
}

.ph-soft {
  fill: var(--rh-scene-line);
}

.ph-faint {
  fill: var(--rh-scene-ink);
  opacity: 0.35;
}

.ph-ink {
  fill: var(--rh-text);
}

.ph-bg,
.ph-on-accent {
  fill: var(--rh-bg);
}

.ph-on-accent.is-faint {
  opacity: 0.75;
}

.ph-accent {
  fill: var(--rh-accent);
}

.ph-stroke {
  fill: none;
  stroke: var(--rh-text);
  stroke-width: 1.6;
  stroke-linecap: round;
  stroke-linejoin: round;
}

.ph-stroke.is-faint {
  stroke: var(--rh-scene-ink);
  opacity: 0.45;
}

.ph-stroke.is-accent {
  stroke: var(--rh-accent);
}

.ph-stroke.is-on-ink,
.ph-stroke.is-on-accent {
  stroke: var(--rh-bg);
}

.ph-tap {
  fill: none;
  stroke: var(--rh-accent);
  stroke-width: 1.5;
}

/* Without motion, the scene shows one moment: the install button, with the network off and the
   page still on screen. The loop below moves through the three moments in turn. */
.ph-wifi-on,
.ph-update,
.ph-tap {
  opacity: 0;
}

.ph-install,
.ph-update,
.ph-cached,
.ph-tap {
  transform-box: fill-box;
  transform-origin: center;
}

.ph-routes,
.ph-outcome,
.ph-install,
.ph-update,
.ph-cached,
.ph-tap,
.ph-wifi-on,
.ph-wifi-off {
  animation-duration: var(--ph-cycle);
  animation-timing-function: cubic-bezier(0.16, 1, 0.3, 1);
  animation-iteration-count: infinite;
  animation-fill-mode: both;
  animation-play-state: var(--ph-play);
}

.ph-wire i {
  animation: ph-packet 2.7s linear infinite both;
  animation-delay: calc(var(--ph-i, 0) * -0.9s);
  animation-play-state: var(--ph-play);
}

.ph-routes { animation-name: ph-network; }
.ph-install { animation-name: ph-install; }
.ph-tap { animation-name: ph-tap; }
.ph-wifi-on { animation-name: ph-online; }
.ph-wifi-off { animation-name: ph-offline; }
.ph-cached { animation-name: ph-cached; }
.ph-update { animation-name: ph-update; }
.ph-outcome.is-install { animation-name: ph-chip-install; }
.ph-outcome.is-offline { animation-name: ph-chip-offline; }
.ph-outcome.is-update { animation-name: ph-chip-update; }

@keyframes ph-packet {
  0% { opacity: 0; transform: translate3d(-100%, 0, 0); }
  15%, 85% { opacity: 1; }
  100% { opacity: 0; transform: translate3d(0, 0, 0); }
}

/* Online, the browser offers the install button; it's tapped and goes away. */
@keyframes ph-install {
  0%, 20% { opacity: 1; transform: none; }
  23% { opacity: 1; transform: scale(0.95); }
  27%, 92% { opacity: 0; transform: translate3d(0, 8px, 0); }
  100% { opacity: 1; transform: none; }
}

@keyframes ph-tap {
  0%, 20% { opacity: 0; transform: scale(0.3); }
  22% { opacity: 0.7; }
  29%, 100% { opacity: 0; transform: scale(1.5); }
}

/* Then the network goes: the page stays, served from the cache, and requests stop. */
@keyframes ph-online {
  0%, 30% { opacity: 1; }
  33%, 60% { opacity: 0; }
  63%, 100% { opacity: 1; }
}

@keyframes ph-offline {
  0%, 30% { opacity: 0; }
  33%, 60% { opacity: 1; }
  63%, 100% { opacity: 0; }
}

@keyframes ph-cached {
  0%, 32% { opacity: 0; transform: translate3d(0, -4px, 0); }
  36%, 58% { opacity: 1; transform: none; }
  62%, 100% { opacity: 0; transform: translate3d(0, -4px, 0); }
}

@keyframes ph-network {
  0%, 30% { opacity: 1; }
  33%, 60% { opacity: 0.3; }
  63%, 100% { opacity: 1; }
}

/* Back online, a new version is ready: the update bar slides in. */
@keyframes ph-update {
  0%, 66% { opacity: 0; transform: translate3d(0, 8px, 0); }
  70%, 88% { opacity: 1; transform: none; }
  92%, 100% { opacity: 0; transform: translate3d(0, 8px, 0); }
}

@keyframes ph-chip-install {
  0%, 24% { opacity: 1; }
  28%, 92% { opacity: 0.4; }
  100% { opacity: 1; }
}

@keyframes ph-chip-offline {
  0%, 30% { opacity: 0.4; }
  34%, 60% { opacity: 1; }
  64%, 100% { opacity: 0.4; }
}

@keyframes ph-chip-update {
  0%, 66% { opacity: 0.4; }
  70%, 88% { opacity: 1; }
  92%, 100% { opacity: 0.4; }
}

/* ---------- Features and requirements: a key on the left, its line on the right ---------- */
.ph-list {
  margin: 40px 0 0;
  border-top: 1px solid var(--rh-line);
}

.ph-list-row {
  display: grid;
  grid-template-columns: minmax(0, 4fr) minmax(0, 8fr);
  gap: 40px;
  padding: 22px 0;
  border-bottom: 1px solid var(--rh-line);
}

.ph-list-row:last-child {
  padding-bottom: 0;
  border-bottom: 0;
}

.ph-list dt code {
  padding: 0;
  font-family: var(--vp-font-family-mono);
  font-size: 13px;
  font-variant-ligatures: none;
  line-height: 1.7;
  color: var(--rh-text);
  overflow-wrap: anywhere;
  background: none;
}

.ph-list dd {
  margin: 0;
}

.ph-list dd p {
  margin: 0 0 10px;
  font-size: 14px;
  line-height: 1.7;
  color: var(--rh-text-2);
}

.ph-list.is-compact .ph-list-row {
  padding: 16px 0;
}

.ph-list.is-compact .ph-list-row:last-child {
  padding-bottom: 0;
}

.ph-list.is-compact dd p {
  margin: 0;
}

/* ---------- Closing ---------- */
.rh-closing {
  display: grid;
  grid-template-columns: minmax(0, 5fr) minmax(0, 7fr);
  gap: 48px;
  align-items: center;
  padding: 96px 0;
}

.rh-closing .rh-display {
  max-width: 420px;
  margin-bottom: 28px;
}

/* A home screen, with this app dropping into its place once the section scrolls in. */
.ph-home {
  display: block;
  width: 100%;
  max-width: 420px;
  justify-self: end;
}

.ph-home-icon,
.ph-home-label {
  fill: var(--rh-scene-line);
}

.ph-home-app {
  transform-box: fill-box;
  transform-origin: center;
  transition: transform 700ms cubic-bezier(0.34, 1.56, 0.64, 1) 250ms, opacity 400ms ease-out 250ms;
}

.rh-hidden .ph-home-app {
  opacity: 0;
  transform: translate3d(0, -16px, 0) scale(0.9);
}

/* ---------- Tablet ---------- */
@media (max-width: 1100px) {
  .rh-hero {
    grid-template-columns: minmax(0, 1fr);
    align-items: start;
  }

  .rh-install {
    justify-self: start;
  }

  .ph-stage {
    padding: 0 24px;
  }
}

@media (max-width: 960px) {
  .rh-body {
    grid-template-columns: minmax(0, 1fr);
  }

  .rh-sectionnav {
    display: none;
  }

  .rh-content {
    border-right: 0;
  }

  .rh-section {
    padding-inline: 0;
  }

  .rh-row {
    grid-template-columns: minmax(0, 1fr);
    gap: 24px;
  }

  .ph-list-row {
    gap: 24px;
  }

  .rh-closing {
    grid-template-columns: minmax(0, 1fr);
  }

  .ph-home {
    justify-self: start;
  }

  /* Narrower screens: the chips keep their titles; the notes would crowd the phone. */
  .ph-chip small {
    display: none;
  }
}

/* ---------- Phones and small tablets: the phone, with the three moments as a row under it ---------- */
@media (max-width: 767px) {
  .ph-stage {
    grid-template-columns: minmax(0, 1fr);
    justify-items: center;
    gap: 24px;
    height: auto;
    padding: 32px 16px 28px;
  }

  .ph-routes,
  .ph-outcome .ph-wire {
    display: none;
  }

  .ph-phone {
    height: 240px;
  }

  .ph-outcomes {
    flex-direction: row;
    flex-wrap: wrap;
    justify-content: center;
    gap: 8px;
  }

  .ph-chip {
    gap: 8px;
    padding: 6px 12px 6px 10px;
  }
}

/* ---------- Mobile ---------- */
@media (max-width: 640px) {
  .rh-frame {
    padding: 0 16px;
  }

  .rh-hero {
    gap: 32px;
    padding: 56px 0 40px;
  }

  .rh h1,
  .rh .rh-display {
    font-size: 28px;
  }

  /* Phones: the command wraps after a hyphen instead of being cut off. */
  .rh-install {
    width: 100%;
    border-radius: 12px;
  }

  .rh-install code {
    flex: 1;
    min-width: 0;
    white-space: normal;
  }

  /* Phones: half the indentation and a shorter gutter, as on the guide pages. */
  .rh-panel-body {
    font-size: 12px;
  }

  .rh-ln {
    --rh-indent-scale: 0.5;
    padding-right: 12px;
  }

  .rh-ln-no {
    width: 38px;
    padding-right: 12px;
  }

  .rh-status {
    gap: 10px 20px;
  }

  .rh-section {
    padding: 56px 0;
  }

  .ph-list-row {
    grid-template-columns: minmax(0, 1fr);
    gap: 6px;
  }

  .rh-closing {
    gap: 40px;
    padding: 72px 0;
  }
}

/* ---------- Reduced motion: the final state at once ---------- */
@media (prefers-reduced-motion: reduce) {
  .rh *,
  .rh *::before,
  .rh *::after {
    animation: none !important;
    transition: none !important;
  }

  [data-reveal].rh-hidden {
    opacity: 1;
    transform: none;
  }

  .rh-hidden .ph-home-app {
    opacity: 1;
    transform: none;
  }
}
</style>
