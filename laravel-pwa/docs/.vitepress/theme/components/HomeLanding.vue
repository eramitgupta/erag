<script setup lang="ts">
import { withBase } from 'vitepress'
import { nextTick, onBeforeUnmount, onMounted, ref, watch } from 'vue'
import { createWordArt } from './word-art'
import SiteFooter from './SiteFooter.vue'

const repository = 'https://github.com/eramitgupta/laravel-pwa'
const packageName = 'erag/laravel-pwa'
const installCommand = `composer require ${packageName}`
const githubPath = 'M12 2a10 10 0 0 0-3.16 19.49c.5.09.68-.22.68-.48v-1.7c-2.78.6-3.37-1.34-3.37-1.34-.45-1.16-1.11-1.47-1.11-1.47-.91-.62.07-.6.07-.6 1 .07 1.53 1.03 1.53 1.03.9 1.52 2.34 1.08 2.91.83.09-.65.35-1.08.63-1.33-2.22-.25-4.55-1.11-4.55-4.94 0-1.09.39-1.98 1.03-2.68-.1-.25-.45-1.27.1-2.64 0 0 .84-.27 2.75 1.02a9.56 9.56 0 0 1 5 0c1.91-1.29 2.75-1.02 2.75-1.02.55 1.37.2 2.39.1 2.64.64.7 1.03 1.59 1.03 2.68 0 3.84-2.34 4.68-4.57 4.93.36.31.68.92.68 1.85v2.75c0 .27.18.58.69.48A10 10 0 0 0 12 2Z'

/* ---------- Status row: today's values, refreshed from the same sources as the badges ---------- */

const status = ref({ ci: 'Lint passing', version: 'v2.1.1', downloads: '303k downloads' })

const refreshStatus = async () => {
  const read = async (url: string) => {
    const response = await fetch(url)
    if (!response.ok) throw new Error(String(response.status))
    return (await response.json()) as { message?: string }
  }
  try {
    const [ci, version, downloads] = await Promise.all([
      read('https://img.shields.io/github/actions/workflow/status/eramitgupta/laravel-pwa/lint.yml.json?branch=main'),
      read(`https://img.shields.io/packagist/v/${packageName}.json`),
      read(`https://img.shields.io/packagist/dt/${packageName}.json`),
    ])
    if (ci.message) status.value.ci = `Lint ${ci.message}`
    if (version.message) status.value.version = version.message
    if (downloads.message) status.value.downloads = `${downloads.message} downloads`
  } catch {
    // Keep the values in the HTML.
  }
}

/* ---------- The scene: what the package publishes and adds, and what users see ---------- */

const routes = ['/manifest.json', '/sw.js', '@PwaHead', '@RegisterServiceWorkerScript']

const outcomes = [
  { id: 'install', title: 'Install button', note: 'When the browser offers it' },
  { id: 'offline', title: 'Offline page', note: 'When a page can’t load' },
  { id: 'ios', title: 'iPhone and iPad', note: 'An Add to Home Screen tip' },
]

/* ---------- Numbers ---------- */

const stats = [
  { target: 5, text: '5', label: 'files published', fill: 1, note: 'By one install command' },
  { target: 2, text: '2', label: 'Blade directives', fill: 0.4, note: 'Added once, in your layout' },
  { target: 0, text: '0', label: 'build steps', fill: 0, note: 'Plain Blade output' },
]
// The real values are in the HTML; the count-up starts from zero only once the row scrolls in.
const statTexts = ref(stats.map((stat) => stat.text))
const barsIn = ref(true)

/* ---------- Code panels ---------- */

type PanelKind = 'php' | 'js' | 'html' | 'blade' | 'terminal'
type Panel = { id: string; file: string; kind: PanelKind; code: string; copy?: string; highlight?: number }

const escapeHtml = (text: string) => text.replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;')

const phpKeywords = new Set([
  'use', 'namespace', 'class', 'extends', 'implements', 'public', 'protected', 'private', 'function', 'return',
  'new', 'fn', 'static', 'true', 'false', 'null', 'array', 'string', 'bool', 'void', 'int', 'if', 'else',
  'foreach', 'as', 'self',
])

const jsKeywords = new Set(['const', 'let', 'if', 'else', 'return', 'true', 'false', 'null', 'new', 'function', 'self'])

const highlightCode = (line: string, keywords: Set<string>) => {
  const trimmed = line.trim()
  if (trimmed.startsWith('/**') || trimmed.startsWith('*')) return `<span class="t-c">${escapeHtml(line)}</span>`
  const token = /(\/\/.*$)|(<\?php)|('(?:\\.|[^'\\])*'|"(?:\\.|[^"\\])*")|(\$[A-Za-z_]\w*)|([A-Za-z_][A-Za-z0-9_]*)|(\s+)|([\s\S])/g
  let html = ''
  let match: RegExpExecArray | null
  while ((match = token.exec(line))) {
    const [text, comment, open, string, variable, word] = match
    if (comment) html += `<span class="t-c">${escapeHtml(text)}</span>`
    else if (open) html += `<span class="t-k">${escapeHtml(text)}</span>`
    else if (string) html += `<span class="t-s">${escapeHtml(text)}</span>`
    else if (variable) html += text
    else if (word) {
      const next = line.slice(token.lastIndex).trimStart()[0]
      if (keywords.has(word)) html += `<span class="t-k">${word}</span>`
      else if (next === '(') html += `<span class="t-f">${word}</span>`
      else if (/^[A-Z]/.test(word)) html += `<span class="t-t">${word}</span>`
      else html += word
    } else html += escapeHtml(text)
  }
  return html
}

/** HTML and Blade: comments, tag names, attribute names, quoted values and @directives. */
const highlightMarkup = (line: string) => {
  const token = /(<!--.*?-->)|(<\/?)([A-Za-z][\w-]*)|("[^"]*"|'[^']*')|([A-Za-z][\w-]*)(?==)|(@[A-Za-z]\w*)|([\s\S])/g
  let html = ''
  let match: RegExpExecArray | null
  while ((match = token.exec(line))) {
    const [text, comment, open, tag, string, attribute, directive] = match
    if (comment) html += `<span class="t-c">${escapeHtml(text)}</span>`
    else if (open) html += `${escapeHtml(open)}<span class="t-f">${tag}</span>`
    else if (string) html += `<span class="t-s">${escapeHtml(text)}</span>`
    else if (attribute || directive) html += `<span class="t-k">${text}</span>`
    else html += escapeHtml(text)
  }
  return html
}

