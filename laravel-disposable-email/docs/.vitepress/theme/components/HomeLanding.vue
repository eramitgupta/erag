<script setup lang="ts">
import { withBase } from 'vitepress'
import { nextTick, onBeforeUnmount, onMounted, ref, watch } from 'vue'
import { createHeroScene } from './hero-scene'
import { createWordArt } from './word-art'
import SiteFooter from './SiteFooter.vue'

const repository = 'https://github.com/eramitgupta/laravel-disposable-email'
const blocklist = 'https://github.com/eramitgupta/disposable-email'
const packageName = 'erag/laravel-disposable-email'
const installCommand = `composer require ${packageName}`
const githubPath = 'M12 2a10 10 0 0 0-3.16 19.49c.5.09.68-.22.68-.48v-1.7c-2.78.6-3.37-1.34-3.37-1.34-.45-1.16-1.11-1.47-1.11-1.47-.91-.62.07-.6.07-.6 1 .07 1.53 1.03 1.53 1.03.9 1.52 2.34 1.08 2.91.83.09-.65.35-1.08.63-1.33-2.22-.25-4.55-1.11-4.55-4.94 0-1.09.39-1.98 1.03-2.68-.1-.25-.45-1.27.1-2.64 0 0 .84-.27 2.75 1.02a9.56 9.56 0 0 1 5 0c1.91-1.29 2.75-1.02 2.75-1.02.55 1.37.2 2.39.1 2.64.64.7 1.03 1.59 1.03 2.68 0 3.84-2.34 4.68-4.57 4.93.36.31.68.92.68 1.85v2.75c0 .27.18.58.69.48A10 10 0 0 0 12 2Z'

/* ---------- Status row: today's values, refreshed from the same sources as the badges ---------- */

const status = ref({ ci: 'CI passing', version: 'v5.3.0', downloads: '363k downloads' })

const refreshStatus = async () => {
  const read = async (url: string) => {
    const response = await fetch(url)
    if (!response.ok) throw new Error(String(response.status))
    return (await response.json()) as { message?: string }
  }
  try {
    const [ci, version, downloads] = await Promise.all([
      read('https://img.shields.io/github/actions/workflow/status/eramitgupta/laravel-disposable-email/run_tests.yml.json?branch=main'),
      read(`https://img.shields.io/packagist/v/${packageName}.json`),
      read(`https://img.shields.io/packagist/dt/${packageName}.json`),
    ])
    if (ci.message) status.value.ci = `CI ${ci.message}`
    if (version.message) status.value.version = version.message
    if (downloads.message) status.value.downloads = `${downloads.message} downloads`
  } catch {
    // Keep the values in the HTML.
  }
}

/* ---------- Numbers ---------- */

const stats = [
  { target: 3750, text: '3,750', label: 'built-in domains', fill: 0.025 },
  { target: 148000, text: '148,000+', label: 'synced domains', fill: 1 },
  { target: 0, text: '0', label: 'third-party API calls', fill: 0 },
]
// The real values are in the HTML; the count-up starts from zero only once the row scrolls in.
const statTexts = ref(stats.map((stat) => stat.text))
const barsIn = ref(true)

/* ---------- Code panels ---------- */

type PanelKind = 'php' | 'blade' | 'terminal'
type Panel = { id: string; file: string; kind: PanelKind; code: string; copy?: string; highlight?: number }

const escapeHtml = (text: string) => text.replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;')

const phpKeywords = new Set([
  'use', 'namespace', 'class', 'extends', 'implements', 'public', 'protected', 'private', 'function', 'return',
  'new', 'fn', 'static', 'true', 'false', 'null', 'array', 'string', 'bool', 'void', 'int', 'if', 'else',
  'foreach', 'as', 'self',
])

const highlightPhp = (line: string) => {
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
      if (phpKeywords.has(word)) html += `<span class="t-k">${word}</span>`
      else if (next === '(') html += `<span class="t-f">${word}</span>`
      else if (/^[A-Z]/.test(word)) html += `<span class="t-t">${word}</span>`
      else html += word
    } else html += escapeHtml(text)
  }
  return html
}

