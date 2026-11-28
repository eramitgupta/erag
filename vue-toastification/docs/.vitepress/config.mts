// CI-trigger: library export pushed successfully
import { defineConfig, type HeadConfig } from 'vitepress'
import { fileURLToPath } from 'node:url'
import { dirname, resolve } from 'node:path'
import { existsSync, readFileSync } from 'node:fs'
import { execFileSync } from 'node:child_process'

const __dirname = dirname(fileURLToPath(import.meta.url))
const localPath = resolve(__dirname, '../../../../vue-toastification/src')
const ciPath = resolve(__dirname, '../../../vue-toastification-library/src')
const librarySrc = existsSync(localPath) ? localPath : ciPath
const srcDir = resolve(__dirname, '..')


const siteOrigin = 'https://erag.in'
const siteBase = '/vue-toastification'
const siteUrl = `${siteOrigin}${siteBase}`
const siteName = 'Vue Toastification'
const packageName = '@erag/vue-toastification'
const codeRepository = 'https://github.com/eramitgupta/vue-toastification'
const socialImage = 'https://erag.in/og-image-erag.png'
const markdownSourceBase = 'https://raw.githubusercontent.com/eramitgupta/erag/main/vue-toastification/docs'

const softwareId = `${siteUrl}/#software`
const sourceCodeId = `${siteUrl}/#source-code`

/** The `version` of a package.json on disk, or null when the file is missing or unreadable. */
const readPackageVersion = (packageJsonPath: string): string | null => {
  try {
    const version = JSON.parse(readFileSync(packageJsonPath, 'utf8')).version
    return typeof version === 'string' && version ? version : null
  } catch {
    return null
  }
}

/** Read from the library checkout the docs build against (local sibling repo or the CI clone). */
const softwareVersion = readPackageVersion(resolve(librarySrc, '../package.json'))

const author = {
  '@type': 'Person',
  '@id': 'https://erag.in/#person',
  name: 'Er Amit Gupta',
  url: 'https://erag.in/about.html',
  sameAs: ['https://github.com/eramitgupta', 'https://www.linkedin.com/in/eramitgupta/', 'https://www.npmjs.com/~eramitgupta'],
}

const publisher = {
  '@type': 'Organization',
  '@id': 'https://erag.in/#organization',
  name: 'ERAG',
  url: 'https://erag.in/',
  logo: { '@type': 'ImageObject', url: 'https://erag.in/erag-logo-512.png', width: 512, height: 512 },
  sameAs: ['https://github.com/the-erag', 'https://www.linkedin.com/company/the-erag', 'https://x.com/the_erag', 'https://www.instagram.com/the.erag', 'https://packagist.org/packages/erag/'],
}

const canonicalUrl = (page: string): string => {
  const path = page
    .replace(/(^|\/)index\.md$/, '$1')
    .replace(/\.md$/, '.html')

  if (!path || path === '/') {
    return `${siteUrl}/`
  }
  return `${siteUrl}/${path.replace(/^\//, '')}`
}

const firstCommitDates = new Map<string, string | null>()

/** The date a docs page was first committed (ISO 8601), cached per file; null when git cannot tell. */
const firstCommitDate = (relativePath: string): string | null => {
  if (!firstCommitDates.has(relativePath)) {
    let date: string | null = null
    try {
      const output = execFileSync('git', ['log', '--diff-filter=A', '--follow', '--format=%cI', '--', relativePath], {
        cwd: srcDir,
        encoding: 'utf8',
        stdio: ['ignore', 'pipe', 'ignore'],
      })
      date = output.trim().split('\n').filter(Boolean).pop() ?? null
    } catch {
      date = null
    }
    firstCommitDates.set(relativePath, date)
  }
  return firstCommitDates.get(relativePath) ?? null
}

/** The frontmatter `date` when set, otherwise the page's first git commit date. */
const publishedDate = (frontmatterDate: unknown, relativePath: string): string | null => {
  if (frontmatterDate instanceof Date && !Number.isNaN(frontmatterDate.getTime())) {
    return frontmatterDate.toISOString()
  }
  if (typeof frontmatterDate === 'string' && frontmatterDate.trim()) {
    return frontmatterDate.trim()
  }
  return firstCommitDate(relativePath)
}