const highlightLine = (panel: Panel, line: string) => {
  switch (panel.kind) {
    case 'php':
      return highlightCode(line, phpKeywords)
    case 'js':
      return highlightCode(line, jsKeywords)
    case 'html':
    case 'blade':
      return highlightMarkup(line)
    case 'terminal':
      if (line.startsWith('$ ')) return `<span class="t-p">$</span> ${escapeHtml(line.slice(2))}`
      if (line.startsWith('✅')) return `<span class="t-ok">${escapeHtml(line)}</span>`
      return `<span class="t-o">${escapeHtml(line)}</span>`
  }
}

// Every example is the one on its guide page.
const quickStart: { title: string; text: string; link: string; panel: Panel }[] = [
  {
    title: 'Install the package',
    text: 'Composer adds it to your application and loads the pwa() helper. Package discovery registers the service provider and the PWA facade alias.',
    link: '/installation.html#_1-install-the-package',
    panel: { id: 'composer', file: 'Terminal', kind: 'terminal', code: `$ ${installCommand}`, copy: installCommand },
  },
  {
    title: 'Publish the files',
    text: 'The installer publishes config/pwa.php, and manifest.json, sw.js, offline.html and logo.png in public/.',
    link: '/installation.html#_3-publish-the-files',
    panel: { id: 'publish', file: 'Terminal', kind: 'terminal', code: '$ php artisan erag:install-pwa', copy: 'php artisan erag:install-pwa' },
  },
  {
    title: 'Add the two directives',
    text: '@PwaHead goes in <head>, @RegisterServiceWorkerScript right before </body>, in the layout every page uses.',
    link: '/directives.html',
    panel: {
      id: 'layout',
      file: 'resources/views/layouts/app.blade.php',
      kind: 'blade',
      code: `<!DOCTYPE html>
<html lang="en">
<head>
    <meta charset="UTF-8">
    <meta name="viewport" content="width=device-width, initial-scale=1.0">

    @PwaHead

    <title>My App</title>
</head>
<body>
    ...

    @RegisterServiceWorkerScript
</body>
</html>`,
    },
  },
  {
    title: 'Write the manifest',
    text: 'The published manifest.json is a starter file. Write it from config/pwa.php, and again whenever you change the manifest array.',
    link: '/installation.html#_4-write-the-manifest-from-your-config',
    panel: {
      id: 'manifest-command',
      file: 'Terminal',
      kind: 'terminal',
      copy: 'php artisan erag:update-manifest',
      code: `$ php artisan erag:update-manifest
✅ Manifest JSON updated successfully.`,
    },
  },
]

type Row = { title: string; text: string; link: string; linkText: string; panel: Panel }
type Section = { id: string; nav: string; title: string; intro: string; rows: Row[] }

const featureSections: Section[] = [
  {
    id: 'install-button',
    nav: 'Install button',
    title: 'An install button that knows the platform.',
    intro: 'When the browser can install the app, a floating button appears in the bottom-right corner. On iPhone and iPad Safari, it shows an Add to Home Screen tip instead.',
    rows: [
      {
        title: 'The markup it prints',
        text: 'The button stays hidden until the browser fires beforeinstallprompt. A click opens the browser’s own install dialog, and the button hides again on appinstalled.',
        link: '/install-prompt.html#add-to-home-screen-install-prompt',
        linkText: 'Install prompt guide',
        panel: {
          id: 'install-markup',
          file: 'HTML',
          kind: 'html',
          code: `<div id="install-prompt" class="box-icon" style="display: none;" data-mode="install">
    <button id="install-button" class="circle" type="button" aria-label="Install app">
        <img src="https://example.com/logo.png" alt="Install App">
    </button>
    <div class="ios-tip">To install on iPhone or iPad, tap Share in Safari, then choose Add to Home Screen.</div>
</div>`,
        },
      },
      {
        title: 'Or leave it out',
        text: 'Set install-button to false and the button, its styles and its script are not printed. The service worker still registers.',
        link: '/configuration.html#install-button',
        linkText: 'The install-button option',
        panel: { id: 'install-off', file: 'config/pwa.php', kind: 'php', code: `'install-button' => false,` },
      },
    ],
  },
  {
    id: 'offline',
    nav: 'Offline',
    title: 'A page for when the network is gone.',
    intro: 'The published service worker caches one file, offline.html. When a page load fails, visitors see that page instead of the browser’s error.',
    rows: [
      {
        title: 'Network first, offline page second',
        text: 'Page loads try the network and fall back to the cached offline.html. Other requests use a cached copy when there is one, otherwise the network.',
        link: '/install-prompt.html#offline-fallback-page',
        linkText: 'Offline support guide',
        panel: {
          id: 'sw',
          file: 'public/sw.js',
          kind: 'js',
          highlight: 8,
          code: `const CACHE_NAME = "offline-cache-v1";
const OFFLINE_URL = '/offline.html';

self.addEventListener("fetch", (event) => {
    if (event.request.mode === 'navigate') {
        event.respondWith(
            fetch(event.request)
                .catch(() => {
                    return caches.match(OFFLINE_URL);
                })
        );
    } else {
        event.respondWith(
            caches.match(event.request)
                .then((response) => {
                    return response || fetch(event.request);
                })
        );
    }
});`,
        },
      },
      {
        title: 'Ship a new offline page',
        text: 'Browsers keep the copy they cached. After you edit public/offline.html, change CACHE_NAME: the new worker installs, and its activate step deletes the old cache.',
        link: '/install-prompt.html#changing-the-offline-page',
        linkText: 'Changing the offline page',
        panel: { id: 'cache-name', file: 'public/sw.js', kind: 'js', code: `const CACHE_NAME = "offline-cache-v2";` },
      },
    ],
  },
  {
    id: 'manifest',
    nav: 'Manifest',
    title: 'Your manifest, from one config file.',
    intro: 'config/pwa.php holds the name, colors, display mode and icons. erag:update-manifest writes them to public/manifest.json, with start_url set to /.',
    rows: [
      {
        title: 'The config file',
        text: 'The manifest values, the install button switch, console logging for the registration script, and the Livewire setting.',
        link: '/configuration.html',
        linkText: 'Configuration guide',
        panel: {
          id: 'config',
          file: 'config/pwa.php',
          kind: 'php',
          code: `return [
    // Show or hide the install prompt button globally on your site
    'install-button' => true,

    'manifest' => [
        'name' => 'Laravel PWA',
        'short_name' => 'LPT',
        'background_color' => '#6777ef',
        'display' => 'fullscreen',
        'description' => 'A Progressive Web Application setup for Laravel projects.',
        'theme_color' => '#6777ef',
        'icons' => [
            [
                'src' => 'logo.png',
                'sizes' => '512x512',
                'type' => 'image/png',
            ],
        ],
    ],

    // Toggle service worker logging in the browser console
    'debug' => env('APP_DEBUG', false),

    // Set to true if using Livewire to ensure smooth script loading
    'livewire-app' => false,
];`,
        },
      },
      {
        title: 'Change it at runtime',
        text: 'The PWA facade rewrites manifest.json from an array, for example from a settings screen. It replaces the whole file, so start from config(\'pwa.manifest\').',
        link: '/facade.html',
        linkText: 'Facade API guide',
        panel: {
          id: 'facade',
          file: 'PHP',
          kind: 'php',
          code: `use EragLaravelPwa\\Facades\\PWA;

$updated = PWA::update(array_merge(config('pwa.manifest'), $validated));`,
        },
      },
    ],
  },
  {
    id: 'logo',
    nav: 'Logo upload',
    title: 'Let an admin change the icon.',
    intro: 'processLogo() validates an uploaded PNG and saves it as public/logo.png. The manifest already points to logo.png, so nothing else changes.',
    rows: [
      {
        title: 'Validate and save',
        text: 'The upload must be a PNG in a field named logo, at least 512×512 pixels and up to 1 MB. Errors come back in the array, so redirect them yourself.',
        link: '/logo-upload.html',
        linkText: 'Logo upload guide',
        panel: {
          id: 'logo-upload',
          file: 'app/Http/Controllers/SettingsController.php',
          kind: 'php',
          highlight: 11,
          code: `namespace App\\Http\\Controllers;

use EragLaravelPwa\\Core\\PWA;
use Illuminate\\Http\\Request;
use Illuminate\\Routing\\Controller;

class SettingsController extends Controller
{
    public function uploadLogo(Request $request)
    {
        // Validates and processes the logo
        $response = PWA::processLogo($request);

        if ($response['status']) {
            return redirect()->back()->with('success', $response['message']);
        }

        // Validation errors come in 'errors', other failures in 'error'
        return redirect()->back()->withErrors($response['errors'] ?? ['logo' => $response['error']]);
    }
}`,
        },
      },
    ],
  },
  {
    id: 'frameworks',
    nav: 'Frameworks',
    title: 'Blade, Livewire or Inertia.',
    intro: 'Every stack renders its first page from a Blade layout, so the same two directives work in all of them.',
    rows: [
      {
        title: 'Livewire with wire:navigate',
        text: 'Adds data-navigate-once to the registration script, so Livewire runs it on the first page load and skips it on later visits.',
        link: '/frameworks.html#livewire-integration',
        linkText: 'Livewire integration',
        panel: { id: 'livewire', file: 'config/pwa.php', kind: 'php', code: `'livewire-app' => true,` },
      },
      {
        title: 'Inertia with Vue or React',
        text: 'Put both directives in the Inertia root view. Later visits are background requests, so the offline page shows on full page loads.',
        link: '/frameworks.html#inertia-js-vue-and-react',
        linkText: 'Inertia integration',
        panel: {
          id: 'inertia',
          file: 'resources/views/app.blade.php',
          kind: 'blade',
          code: `<head>
    @PwaHead
    @viteReactRefresh
    @vite(['resources/js/app.tsx', "resources/js/Pages/{$page['component']}.tsx"])
</head>
<body class="font-sans antialiased">
    @inertia
    @RegisterServiceWorkerScript
</body>`,
        },
      },
    ],
  },
]