const highlightLine = (panel: Panel, line: string) => {
  switch (panel.kind) {
    case 'php':
      return highlightPhp(line)
    case 'blade':
      return escapeHtml(line).replace(/(@\w+)/g, '<span class="t-k">$1</span>')
    case 'terminal':
      if (line.startsWith('$ ')) return `<span class="t-p">$</span> ${escapeHtml(line.slice(2))}`
      if (line.startsWith('Sync complete')) return `<span class="t-ok">${escapeHtml(line)}</span>`
      return `<span class="t-o">${escapeHtml(line)}</span>`
  }
}

// Every example is the one on its guide page, shown once.
const quickStart: { title: string; text: string; link: string; panel: Panel }[] = [
  {
    title: 'Install the package',
    text: 'Composer adds it to your application. Package discovery registers the service provider.',
    link: '/getting-started.html#install-the-package',
    panel: { id: 'composer', file: 'Terminal', kind: 'terminal', code: `$ ${installCommand}`, copy: installCommand },
  },
  {
    title: 'Publish the configuration',
    text: 'The installer publishes config/disposable-email.php and clears the package cache.',
    link: '/getting-started.html#publish-the-configuration',
    panel: { id: 'publish', file: 'Terminal', kind: 'terminal', code: '$ php artisan erag:install-disposable-email', copy: 'php artisan erag:install-disposable-email' },
  },
  {
    title: 'Sync the domain list',
    text: 'About 3,750 domains ship with the package. The sync command downloads the maintained list.',
    link: '/domains/sync.html',
    panel: { id: 'sync', file: 'Terminal', kind: 'terminal', code: '$ php artisan erag:sync-disposable-email-list', copy: 'php artisan erag:sync-disposable-email-list' },
  },
]

type Row = { title: string; text: string; link: string; linkText: string; panel: Panel }
type Section = { id: string; nav: string; title: string; intro: string; rows: Row[] }