/** The Markdown source file behind a sitemap URL (e.g. `playground.html` -> `playground.md`). */
const sourceFileFromUrl = (url: string): string => {
  const path = url.replace(/^\/+/, '')
  if (!path || path.endsWith('/')) {
    return `${path}index.md`
  }
  return path.replace(/\.html$/, '.md')
}

/** Whether a page's frontmatter sets a robots directive containing noindex. */
const isNoindexPage = (relativePath: string): boolean => {
  const file = resolve(srcDir, relativePath)
  if (!existsSync(file)) {
    return false
  }
  const frontmatter = readFileSync(file, 'utf8').match(/^---\r?\n([\s\S]*?)\r?\n---/)?.[1] ?? ''
  return /^robots:.*noindex/im.test(frontmatter)
    || /name:\s*['"]?robots['"]?\s*\r?\n\s*content:\s*[^\n]*noindex/i.test(frontmatter)
}

const searchConsoleVerification = 'OZHlBl5qnZRHEArDBmPQeDqrhUr0K32DjQDZ8YxrtuM'

export default defineConfig({
  base: `${siteBase}/`,
  lang: 'en-US',
  title: 'Vue Toastification',
  titleTemplate: ':title | Vue Toastification',
  description:
    'Lightweight, high-performance toast notifications and promise-based confirmation modals for Vue 3 with smooth Apple-style animations and Composition API support.',
  cleanUrls: false,
  lastUpdated: true,
  sitemap: {
    hostname: siteOrigin,
    transformItems: (items) => items
      .filter((item) => !isNoindexPage(sourceFileFromUrl(item.url)))
      .map((item) => ({
        ...item,
        url: `${siteBase}/${item.url}`.replace(/\/+/g, '/'),
      })),
  },
  head: [
    ['link', { rel: 'icon', href: 'https://avatars.githubusercontent.com/u/72160684?v=4&size=64' }],
    ['meta', { name: 'theme-color', content: '#2980b9' }],
    ['meta', { name: 'author', content: 'Er Amit Gupta' }],
    ['meta', { name: 'robots', content: 'index, follow, max-image-preview:large, max-snippet:-1, max-video-preview:-1' }],
    ['meta', { name: 'googlebot', content: 'index, follow, max-image-preview:large, max-snippet:-1, max-video-preview:-1' }],
    ['meta', { name: 'bingbot', content: 'index, follow, max-image-preview:large, max-snippet:-1, max-video-preview:-1' }],
    ['meta', { property: 'og:locale', content: 'en_US' }],
    ['meta', { property: 'og:site_name', content: 'Vue Toastification — ERAG' }],
    ['meta', { property: 'og:image', content: socialImage }],
    ['meta', { property: 'og:image:width', content: '1200' }],
    ['meta', { property: 'og:image:height', content: '630' }],
    ['meta', { property: 'og:image:alt', content: 'Vue Toastification documentation' }],
    ['meta', { name: 'twitter:card', content: 'summary_large_image' }],
    ['meta', { name: 'twitter:creator', content: '@_eramitgupta' }],
    ['meta', { name: 'twitter:image', content: socialImage }],
    ['meta', { name: 'twitter:image:alt', content: 'Vue Toastification documentation' }],
    ['meta', { name: 'google-site-verification', content: searchConsoleVerification }],
  ],
  transformHead({ page, pageData, description, title }) {
    const url = canonicalUrl(page)
    const pageTitle = pageData.title || title || 'Vue Toastification'
    const isHomePage = page === 'index.md'
    const isNotFoundPage = page === '404.md'
    const modified = pageData.lastUpdated ? new Date(pageData.lastUpdated).toISOString() : null

    const head: HeadConfig[] = [
      ['link', { rel: 'canonical', href: url }],
      ['meta', { property: 'og:type', content: isHomePage ? 'website' : 'article' }],
      ['meta', { property: 'og:title', content: pageTitle }],
      ['meta', { property: 'og:description', content: description }],
      ['meta', { property: 'og:url', content: url }],
      ['meta', { name: 'twitter:title', content: pageTitle }],
      ['meta', { name: 'twitter:description', content: description }],
    ]

    if (isNotFoundPage) {
      return head
    }

    head.push(['link', { rel: 'alternate', type: 'text/markdown', href: `${markdownSourceBase}/${pageData.relativePath}` }])

    let graph: Record<string, unknown>[]

    if (isHomePage) {
      const webPageId = `${url}#webpage`
      graph = [
        {
          '@type': 'WebPage',
          '@id': webPageId,
          url,
          name: pageTitle,
          description,
          inLanguage: 'en-US',
          isPartOf: { '@id': 'https://erag.in/#website' },
          mainEntity: { '@id': softwareId },
          author,
          publisher,
          ...(modified ? { dateModified: modified } : {}),
        },
        {
          '@type': 'SoftwareApplication',
          '@id': softwareId,
          name: siteName,
          alternateName: packageName,
          description,
          url,
          image: socialImage,
          applicationCategory: 'DeveloperApplication',
          operatingSystem: 'Any',
          offers: { '@type': 'Offer', price: '0', priceCurrency: 'USD' },
          downloadUrl: 'https://www.npmjs.com/package/@erag/vue-toastification',
          ...(softwareVersion ? { softwareVersion } : {}),
          license: 'https://opensource.org/licenses/MIT',
          mainEntityOfPage: { '@id': webPageId },
          author,
          publisher,
        },
        {
          '@type': 'SoftwareSourceCode',
          '@id': sourceCodeId,
          name: packageName,
          description,
          codeRepository,
          programmingLanguage: 'TypeScript',
          license: 'https://opensource.org/licenses/MIT',
          targetProduct: { '@id': softwareId },
          author,
          publisher,
        },
      ]
    } else {
      const published = publishedDate(pageData.frontmatter.date, pageData.relativePath)
      const crumbs = [
        { name: 'Home', item: `${siteOrigin}/` },
        { name: siteName, item: `${siteUrl}/` },
        { name: pageTitle, item: url },
      ]
      graph = [
        {
          '@type': 'TechArticle',
          '@id': `${url}#article`,
          headline: pageTitle,
          description,
          url,
          image: socialImage,
          inLanguage: 'en-US',
          mainEntityOfPage: { '@type': 'WebPage', '@id': url },
          isPartOf: { '@type': 'WebSite', name: 'Vue Toastification documentation', url: `${siteUrl}/` },
          about: { '@id': softwareId },
          author,
          publisher,
          ...(published ? { datePublished: published } : {}),
          ...(modified ? { dateModified: modified } : {}),
        },
        {
          '@type': 'BreadcrumbList',
          '@id': `${url}#breadcrumb`,
          itemListElement: crumbs.map((crumb, index) => ({ '@type': 'ListItem', position: index + 1, ...crumb })),
        },
      ]
    }

    head.push(['script', { type: 'application/ld+json' }, JSON.stringify({ '@context': 'https://schema.org', '@graph': graph })])

    return head
  },
  themeConfig: {
    logoLink: `${siteBase}/`,
    nav: [
      { text: 'Guide', link: '/' },
      { text: 'Playground', link: '/playground.html' },
    ],
    sidebar: [
      {
        text: 'Getting Started',
        items: [
          { text: 'Overview', link: '/' },
          { text: 'Installation', link: '/installation.html' },
          { text: 'Features', link: '/features.html' },
          { text: 'Setup', link: '/setup.html' },
          { text: 'Playground', link: '/playground.html' },
        ],
      },
      {
        text: 'Usage',
        items: [
          { text: 'Toast Usage', link: '/toast-usage.html' },
          { text: 'Modal Usage', link: '/modal-usage.html' },
          { text: 'Styling', link: '/styling.html' },
          { text: 'API Reference', link: '/api.html' },
        ],
      },
    ],
    search: { provider: 'local' },
    outline: { level: [2, 3], label: 'On this page' },
    docFooter: { prev: 'Previous', next: 'Next' },
    footer: { message: 'MIT License © <a href="https://github.com/eramitgupta">eramitgupta</a>' },
    socialLinks: [
      { icon: 'github', link: 'https://github.com/eramitgupta/vue-toastification' },
    ],
  },
  vite: {
    resolve: {
      alias: {
        '@erag/vue-toastification': librarySrc
      },
      dedupe: ['vue']
    }
  }
})