const allPanels = [...quickStart.map((step) => step.panel), ...featureSections.flatMap((section) => section.rows.map((row) => row.panel))]
const rendered = Object.fromEntries(
  allPanels.map((panel) => [
    panel.id,
    panel.code.split('\n').map((line) => {
      const indent = panel.kind === 'terminal' ? 0 : line.length - line.trimStart().length
      // Long lines may break after ::, -> and \ (namespaces) in code, and after / in URLs, before anywhere else.
      // Only the text between tags gets break hints, never the tags themselves.
      // One pass, so a hint never lands inside a tag that another hint just added.
      const html = highlightLine(panel, line.slice(indent)).replace(/(<[^>]+>)|([^<]+)/g, (_, tag, text) =>
        tag ?? text.replace(/::|-&gt;|\\|\/(?=[\w-])/g, (match: string) =>
          match === '::' || match === '-&gt;' ? `<span class="nb">${match}</span><wbr>` : `${match}<wbr>`
        )
      )
      return { indent, html }
    }),
  ])
)

/* ---------- From first visit to home screen ---------- */

const flow = [
  { label: 'Page loads', note: '@PwaHead links the manifest' },
  { label: 'Service worker registers', note: '/sw.js, with the scope /' },
  { label: 'Offline page cached', note: 'Only /offline.html' },
  { label: 'Browser can install', note: 'The install button appears' },
  { label: 'Button clicked', note: 'The browser’s install dialog opens' },
  { label: 'Installed', note: 'The button hides again', last: true },
]

/* ---------- FAQ ---------- */

const faqs = [
  {
    q: 'Does this package require HTTPS?',
    a: 'Yes. Service workers and install prompts need a secure connection. Browsers treat localhost as secure, so local development works, but testing on other devices or on staging and production servers needs HTTPS.',
  },
  {
    q: 'Is it compatible with Livewire wire:navigate?',
    a: 'Yes. Set \'livewire-app\' => true in config/pwa.php. The package then adds data-navigate-once to the service worker script, so Livewire runs it only on the first page load and not again on every wire:navigate visit.',
  },
  {
    q: 'How do I update the application logo?',
    a: 'Replace the PNG at public/logo.png (at least 512×512 pixels). The manifest already points to logo.png, so no command is needed. To let an admin upload it from a form, use EragLaravelPwa\\Core\\PWA::processLogo($request), which checks the type, size and dimensions before saving.',
  },
  {
    q: 'Can I update the PWA manifest at runtime?',
    a: 'Yes. The PWA facade’s update() method rewrites public/manifest.json from an array, in a controller action or a background job. It replaces the whole file rather than merging, so pass every manifest value, for example by starting from config(\'pwa.manifest\').',
  },
  {
    q: 'Does it cache my pages for offline use?',
    a: 'No. The bundled service worker caches only offline.html. When a full page load fails, it shows that page instead of the browser error. CSS, JavaScript and other pages still come from the network. Edit the published public/sw.js if you need more caching.',
  },
  {
    q: 'Why don’t I see the install button?',
    a: 'The button stays hidden until the browser fires its beforeinstallprompt event, which needs HTTPS, a valid manifest and a registered service worker. It is also hidden when the app is already installed, and when install-button is false in config/pwa.php. On iPhone and iPad Safari it shows a short Add to Home Screen tip instead.',
  },
  {
    q: 'I changed config/pwa.php but nothing changed. Why?',
    a: 'manifest.json is a static file. Run php artisan erag:update-manifest after every change to the manifest array. If your config is cached, run php artisan config:clear or cache it again first.',
  },
  {
    q: 'Which Laravel versions are supported?',
    a: 'Laravel 8, 9, 10, 11, 12 and 13, on PHP 8.0 or newer.',
  },
]