const featureSections: Section[] = [
  {
    id: 'validation',
    nav: 'Validation',
    title: 'One rule on your input.',
    intro: 'Add disposable_email to a field’s rules and Laravel does the rest. Most registration, contact and newsletter forms only need this.',
    rows: [
      {
        title: 'The disposable_email rule',
        text: 'A disposable address fails with “The email belongs to an unauthorized email provider.” Put bail first, so a value without @ shows one message.',
        link: '/validation/basic.html',
        linkText: 'Validation guide',
        panel: {
          id: 'register',
          file: 'app/Http/Controllers/RegisterController.php',
          kind: 'php',
          highlight: 15,
          code: `<?php

namespace App\\Http\\Controllers;

use App\\Models\\User;
use Illuminate\\Http\\RedirectResponse;
use Illuminate\\Http\\Request;
use Illuminate\\Support\\Facades\\Hash;

class RegisterController extends Controller
{
    public function store(Request $request): RedirectResponse
    {
        $validated = $request->validate([
            'name' => ['required', 'string', 'max:255'],
            'email' => ['bail', 'required', 'email', 'disposable_email', 'unique:users,email'],
            'password' => ['required', 'confirmed', 'min:8'],
        ]);

        User::create([
            'name' => $validated['name'],
            'email' => $validated['email'],
            'password' => Hash::make($validated['password']),
        ]);

        return redirect('/dashboard');
    }
}`,
        },
      },
      {
        title: 'Format and MX checks too',
        text: 'Modes are Laravel’s own email validators, passed through by the package: disposable_email:rfc,dns runs the same checks as email:rfc,dns, then the disposable lookup.',
        link: '/advanced/rfc-dns.html',
        linkText: 'RFC / DNS guide',
        panel: {
          id: 'modes',
          file: 'PHP',
          kind: 'php',
          code: `'email' => ['required', 'disposable_email:rfc'];
'email' => ['required', 'disposable_email:dns'];
'email' => ['required', 'disposable_email:rfc,dns'];`,
        },
      },
    ],
  },
  {
    id: 'runtime',
    nav: 'Runtime',
    title: 'Check addresses anywhere.',
    intro: 'The Disposable facade gives a plain true or false outside request validation: in services, queued jobs, listeners and Blade views.',
    rows: [
      {
        title: 'Email and domain checks',
        text: 'Flag a signup for review instead of blocking it, or scan the users you already have. A subdomain of a listed domain counts too.',
        link: '/runtime/checks.html',
        linkText: 'Runtime checks',
        panel: {
          id: 'checks',
          file: 'PHP',
          kind: 'php',
          code: `use EragLaravelDisposableEmail\\Facades\\Disposable;

Disposable::email('john@mailinator.com');       // true, bundled list
Disposable::email('john@mail.mailinator.com');  // true, parent domain is listed
Disposable::domain('mailinator.com');           // true
Disposable::domain('john@mailinator.com');      // true, the domain is taken from the email
Disposable::email('john@gmail.com');            // false
Disposable::email('not-an-email');              // false
Disposable::email('');                          // false`,
        },
      },
      {
        title: 'In Blade views',
        text: '@disposableEmail shows a badge or a notice for a disposable address. It is for display only: blocking bad input still belongs in validation.',
        link: '/runtime/blade.html',
        linkText: 'Blade conditional',
        panel: {
          id: 'blade',
          file: 'Blade',
          kind: 'blade',
          code: `@disposableEmail($email)
    ...
@else
    ...
@enddisposableEmail`,
        },
      },
    ],
  },
  {
    id: 'sync',
    nav: 'Sync',
    title: 'Sync the maintained list.',
    intro: 'The maintained remote list holds 148,000+ domains (as of November 2026) and changes often. New throwaway services are blocked without a package update.',
    rows: [
      {
        title: 'Only new domains are added',
        text: 'The command adds only the domains your local file doesn’t have, keeping the existing lines exactly as they are. A failed download leaves the file untouched.',
        link: '/domains/sync.html',
        linkText: 'Remote sync guide',
        panel: {
          id: 'resync',
          file: 'Terminal',
          kind: 'terminal',
          copy: 'php artisan erag:sync-disposable-email-list',
          code: `$ php artisan erag:sync-disposable-email-list
Fetching: https://raw.githubusercontent.com/eramitgupta/disposable-email/main/disposable_email.txt
No new domains found in [https://raw.githubusercontent.com/eramitgupta/disposable-email/main/disposable_email.txt]. /var/www/app/storage/app/blacklist_file/disposable_email.txt is already up to date.

Sync complete. Synced: 1. Failed: 0.`,
        },
      },
    ],
  },
  {
    id: 'configuration',
    nav: 'Configuration',
    title: 'Configure it in one file.',
    intro: 'The installer publishes config/disposable-email.php. Change only what you need.',
    rows: [
      {
        title: 'The config file',
        text: 'Where the lists live, which remote lists to sync, the whitelist, and whether parent domains of listed ones are blocked.',
        link: '/configuration.html',
        linkText: 'Configuration guide',
        panel: {
          id: 'config',
          file: 'config/disposable-email.php',
          kind: 'php',
          code: `return [
    'blacklist_file' => storage_path('app/blacklist_file'),

    'remote_url' => [
       'https://raw.githubusercontent.com/eramitgupta/disposable-email/main/disposable_email.txt',
    ],

    'sync_timeout' => 30,

    'cache_enabled' => false,
    'cache_ttl' => 60,

    'whitelist' => [
        // 'example.com',
    ],

    'block_subdomains' => true,
];`,
        },
      },
      {
        title: 'Cache the combined list',
        text: 'Without caching, every check reads and parses every .txt file in your blacklist_file directory. With it, the combined list is built once and kept in your Laravel cache.',
        link: '/advanced/cache.html',
        linkText: 'Caching guide',
        panel: {
          id: 'cache',
          file: 'config/disposable-email.php',
          kind: 'php',
          code: `'cache_enabled' => true,
'cache_ttl' => 3600,`,
        },
      },
    ],
  },
  {
    id: 'scheduling',
    nav: 'Scheduling',
    title: 'Schedule the sync.',
    intro: 'Laravel’s scheduler keeps your copy of the remote list current, so nobody has to run the command by hand.',
    rows: [
      {
        title: 'Every day, in routes/console.php',
        text: 'The maintained list is updated daily, so a daily schedule is usually enough. On Laravel 10, add it to the schedule method in app/Console/Kernel.php.',
        link: '/advanced/schedule.html',
        linkText: 'Schedule sync guide',
        panel: {
          id: 'schedule',
          file: 'routes/console.php',
          kind: 'php',
          code: `use Illuminate\\Support\\Facades\\Schedule;

Schedule::command('erag:sync-disposable-email-list')
    ->daily()
    ->withoutOverlapping()
    ->appendOutputTo(storage_path('logs/disposable-sync.log'));`,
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

/* ---------- How a check works ---------- */

const flow = [
  { label: 'Email', note: 'Trimmed and lowercased' },
  { label: 'Domain extracted', note: 'The part after @' },
  { label: 'Whitelist', note: 'A match always passes' },
  { label: 'Bundled list', note: 'About 3,750 domains' },
  { label: 'Your .txt files', note: 'Synced and custom lists' },
  { label: 'Parent domains', note: 'When block_subdomains is on' },
  { label: 'Allowed or blocked', note: 'Fails with the rule’s message', last: true },
]

/* ---------- FAQ ---------- */

const faqs = [
  {
    q: 'Does it call a third-party API?',
    a: 'No. Checks run inside your application against local lists: no outbound HTTP calls and no API key. Only the sync command downloads lists.',
  },
  {
    q: 'How often should I sync the list?',
    a: 'The maintained list is updated daily, so a daily schedule is usually enough. Add Schedule::command(\'erag:sync-disposable-email-list\')->daily() to routes/console.php.',
  },
  {
    q: 'Can it check the address format and MX records too?',
    a: 'Yes. Pass modes to the rule: disposable_email:rfc checks RFC 5322 syntax, disposable_email:dns looks up MX records, and disposable_email:rfc,dns does both before the disposable lookup.',
  },
  {
    q: 'Does it work before the first sync?',
    a: 'Yes. About 3,750 domains ship with the package, so checks work right after installing. The sync command adds the full maintained list.',
  },
  {
    q: 'Which Laravel versions are supported?',
    a: 'Laravel 10, 11, 12 and 13, on PHP 8.1 or newer.',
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
const sceneCanvas = ref<HTMLCanvasElement | null>(null)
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

// Still frames for reduced motion: an address mid-flash at the shield, and the art at rest.
const SCENE_STILL = 9.6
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

/* Colours for the canvases come from the same custom properties as the page, per theme. */
const cssValue = (name: string) => (root.value ? getComputedStyle(root.value).getPropertyValue(name).trim() : '')
const scenePalette = () => ({
  text: cssValue('--rh-text') || '#f5f5f5',
  muted: cssValue('--rh-scene-ink') || '#949494',
  line: cssValue('--rh-scene-line') || '#34302a',
  accent: cssValue('--rh-accent') || '#e59a65',
  pass: cssValue('--rh-pass') || '#a9c3a0',
  bg: cssValue('--rh-bg') || '#000000',
  glow: Number(cssValue('--rh-glow')) || 0.2,
})
const artPalette = () => ({
  text: cssValue('--rh-text') || '#f5f5f5',
  muted: cssValue('--rh-scene-ink') || '#949494',
  accent: cssValue('--rh-accent') || '#e59a65',
  glow: Number(cssValue('--rh-glow')) || 0.2,
})

const startArtwork = (reduced: boolean) => {
  if (!sceneCanvas.value || !artCanvas.value) return
  const scene = createHeroScene(sceneCanvas.value, scenePalette)
  const art = createWordArt(artCanvas.value, artPalette)
  const visible = new Map<Element, boolean>()
  const sceneTime = () => (reduced ? SCENE_STILL : scene.time)
  const artTime = () => (reduced ? ART_STILL : art.time)

  // Loops run only while on screen and while the tab is visible.
  const sync = () => {
    const hidden = document.visibilityState === 'hidden'
    for (const [canvas, player] of [[sceneCanvas.value, scene], [artCanvas.value, art]] as const) {
      if (!canvas) continue
      if (!reduced && !hidden && visible.get(canvas)) player.play()
      else player.pause()
    }
  }

  if (reduced) {
    scene.draw(SCENE_STILL)
    art.draw(ART_STILL)
  } else {
    scene.draw(0)
    art.draw(0)
  }

  const observer = new IntersectionObserver((entries) => {
    for (const entry of entries) visible.set(entry.target, entry.isIntersecting)
    sync()
  })
  observer.observe(sceneCanvas.value)
  observer.observe(artCanvas.value)
  observers.push(observer)

  // A theme switch only changes the colours: the loops keep their time.
  const themeWatcher = new MutationObserver(() => {
    scene.repaint(sceneTime())
    art.repaint(artTime())
  })
  themeWatcher.observe(document.documentElement, { attributes: true, attributeFilter: ['class'] })

  const resizeWatcher = new ResizeObserver(() => {
    scene.resize(sceneTime())
    art.resize(artTime())
    measureFlow()
    placeDot()
  })
  resizeWatcher.observe(sceneCanvas.value)
  resizeWatcher.observe(artCanvas.value)

  const onScroll = () => scene.setScroll(window.scrollY)
  window.addEventListener('scroll', onScroll, { passive: true })
  document.addEventListener('visibilitychange', sync)

  cleanups.push(() => {
    scene.pause()
    art.pause()
    themeWatcher.disconnect()
    resizeWatcher.disconnect()
    window.removeEventListener('scroll', onScroll)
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
          <h1 id="rh-title" class="rh-rise" style="--rh-step: 1">Disposable email protection for Laravel.</h1>
          <p class="rh-hero-lead rh-rise" style="--rh-step: 2">
            Detect and block disposable, temporary and fake email addresses.
            Every check runs inside your application, with no third-party API.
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

    <!-- Scene: envelopes pass through a red shield -->
    <figure class="rh-scene rh-rise" style="--rh-step: 4" @contextmenu.prevent @dragstart.prevent>
      <canvas
        ref="sceneCanvas"
        class="rh-scene-canvas"
        draggable="false"
        role="img"
        aria-label="Envelopes flow through a red shield. Addresses at gmail.com and company.com pass through; addresses at mailinator.com, yopmail.com and tempmail.com stop at the shield and fade out."
      ></canvas>
    </figure>

    <!-- Status: its lines run the full width, like the scene's -->
    <div class="rh-statusband">
      <div class="rh-frame">
        <ul class="rh-status" aria-label="Project status">
          <li>
            <a :href="`${repository}/actions/workflows/run_tests.yml`" target="_blank" rel="noopener">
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
            <a :href="withBase('/getting-started.html')">PHP 8.1+ · Laravel 10–13</a>
          </li>
          <li class="rh-status-sibling">
            <a href="/laravel-rust-disposable-email/" target="_self">Also for Laravel Rust <span aria-hidden="true">→</span></a>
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
            <h2 id="rh-overview-title">Local lists. <span class="rh-muted">No external calls.</span></h2>
            <p class="rh-intro">The package checks the domain part of an email address against lists of known disposable providers, inside your application.</p>
            <div class="rh-numbers">
              <div v-for="(stat, index) in stats" :key="stat.label" class="rh-number">
                <span class="rh-number-value">{{ statTexts[index] }}</span>
                <span class="rh-number-label">{{ stat.label }}</span>
                <span class="rh-bar" aria-hidden="true">
                  <span class="rh-bar-fill" :class="{ 'is-accent': index === 1, 'is-in': barsIn }" :style="{ '--rh-fill': Math.max(stat.fill, stat.target ? 0.015 : 0) }"></span>
                </span>
                <span v-if="index === 1" class="rh-number-note">
                  Updated daily
                  <a :href="blocklist" target="_blank" rel="noopener" aria-label="The Disposable Email Blocklist on GitHub">
                    <svg class="rh-icon is-filled" viewBox="0 0 24 24" aria-hidden="true"><path :d="githubPath" /></svg>
                  </a>
                </span>
                <span v-else class="rh-number-note">{{ index === 0 ? 'Ships with the package' : 'Checks run locally' }}</span>
              </div>
            </div>
          </section>

          <!-- Quick start -->
          <section id="rh-quick-start" class="rh-section" aria-labelledby="rh-quick-start-title" data-reveal>
            <p class="rh-eyebrow"><span class="rh-index">02</span>Quick start</p>
            <h2 id="rh-quick-start-title">Up and running in three steps.</h2>
            <p class="rh-intro">Install the package, publish the configuration, then sync the list.</p>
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

          <!-- How a check works -->
          <section id="rh-how-it-works" class="rh-section" aria-labelledby="rh-how-title" data-reveal>
            <p class="rh-eyebrow"><span class="rh-index">03</span>How it works</p>
            <h2 id="rh-how-title">How a check works.</h2>
            <p class="rh-intro">The rule trims and lowercases the value, takes the part after @, and looks it up in this order. Plain disposable_email doesn’t check the address format: add email, or the rfc and dns modes.</p>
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
                  <template v-if="step.last">Allowed or <span class="rh-accent">blocked</span></template>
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
          <h2 id="rh-closing-title" class="rh-display">Keep fake signups out.</h2>
          <a class="rh-button" :href="withBase('/introduction.html')">Get started <span aria-hidden="true">›</span></a>
        </div>
        <canvas
          ref="artCanvas"
          class="rh-wordart"
          draggable="false"
          @contextmenu.prevent
          @dragstart.prevent
          role="img"
          aria-label="Text art: an envelope written in disposable domain names, with a shield over its corner written in the word blocked."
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
  --rh-bg: #000000;
  --rh-line: #262626;
  --rh-text: #f5f5f5;      /* 19.3:1 */
  --rh-text-2: #b3b3b3;    /* 10.0:1 */
  --rh-text-3: #949494;    /* 6.9:1 */
  --rh-accent: #f26a52;    /* 7.0:1 */
  --rh-pass: #a9c3a0;      /* 11.0:1 */
  --rh-button-bg: #f5f5f5;
  --rh-button-text: #000000;
  --rh-scene-ink: #949494;
  --rh-scene-line: #2a2a2a;
  --rh-glow: 0.2;

  --tk-base: #e5e5e5;      /* 16.7:1 */
  --tk-k: #c3a9dd;         /* 10.0:1 */
  --tk-t: #dcc38c;         /* 12.2:1 */
  --tk-f: #a0bfdc;         /* 11.0:1 */
  --tk-s: #adc69e;         /* 11.3:1 */
  --tk-a: #949494;         /* 6.9:1 */
  --tk-no: #8a8a8a;        /* 6.1:1 */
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

/* ---------- Scene ---------- */
.rh-scene {
  margin: 0;
  border-top: 1px solid var(--rh-line);
  border-bottom: 1px solid var(--rh-line);
}

.rh-scene-canvas {
  display: block;
  width: 100%;
  height: 300px;
  -webkit-mask-image: linear-gradient(90deg, transparent, #000 9%, #000 91%, transparent);
  mask-image: linear-gradient(90deg, transparent, #000 9%, #000 91%, transparent);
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

  .rh-scene-canvas {
    height: 220px;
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
