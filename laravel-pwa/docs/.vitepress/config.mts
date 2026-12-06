import { execFileSync } from 'node:child_process'
import { existsSync, readFileSync } from 'node:fs'
import { dirname, resolve } from 'node:path'
import { fileURLToPath } from 'node:url'
import { defineConfig, type HeadConfig } from 'vitepress'
import { codeThemes, panelLines } from './code-panels'

const __dirname = dirname(fileURLToPath(import.meta.url))
const srcDir = resolve(__dirname, '..')

const siteOrigin = 'https://erag.in'
const siteBase = '/laravel-pwa'
const siteUrl = `${siteOrigin}${siteBase}`
const siteName = 'Laravel PWA'
const packageName = 'erag/laravel-pwa'
const codeRepository = 'https://github.com/eramitgupta/laravel-pwa'
const socialImage = 'https://erag.in/og-image-erag.png'
const markdownSourceBase = 'https://raw.githubusercontent.com/eramitgupta/erag/main/laravel-pwa/docs'

const softwareId = `${siteUrl}/#software`
const sourceCodeId = `${siteUrl}/#source-code`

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

const searchConsoleVerification = 'OZHlBl5qnZRHEArDBmPQeDqrhUr0K32DjQDZ8YxrtuM'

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

/** The Markdown source file behind a sitemap URL (e.g. `install.html` -> `install.md`). */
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

export default defineConfig({
  base: `${siteBase}/`,
  lang: 'en-US',
  title: 'Laravel PWA',
  titleTemplate: ':title | Laravel PWA',
  description:
    'Transform your Laravel application into an installable Progressive Web App with auto-generated manifests, service workers, install prompts, and offline cache.',
  cleanUrls: false,
  lastUpdated: true,
  markdown: {
    theme: codeThemes,
    codeTransformers: [panelLines],
  },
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
    ['meta', { name: 'theme-color', content: '#14120f' }],
    ['link', { rel: 'preconnect', href: 'https://fonts.googleapis.com' }],
    ['link', { rel: 'preconnect', href: 'https://fonts.gstatic.com', crossorigin: '' }],
    ['link', { rel: 'stylesheet', href: 'https://fonts.googleapis.com/css2?family=JetBrains+Mono:wght@400;500&display=swap' }],
    ['meta', { name: 'author', content: 'Er Amit Gupta' }],
    ['meta', { name: 'robots', content: 'index, follow, max-image-preview:large, max-snippet:-1, max-video-preview:-1' }],
    ['meta', { name: 'googlebot', content: 'index, follow, max-image-preview:large, max-snippet:-1, max-video-preview:-1' }],
    ['meta', { name: 'bingbot', content: 'index, follow, max-image-preview:large, max-snippet:-1, max-video-preview:-1' }],
    ['meta', { property: 'og:site_name', content: 'Laravel PWA — ERAG' }],
    ['meta', { property: 'og:image', content: socialImage }],
    ['meta', { property: 'og:image:width', content: '1200' }],
    ['meta', { property: 'og:image:height', content: '630' }],
    ['meta', { property: 'og:image:alt', content: 'Laravel PWA documentation' }],
    ['meta', { property: 'og:locale', content: 'en_US' }],
    ['meta', { name: 'twitter:card', content: 'summary_large_image' }],
    ['meta', { name: 'twitter:creator', content: '@_eramitgupta' }],
    ['meta', { name: 'twitter:image', content: socialImage }],
    ['meta', { name: 'twitter:image:alt', content: 'Laravel PWA documentation' }],
    ['meta', { name: 'google-site-verification', content: searchConsoleVerification }],
  ],
  transformHead({ page, pageData, description, title }) {
    const url = canonicalUrl(page)
    const pageTitle = pageData.title || title || 'Laravel PWA'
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
          operatingSystem: 'All',
          offers: { '@type': 'Offer', price: '0', priceCurrency: 'USD' },
          downloadUrl: 'https://packagist.org/packages/erag/laravel-pwa',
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
          programmingLanguage: 'PHP',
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
          isPartOf: { '@type': 'WebSite', name: 'Laravel PWA documentation', url: `${siteUrl}/` },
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
    logo: { light: '/logo-light.svg', dark: '/logo-dark.svg', alt: '' },
    siteTitle: 'Laravel PWA <span class="rd-title-tag">for PHP</span>',
    logoLink: `${siteBase}/`,
    nav: [
      { text: 'Get started', link: '/introduction.html' },
      { text: 'Packagist', link: `https://packagist.org/packages/${packageName}` },
      {
        text: 'Support the Project',
        link: codeRepository,
        noIcon: true,
      },
    ],
    sidebar: [
      {
        text: 'Docs',
        items: [
          { text: 'Overview', link: '/' },
          { text: 'Introduction', link: '/introduction.html' },
          { text: 'Installation', link: '/installation.html' },
          { text: 'Configuration', link: '/configuration.html' },
        ],
      },
      {
        text: 'Usage',
        items: [
          { text: 'Blade Directives', link: '/directives.html' },
          { text: 'Install and Offline Prompts', link: '/install-prompt.html' },
          { text: 'PWA Facade API', link: '/facade.html' },
          { text: 'Dynamic Logo Upload', link: '/logo-upload.html' },
          { text: 'Framework Integrations', link: '/frameworks.html' },
        ],
      },
      {
        text: 'Maintainers',
        items: [
          { text: 'Contributing', link: '/contributing.html' },
        ],
      },
    ],
    search: { provider: 'local' },
    outline: { level: [2, 3], label: 'On this page' },
    docFooter: { prev: 'Previous', next: 'Next' },
  },
})