const sectionNav = [
  { id: 'overview', label: 'Overview' },
  { id: 'quick-start', label: 'Quick start' },
  { id: 'how-it-works', label: 'How it works' },
  ...featureSections.map((section) => ({ id: section.id, label: section.nav })),
  { id: 'faq', label: 'FAQ' },
]
const activeSection = ref('overview')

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
const playing = ref(false)
const artCanvas = ref<HTMLCanvasElement | null>(null)
const navList = ref<HTMLElement | null>(null)
const flowList = ref<HTMLElement | null>(null)
const dotY = ref(0)
const dotReady = ref(false)
const flowRun = ref(false)
const flowDistance = ref({ x: 0, y: 0 })

const timers = new Set<ReturnType<typeof setTimeout>>()
const observers: IntersectionObserver[] = []
const cleanups: (() => void)[] = []
let disposed = false

// Still frame for reduced motion: the closing art at rest.
const ART_STILL = 2

const later = (ms: number, run: () => void) => {
  const timer = setTimeout(() => {
    timers.delete(timer)
    run()
  }, ms)
  timers.add(timer)
}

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

const countUp = () => {
  const start = performance.now()
  const duration = 900
  const step = (now: number) => {
    if (disposed) return
    const progress = Math.min((now - start) / duration, 1)
    const eased = 1 - (1 - progress) ** 3
    statTexts.value = stats.map((stat) =>
      progress >= 1 ? stat.text : Math.round(stat.target * eased).toLocaleString('en-US') + (stat.text.endsWith('+') ? '+' : '')
    )
    if (progress < 1) requestAnimationFrame(step)
  }
  requestAnimationFrame(step)
  // A background tab may pause animation frames: the real values always win.
  later(duration + 150, () => (statTexts.value = stats.map((stat) => stat.text)))
}

/* The red dot in the section nav slides to the active item. */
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

/* A red dot travels along the check's steps once, the first time they scroll into view. */
const measureFlow = () => {
  const dots = flowList.value?.querySelectorAll<HTMLElement>('.rh-flow-dot')
  if (!dots?.length) return
  const first = dots[0].getBoundingClientRect()
  const last = dots[dots.length - 1].getBoundingClientRect()
  flowDistance.value = { x: last.left - first.left, y: last.top - first.top }
}

/* The scene plays only while on screen and while the tab is visible. */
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

/* Colours for the closing art come from the same custom properties as the page, per theme. */
const cssValue = (name: string) => (root.value ? getComputedStyle(root.value).getPropertyValue(name).trim() : '')
const artPalette = () => ({
  text: cssValue('--rh-text') || '#f2ede5',
  muted: cssValue('--rh-scene-ink') || '#968c7f',
  accent: cssValue('--rh-accent') || '#e59a65',
  glow: Number(cssValue('--rh-glow')) || 0.2,
})

const startArtwork = (reduced: boolean) => {
  if (!artCanvas.value) return
  const art = createWordArt(artCanvas.value, artPalette)
  const artTime = () => (reduced ? ART_STILL : art.time)
  let visible = false

  // The loop runs only while on screen and while the tab is visible.
  const sync = () => {
    if (!reduced && visible && document.visibilityState !== 'hidden') art.play()
    else art.pause()
  }

  art.draw(reduced ? ART_STILL : 0)

  const observer = new IntersectionObserver((entries) => {
    visible = entries.some((entry) => entry.isIntersecting)
    sync()
  })
  observer.observe(artCanvas.value)
  observers.push(observer)

  // A theme switch only changes the colours: the loop keeps its time.
  const themeWatcher = new MutationObserver(() => art.repaint(artTime()))
  themeWatcher.observe(document.documentElement, { attributes: true, attributeFilter: ['class'] })

  const resizeWatcher = new ResizeObserver(() => {
    art.resize(artTime())
    measureFlow()
    placeDot()
  })
  resizeWatcher.observe(artCanvas.value)
  if (scene.value) resizeWatcher.observe(scene.value)
  document.addEventListener('visibilitychange', sync)

  cleanups.push(() => {
    art.pause()
    themeWatcher.disconnect()
    resizeWatcher.disconnect()
    document.removeEventListener('visibilitychange', sync)
  })
}

onMounted(() => {
  refreshStatus()
  watchSections()
  watchCarets()
  placeDot()
  measureFlow()
  const reduced = window.matchMedia('(prefers-reduced-motion: reduce)').matches
  watchScene(reduced)
  startArtwork(reduced)
  if (!root.value || reduced) {
    flowRun.value = true
    return
  }

  const fold = window.innerHeight
  const blocks = [...root.value.querySelectorAll<HTMLElement>('[data-reveal]')].filter((block) => block.getBoundingClientRect().top > fold)
  blocks.forEach((block) => block.classList.add('rh-hidden'))
  onceVisible(blocks, (block) => block.classList.remove('rh-hidden'))

  const numbers = root.value.querySelector('.rh-numbers')
  if (numbers && numbers.getBoundingClientRect().top > fold) {
    statTexts.value = stats.map((stat) => (stat.target === 0 ? stat.text : stat.text.endsWith('+') ? '0+' : '0'))
    barsIn.value = false
    onceVisible([numbers], () => {
      barsIn.value = true
      countUp()
    }, 0.35)
  }

  if (flowList.value) {
    onceVisible([flowList.value], () => {
      measureFlow()
      flowRun.value = true
    }, 0.5)
  }
})

onBeforeUnmount(() => {
  disposed = true
  timers.forEach((timer) => clearTimeout(timer))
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
          <p class="rh-eyebrow rh-rise">{{ packageName }}</p>
          <h1 id="rh-title" class="rh-rise" style="--rh-step: 1">Installable, offline-ready apps for Laravel.</h1>
          <p class="rh-hero-lead rh-rise" style="--rh-step: 2">
            A web app manifest, a service worker, an offline page and an install button for your
            Laravel application, from one Artisan command and two Blade directives.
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

    <!-- Scene: the published files and the two directives flow into a phone, which shows the
         install button, the offline page and the iPhone and iPad tip -->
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
          aria-label="A phone running a Laravel app. A round install button pulses in the corner and is tapped; with the network off the browser shows the offline page; on iPhone and iPad a tip explains Add to Home Screen."
        >
          <defs>
            <!-- The offline page's own background: offline.html, as the package publishes it -->
            <linearGradient id="ph-offline-bg" x1="0.43" y1="0" x2="0.57" y2="1">
              <stop offset="0.2" stop-color="#181722" />
              <stop offset="1" stop-color="#ff2d20" />
            </linearGradient>
          </defs>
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
          <!-- The install button: round, with the app's logo, pulsing in the bottom right corner -->
          <g class="ph-install">
            <circle class="ph-pulse" cx="124" cy="254" r="11" />
            <circle class="ph-button" cx="124" cy="254" r="11" />
            <rect class="ph-accent" x="118" y="248" width="12" height="12" rx="3.5" />
            <circle class="ph-tap" cx="124" cy="254" r="14" />
          </g>
          <!-- Offline: the browser shows offline.html, "CONNECTING" over a computer and a server -->
          <g class="ph-offline">
            <rect x="8" y="38" width="134" height="236" rx="8" fill="url(#ph-offline-bg)" />
            <text class="ph-connecting" x="75" y="131" text-anchor="middle">CONNECTING</text>
            <rect class="ph-white-line" x="34" y="144" width="26" height="18" rx="2" />
            <rect class="ph-white-line" x="37" y="150.5" width="20" height="5" rx="2.5" />
            <rect class="ph-white ph-loader" x="38.5" y="152" width="17" height="2" rx="1" />
            <rect class="ph-white" x="62" y="152.5" width="35" height="1" />
            <circle class="ph-white ph-byte" cx="62" cy="153" r="1.8" />
            <ellipse class="ph-server-base" cx="105" cy="161" rx="6" ry="2.4" />
            <rect class="ph-white" x="99" y="146" width="12" height="15" />
            <ellipse class="ph-server-top" cx="105" cy="146" rx="6" ry="2.4" />
          </g>
          <!-- iPhone and iPad: the button, with the Add to Home Screen tip under it -->
          <g class="ph-ios">
            <circle class="ph-pulse" cx="22.5" cy="235" r="9.5" />
            <circle class="ph-button" cx="22.5" cy="235" r="9.5" />
            <rect class="ph-accent" x="17.25" y="229.75" width="10.5" height="10.5" rx="3" />
            <rect class="ph-card" x="12" y="248" width="126" height="22" rx="5" />
            <rect class="ph-ink" x="19" y="254" width="70" height="4" rx="2" />
            <path class="ph-stroke is-accent is-thin" d="M95.5 253h-1.6v8h9.2v-8h-1.6M98.5 250v6.5M96.3 252.1l2.2-2.2 2.2 2.2" />
            <rect class="ph-ink is-faint" x="19" y="262" width="96" height="4" rx="2" />
          </g>
          <rect class="ph-faint" x="60" y="279" width="30" height="3" rx="1.5" />
        </svg>

        <ul class="ph-outcomes">
          <li v-for="outcome in outcomes" :key="outcome.id" class="ph-outcome" :class="`is-${outcome.id}`">
            <span class="ph-wire" aria-hidden="true"></span>
            <span class="ph-chip">
              <svg v-if="outcome.id === 'install'" class="rh-icon" viewBox="0 0 24 24" aria-hidden="true"><path d="M12 4v11M7 10.5l5 5 5-5M5 20h14" /></svg>
              <svg v-else-if="outcome.id === 'offline'" class="rh-icon" viewBox="0 0 24 24" aria-hidden="true"><path d="M2.5 9a14 14 0 0 1 19 0M6 12.5a9 9 0 0 1 12 0M9.5 16a4 4 0 0 1 5 0M3 3l18 18" /><circle cx="12" cy="19.5" r=".6" /></svg>
              <svg v-else class="rh-icon" viewBox="0 0 24 24" aria-hidden="true"><path d="M8.5 9.5H6v11h12v-11h-2.5M12 3v11M8.5 6.5 12 3l3.5 3.5" /></svg>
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
            <a :href="`${repository}/actions/workflows/lint.yml`" target="_blank" rel="noopener">
              <svg class="rh-icon is-filled" viewBox="0 0 24 24" aria-hidden="true"><path :d="githubPath" /></svg>
              {{ status.ci }}
            </a>
          </li>
          <li>
            <a :href="`https://packagist.org/packages/${packageName}`" target="_blank" rel="noopener">
              <svg class="rh-icon" viewBox="0 0 24 24" aria-hidden="true"><path d="M21 8 12 3 3 8v8l9 5 9-5V8Z" /><path d="M3 8l9 5 9-5M12 13v8" /></svg>
              {{ status.version }}
            </a>
          </li>
          <li>
            <a :href="`https://packagist.org/packages/${packageName}/stats`" target="_blank" rel="noopener">
              <svg class="rh-icon" viewBox="0 0 24 24" aria-hidden="true"><path d="M12 4v11M7 10l5 5 5-5M5 20h14" /></svg>
              {{ status.downloads }}
            </a>
          </li>
          <li>
            <a :href="`${repository}/blob/main/LICENSE`" target="_blank" rel="noopener">
              <svg class="rh-icon" viewBox="0 0 24 24" aria-hidden="true"><path d="M12 3v18M5 21h14M6 7h12M6 7l-3 7a3 3 0 0 0 6 0L6 7ZM18 7l-3 7a3 3 0 0 0 6 0l-3-7Z" /></svg>
              MIT
            </a>
          </li>
          <li>
            <a :href="withBase('/installation.html#requirements')">PHP 8.0+ · Laravel 8–13</a>
          </li>
          <li class="rh-status-sibling">
            <a href="/laravel-rust-pwa/" target="_self">Also for Laravel Rust <span aria-hidden="true">→</span></a>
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
          <!-- Overview -->
          <section id="rh-overview" class="rh-section" aria-labelledby="rh-overview-title" data-reveal>
            <p class="rh-eyebrow"><span class="rh-index">01</span>Overview</p>
            <h2 id="rh-overview-title">Five files. <span class="rh-muted">Two directives.</span></h2>
            <p class="rh-intro">One Artisan command publishes the manifest, the service worker, the offline page, the app icon and the config. Two Blade directives connect them to every page.</p>
            <div class="rh-numbers">
              <div v-for="(stat, index) in stats" :key="stat.label" class="rh-number">
                <span class="rh-number-value">{{ statTexts[index] }}</span>
                <span class="rh-number-label">{{ stat.label }}</span>
                <span class="rh-bar" aria-hidden="true">
                  <span class="rh-bar-fill" :class="{ 'is-accent': index === 0, 'is-in': barsIn }" :style="{ '--rh-fill': Math.max(stat.fill, stat.target ? 0.015 : 0) }"></span>
                </span>
                <span class="rh-number-note">{{ stat.note }}</span>
              </div>
            </div>
          </section>

          <!-- Quick start -->
          <section id="rh-quick-start" class="rh-section" aria-labelledby="rh-quick-start-title" data-reveal>
            <p class="rh-eyebrow"><span class="rh-index">02</span>Quick start</p>
            <h2 id="rh-quick-start-title">Up and running in four steps.</h2>
            <p class="rh-intro">Install the package, publish its files, add two directives to your layout, then write the manifest.</p>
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
                  <pre class="rh-panel-body"><code><span v-for="(line, lineIndex) in rendered[step.panel.id]" :key="lineIndex" class="rh-ln"><span class="rh-ln-no" aria-hidden="true">{{ lineIndex + 1 }}</span><span class="rh-ln-code" :style="{ '--indent': line.indent }"><span v-html="line.html || ' '"></span><span v-if="lineIndex === rendered[step.panel.id].length - 1" class="rh-caret" aria-hidden="true"></span></span></span></code></pre>
                </div>
              </li>
            </ol>
          </section>

          <!-- From first visit to home screen -->
          <section id="rh-how-it-works" class="rh-section" aria-labelledby="rh-how-title" data-reveal>
            <p class="rh-eyebrow"><span class="rh-index">03</span>How it works</p>
            <h2 id="rh-how-title">From first visit to home screen.</h2>
            <p class="rh-intro">What the two directives and the published service worker do, in order, on a browser that can install apps. On iPhone and iPad Safari, the button shows an Add to Home Screen tip instead.</p>
            <div
              ref="flowList"
              class="rh-flow"
              :class="{ 'is-run': flowRun }"
              :style="{ '--rh-run-x': `${flowDistance.x}px`, '--rh-run-y': `${flowDistance.y}px` }"
            >
              <ol class="rh-flow-steps">
              <li v-for="(step, index) in flow" :key="step.label" class="rh-flow-step" :class="{ 'is-last': step.last }" :style="{ '--rh-i': index }">
                <span class="rh-flow-dot" aria-hidden="true"></span>
                <span class="rh-flow-label">
                  <span v-if="step.last" class="rh-accent">{{ step.label }}</span>
                  <template v-else>{{ step.label }}</template>
                </span>
                <span class="rh-flow-note">{{ step.note }}</span>
              </li>
              </ol>
              <span class="rh-flow-runner" aria-hidden="true"></span>
            </div>
          </section>

          <!-- Feature sections -->
          <section
            v-for="(section, sectionIndex) in featureSections"
            :id="`rh-${section.id}`"
            :key="section.id"
            class="rh-section"
            :aria-labelledby="`rh-${section.id}-title`"
            data-reveal
          >
            <p class="rh-eyebrow"><span class="rh-index">{{ String(sectionIndex + 4).padStart(2, '0') }}</span>{{ section.nav }}</p>
            <h2 :id="`rh-${section.id}-title`">{{ section.title }}</h2>
            <p class="rh-intro">{{ section.intro }}</p>
            <div class="rh-rows">
              <div v-for="row in section.rows" :key="row.panel.id" class="rh-row">
                <div class="rh-row-text">
                  <h3>{{ row.title }}</h3>
                  <p>{{ row.text }}</p>
                  <a class="rh-more" :href="withBase(row.link)">{{ row.linkText }} <span aria-hidden="true">›</span></a>
                </div>
                <div class="rh-panel" :data-caret="row.panel.id" :class="{ 'is-current': caretAt === row.panel.id }">
                  <div class="rh-panel-head">
                    <span class="rh-panel-file">{{ row.panel.file }}</span>
                    <button
                      type="button"
                      class="rh-copy"
                      :class="{ 'is-copied': copied === row.panel.id }"
                      :aria-label="copied === row.panel.id ? 'Copied' : `Copy: ${row.title}`"
                      @click="copy(row.panel.id, row.panel.copy ?? row.panel.code)"
                    ></button>
                  </div>
                  <pre class="rh-panel-body"><code><span v-for="(line, lineIndex) in rendered[row.panel.id]" :key="lineIndex" class="rh-ln" :class="{ 'is-hl': row.panel.highlight === lineIndex }"><span class="rh-ln-no" aria-hidden="true">{{ lineIndex + 1 }}</span><span class="rh-ln-code" :style="{ '--indent': line.indent }"><span v-html="line.html || ' '"></span><span v-if="lineIndex === rendered[row.panel.id].length - 1" class="rh-caret" aria-hidden="true"></span></span></span></code></pre>
                </div>
              </div>
            </div>
          </section>

          <!-- FAQ -->
          <section id="rh-faq" class="rh-section" aria-labelledby="rh-faq-title" data-reveal>
            <p class="rh-eyebrow"><span class="rh-index">{{ String(sectionNav.length).padStart(2, '0') }}</span>FAQ</p>
            <h2 id="rh-faq-title">Questions.</h2>
            <div class="rh-faq">
              <details v-for="item in faqs" :key="item.q">
                <summary>
                  <span>{{ item.q }}</span>
                  <svg class="rh-chevron" viewBox="0 0 24 24" aria-hidden="true"><path d="M12 5v14M5 12h14" /></svg>
                </summary>
                <p>{{ item.a }}</p>
              </details>
            </div>
          </section>
        </div>
      </div>

      <!-- Closing -->
      <section class="rh-closing" aria-labelledby="rh-closing-title" data-reveal>
        <div class="rh-closing-text">
          <h2 id="rh-closing-title" class="rh-display">Make your Laravel app installable.</h2>
          <a class="rh-button" :href="withBase('/introduction.html')">Get started <span aria-hidden="true">›</span></a>
        </div>
        <canvas
          ref="artCanvas"
          class="rh-wordart"
          draggable="false"
          @contextmenu.prevent
          @dragstart.prevent
          role="img"
          aria-label="Text art: a browser window written in the names of the files the package publishes, with a phone over its corner written in the word install."
        ></canvas>
      </section>
    </div>

    <SiteFooter />
  </div>
</template>

<style scoped>
/* ---------- Palette: the same values as the section's guide pages (theme/style.css) ---------- */
.rh {
  --rh-bg: #ffffff;
  --rh-line: #e5e5e5;
  --rh-text: #171717;      /* 17.9:1 */
  --rh-text-2: #525252;    /* 7.8:1 */
  --rh-text-3: #6b6b6b;    /* 5.3:1 */
  --rh-accent: #b8301a;    /* 6.0:1 */
  --rh-pass: #4c7346;      /* 5.0:1 */
  --rh-button-bg: #171717;
  --rh-button-text: #ffffff;
  /* The artwork: neutral grey ink on white and a faint red glow. */
  --rh-scene-ink: #6b6b6b;
  --rh-scene-line: #d4d4d4;
  --rh-glow: 0.06;

  --tk-base: #262626;      /* 15.1:1 */
  --tk-k: #6a3d9c;         /* 6.9:1 */
  --tk-t: #7a5200;         /* 6.3:1 */
  --tk-f: #2b5a8a;         /* 6.5:1 */
  --tk-s: #3e6a30;         /* 5.8:1 */
  --tk-a: #6b6b6b;         /* 5.3:1 */
  --tk-no: #737373;        /* 4.7:1 */
  --tk-hl: rgba(184, 48, 26, 0.07);
  --rh-accent-line: rgba(184, 48, 26, 0.75);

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
  --rh-accent: #f26a52;    /* 6.2:1 */
  --rh-pass: #a9c3a0;      /* 9.8:1 */
  --rh-button-bg: #f2ede5;
  --rh-button-text: #14120f;
  --rh-scene-ink: #968c7f;
  --rh-scene-line: #302b25;
  --rh-glow: 0.2;

  --tk-base: #e4ddd2;      /* 13.9:1 */
  --tk-k: #c3a9dd;         /* 8.9:1 */
  --tk-t: #dcc38c;         /* 10.9:1 */
  --tk-f: #a0bfdc;         /* 9.8:1 */
  --tk-s: #adc69e;         /* 10.1:1 */
  --tk-a: #968c7f;         /* 5.7:1 */
  --tk-no: #8a8175;        /* 4.9:1 */
  --tk-hl: rgba(242, 106, 82, 0.08);
  --rh-accent-line: rgba(242, 106, 82, 0.7);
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

/* ---------- Scene: the files and directives flow into a phone, which shows the install button,
   the offline page and the iPhone and iPad tip ---------- */
.rh-scene {
  margin: 0;
  border-top: 1px solid var(--rh-line);
  border-bottom: 1px solid var(--rh-line);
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

/* The published files and the two directives, on the left, wired into the phone. */
.ph-routes,
.ph-outcomes {
  display: flex;
  flex-direction: column;
  margin: 0;
  padding: 0;
  list-style: none;
}

.ph-routes {
  gap: 24px;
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

.ph-ink.is-faint {
  opacity: 0.45;
}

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

.ph-stroke.is-thin {
  stroke-width: 1.2;
}

/* The install button and the tip, as the package draws them: a round button with the app's logo,
   and a card under it on iPhone and iPad. */
.ph-button,
.ph-card {
  fill: var(--rh-bg);
  stroke: var(--rh-text);
  stroke-width: 1.2;
}

.ph-pulse {
  fill: var(--rh-accent);
}

.ph-tap {
  fill: none;
  stroke: var(--rh-accent);
  stroke-width: 1.5;
}

/* The offline page keeps its own colours in both themes, as offline.html does. */
.ph-white {
  fill: #fff;
}

.ph-white-line {
  fill: none;
  stroke: #fff;
  stroke-width: 1.1;
}

.ph-server-top,
.ph-server-base {
  stroke: #fff;
  stroke-width: 1.1;
}

.ph-server-top {
  fill: #d3bbba;
}

.ph-server-base {
  fill: #eaecf4;
}

.ph-connecting {
  fill: #fff;
  font-family: var(--vp-font-family-base);
  font-size: 13px;
  font-weight: 300;
  letter-spacing: 0.6px;
}

/* Without motion, the scene shows one moment: the install button, online. The loop below moves
   through the three moments in turn. */
.ph-wifi-off,
.ph-offline,
.ph-ios,
.ph-tap,
.ph-pulse {
  opacity: 0;
}

.ph-install,
.ph-ios,
.ph-tap,
.ph-pulse,
.ph-byte {
  transform-box: fill-box;
  transform-origin: center;
}

.ph-loader {
  transform-box: fill-box;
  transform-origin: left center;
}

.ph-routes,
.ph-outcome,
.ph-install,
.ph-offline,
.ph-ios,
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
  animation-delay: calc(var(--ph-i, 0) * -0.675s);
  animation-play-state: var(--ph-play);
}

.ph-routes { animation-name: ph-network; }
.ph-install { animation-name: ph-install; }
.ph-tap { animation-name: ph-tap; }
.ph-wifi-on { animation-name: ph-online; }
.ph-wifi-off { animation-name: ph-offline; }
.ph-offline { animation-name: ph-offline-page; }
.ph-ios { animation-name: ph-ios; }
.ph-outcome.is-install { animation-name: ph-chip-install; }
.ph-outcome.is-offline { animation-name: ph-chip-offline; }
.ph-outcome.is-ios { animation-name: ph-chip-ios; }

/* The button's pulse, the offline page's fading word and its byte between computer and server. */
.ph-pulse {
  animation: ph-pulse 1.4s ease-out infinite both;
  animation-play-state: var(--ph-play);
}

.ph-connecting {
  animation: ph-fade 2.5s ease-in-out infinite both;
  animation-play-state: var(--ph-play);
}

.ph-byte {
  animation: ph-byte 2.4s linear infinite both;
  animation-play-state: var(--ph-play);
}

.ph-loader {
  animation: ph-loader 2.4s linear infinite both;
  animation-play-state: var(--ph-play);
}

@keyframes ph-packet {
  0% { opacity: 0; transform: translate3d(-100%, 0, 0); }
  15%, 85% { opacity: 1; }
  100% { opacity: 0; transform: translate3d(0, 0, 0); }
}

@keyframes ph-pulse {
  0% { opacity: 0.35; transform: scale(1); }
  100% { opacity: 0; transform: scale(1.9); }
}

/* Online, the browser offers to install: the button is tapped, and once installed it hides. */
@keyframes ph-install {
  0%, 20% { opacity: 1; transform: none; }
  23% { opacity: 1; transform: scale(0.92); }
  27%, 92% { opacity: 0; transform: scale(0.6); }
  100% { opacity: 1; transform: none; }
}

@keyframes ph-tap {
  0%, 20% { opacity: 0; transform: scale(0.3); }
  22% { opacity: 0.7; }
  29%, 100% { opacity: 0; transform: scale(1.5); }
}

/* Then the network goes: the next page load gets offline.html, and requests stop. */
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

@keyframes ph-offline-page {
  0%, 32% { opacity: 0; }
  35%, 59% { opacity: 1; }
  62%, 100% { opacity: 0; }
}

@keyframes ph-network {
  0%, 30% { opacity: 1; }
  33%, 60% { opacity: 0.3; }
  63%, 100% { opacity: 1; }
}

@keyframes ph-fade {
  0%, 100% { opacity: 1; }
  50% { opacity: 0.15; }
}

@keyframes ph-byte {
  0% { opacity: 0; transform: translate3d(0, 0, 0); }
  4%, 46% { opacity: 1; }
  50% { opacity: 0; transform: translate3d(35px, 0, 0); }
  54%, 96% { opacity: 1; }
  100% { opacity: 0; transform: translate3d(0, 0, 0); }
}

@keyframes ph-loader {
  0% { transform: scaleX(0.12); }
  100% { transform: scaleX(1); }
}

/* Back online, on iPhone and iPad: the button shows the Add to Home Screen tip. */
@keyframes ph-ios {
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

@keyframes ph-chip-ios {
  0%, 66% { opacity: 0.4; }
  70%, 88% { opacity: 1; }
  92%, 100% { opacity: 0.4; }
}

/* The two animations are pictures to look at, not images to save: no image menu on right-click
   or long-press, no dragging and no selection. The rest of the page keeps its normal menu. */
.rh-scene,
.rh-wordart {
  -webkit-user-select: none;
  user-select: none;
  -webkit-user-drag: none;
  -webkit-touch-callout: none;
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

/* The red dot rides on the column's right-hand line. */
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

/* ---------- Numbers ---------- */
.rh-numbers {
  display: grid;
  grid-template-columns: repeat(3, minmax(0, 1fr));
  margin-top: 40px;
  border-top: 1px solid var(--rh-line);
}

.rh-number {
  display: flex;
  flex-direction: column;
  gap: 4px;
  padding: 28px 24px 0 0;
}

.rh-number + .rh-number {
  padding-left: 24px;
  border-left: 1px solid var(--rh-line);
}

.rh-number-value {
  font-family: var(--vp-font-family-mono);
  font-size: 36px;
  line-height: 1.12;
  font-weight: 500;
  letter-spacing: -0.03em;
  font-variant-numeric: tabular-nums;
  color: var(--rh-text);
}

.rh-number-label {
  font-size: 13px;
  color: var(--rh-text-2);
}

.rh-bar {
  display: block;
  height: 2px;
  margin: 16px 0 8px;
  background: var(--rh-line);
  overflow: hidden;
}

.rh-bar-fill {
  display: block;
  height: 100%;
  background: var(--rh-text-3);
  transform: scaleX(0);
  transform-origin: left;
  transition: transform 600ms cubic-bezier(0.16, 1, 0.3, 1);
}

.rh-bar-fill.is-in {
  transform: scaleX(var(--rh-fill));
}

.rh-bar-fill.is-accent {
  background: var(--rh-accent);
}

.rh-number-note {
  display: inline-flex;
  align-items: center;
  gap: 8px;
  font-size: 13px;
  color: var(--rh-text-3);
}

.rh-number-note a {
  display: inline-flex;
  color: var(--rh-text-2);
}

.rh-number-note a:hover {
  color: var(--rh-text);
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
  background: linear-gradient(90deg, var(--rh-accent-line), transparent 42%);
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

/* ---------- How a check works ---------- */
.rh-flow {
  position: relative;
  margin-top: 48px;
}

.rh-flow-steps {
  display: grid;
  grid-template-columns: repeat(7, minmax(0, 1fr));
  gap: 0 16px;
  margin: 0;
  padding: 0;
  list-style: none;
}

.rh-flow-step {
  position: relative;
  display: flex;
  flex-direction: column;
  gap: 4px;
  padding-top: 26px;
}

/* The line runs through the dots. */
.rh-flow-step::before {
  content: '';
  position: absolute;
  top: 5px;
  left: 0;
  right: -16px;
  height: 1px;
  background: var(--rh-line);
}

.rh-flow-step.is-last::before {
  display: none;
}

.rh-flow-dot {
  position: absolute;
  top: 0;
  left: 0;
  width: 11px;
  height: 11px;
  border: 1px solid var(--rh-text-3);
  border-radius: 50%;
  background: var(--rh-bg);
  transition: border-color 300ms ease-out;
}

/* Each dot lights up as the runner passes it. */
.is-run .rh-flow-dot {
  border-color: var(--rh-text);
  transition-delay: calc(var(--rh-i) * 260ms);
}

.is-last .rh-flow-dot,
.is-run .is-last .rh-flow-dot {
  border-color: var(--rh-accent);
}

.rh-flow-runner {
  position: absolute;
  top: 0;
  left: 0;
  width: 11px;
  height: 11px;
  border-radius: 50%;
  background: var(--rh-accent);
  opacity: 0;
}

.is-run .rh-flow-runner {
  opacity: 1;
  transform: translate3d(var(--rh-run-x), var(--rh-run-y), 0);
  transition: transform 1600ms cubic-bezier(0.45, 0, 0.2, 1), opacity 300ms ease-out;
}

.rh-flow-label {
  font-size: 13px;
  font-weight: 600;
  line-height: 1.4;
  color: var(--rh-text);
}

.rh-flow-note {
  font-size: 13px;
  line-height: 1.5;
  color: var(--rh-text-3);
}

.rh-accent {
  color: var(--rh-accent);
}

/* ---------- FAQ ---------- */
.rh-faq {
  margin-top: 40px;
  border-top: 1px solid var(--rh-line);
}

.rh-faq details {
  border-bottom: 1px solid var(--rh-line);
}

.rh-faq summary {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 16px;
  padding: 16px 0;
  font-size: 15px;
  font-weight: 500;
  color: var(--rh-text);
  cursor: pointer;
  list-style: none;
}

.rh-faq summary::-webkit-details-marker {
  display: none;
}

.rh-chevron {
  flex: none;
  width: 15px;
  height: 15px;
  fill: none;
  stroke: var(--rh-text-3);
  stroke-width: 1.6;
  stroke-linecap: round;
  transition: transform 300ms cubic-bezier(0.16, 1, 0.3, 1);
}

.rh-faq details[open] .rh-chevron {
  transform: rotate(45deg);
}

.rh-faq details p {
  max-width: 640px;
  margin: 0;
  padding: 0 0 20px;
  font-size: 14px;
  color: var(--rh-text-2);
}

.rh-faq details[open] p {
  animation: rh-faq-in 300ms ease-out;
}

@keyframes rh-faq-in {
  from {
    opacity: 0;
    transform: translate3d(0, -4px, 0);
  }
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

.rh-wordart {
  display: block;
  width: 100%;
  max-width: 560px;
  justify-self: end;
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

  .rh-closing {
    grid-template-columns: minmax(0, 1fr);
  }

  .rh-wordart {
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

  .rh-numbers {
    grid-template-columns: minmax(0, 1fr);
  }

  .rh-number,
  .rh-number + .rh-number {
    padding: 24px 0;
    border-left: 0;
  }

  .rh-number + .rh-number {
    border-top: 1px solid var(--rh-line);
  }

  /* The flow turns vertical: the line runs down the left. */
  .rh-flow {
    margin-top: 40px;
  }

  .rh-flow-steps {
    grid-template-columns: minmax(0, 1fr);
    gap: 0;
  }

  .rh-flow-step {
    padding: 0 0 24px 28px;
  }

  .rh-flow-step::before {
    top: 6px;
    bottom: -6px;
    left: 5px;
    right: auto;
    width: 1px;
    height: auto;
  }

  .is-run .rh-flow-dot {
    transition-delay: calc(var(--rh-i) * 260ms);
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

  .rh-bar-fill {
    transform: scaleX(var(--rh-fill));
  }
}
</style>
