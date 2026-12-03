import { execFileSync } from 'node:child_process'
import { readFileSync } from 'node:fs'
import { dirname, join, resolve } from 'node:path'
import { fileURLToPath } from 'node:url'
import { defineConfig } from 'vitepress'
import { codeThemes, fileTitles, inlineCodeAsWritten, panelLines } from './code-panels'

const siteOrigin = 'https://erag.in'
const siteBase = '/laravel-rust-pwa'
const siteUrl = `${siteOrigin}${siteBase}`
const siteFolder = 'laravel-rust-pwa'
const siteName = 'Laravel PWA for Rust'
const repository = 'https://github.com/eramitgupta/laravel-rust-pwa'
const crateName = 'laravel-rust-pwa'
const cratesIo = `https://crates.io/crates/${crateName}`
const socialImage = `${siteOrigin}/og-image-erag.png`
const docsDir = resolve(dirname(fileURLToPath(import.meta.url)), '..')
const rawMarkdownBase = `https://raw.githubusercontent.com/eramitgupta/erag/main/${siteFolder}/docs/`
const websiteId = `${siteOrigin}/#website`
const softwareId = `${siteUrl}/#software`
const sourceCodeId = `${siteUrl}/#source-code`

const author = {
  '@type': 'Person',
  '@id': `${siteOrigin}/#person`,
  name: 'Er Amit Gupta',
  url: `${siteOrigin}/about.html`,
  sameAs: ['https://github.com/eramitgupta', 'https://www.linkedin.com/in/eramitgupta/', 'https://www.npmjs.com/~eramitgupta'],
}

const publisher = {
  '@type': 'Organization',
  '@id': `${siteOrigin}/#organization`,
  name: 'ERAG',
  url: `${siteOrigin}/`,
  logo: { '@type': 'ImageObject', url: `${siteOrigin}/erag-logo-512.png`, width: 512, height: 512 },
  sameAs: [
    'https://github.com/the-erag',
    'https://www.linkedin.com/company/the-erag',
    'https://x.com/the_erag',
    'https://www.instagram.com/the.erag',
  ],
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

/** The date a page's source file was first committed, or null when git can't tell. */
const firstCommitDate = (relativePath: string): string | null => {
  if (!firstCommitDates.has(relativePath)) {
    let date: string | null = null
    try {
      const output = execFileSync('git', ['log', '--diff-filter=A', '--follow', '--format=%cI', '--', relativePath], {
        cwd: docsDir,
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

/** Whether a sitemap URL's source page sets robots to noindex in its frontmatter. */
const isNoindexPage = (url: string): boolean => {
  const page = url.replace(/^\//, '').replace(/(^|\/)$/, '$1index.html').replace(/\.html$/, '.md')
  try {
    const frontmatter = readFileSync(join(docsDir, page), 'utf8').match(/^---\r?\n([\s\S]*?)\r?\n---/)?.[1] ?? ''
    return /name:\s*['"]?robots['"]?\s*\n\s*content:\s*['"]?[^\n]*noindex/i.test(frontmatter)
      || /^robots:\s*['"]?[^\n]*noindex/im.test(frontmatter)
  } catch {
    return false
  }
}

const searchConsoleVerification = 'OZHlBl5qnZRHEArDBmPQeDqrhUr0K32DjQDZ8YxrtuM'

export default defineConfig({
  base: `${siteBase}/`,
  title: siteName,
  titleTemplate: `:title | ${siteName}`,
  description:
    'Make your Laravel for Rust application an installable Progressive Web App: a web app manifest, a service worker, an offline page and an install button.',
  cleanUrls: false,
  lastUpdated: true,
  markdown: {
    theme: codeThemes,
    codeTransformers: [panelLines],
    config: (md) => {
      md.use(fileTitles)
      md.use(inlineCodeAsWritten)
    },
  },
  sitemap: {
    hostname: siteOrigin,
    transformItems: (items) => items
      .filter((item) => !isNoindexPage(item.url))
      .map((item) => ({
        ...item,
        url: `${siteBase}/${item.url}`.replace(/\/+/g, '/'),
      })),
  },
  head: [
    ['meta', { name: 'theme-color', content: '#14120f' }],
    ['link', { rel: 'preconnect', href: 'https://fonts.googleapis.com' }],
    ['link', { rel: 'preconnect', href: 'https://fonts.gstatic.com', crossorigin: '' }],
    ['link', { rel: 'stylesheet', href: 'https://fonts.googleapis.com/css2?family=JetBrains+Mono:wght@400;500&display=swap' }],
    ['meta', { name: 'author', content: 'Er Amit Gupta' }],
    ['meta', { name: 'robots', content: 'index, follow, max-image-preview:large, max-snippet:-1, max-video-preview:-1' }],
    ['meta', { name: 'googlebot', content: 'index, follow, max-image-preview:large, max-snippet:-1, max-video-preview:-1' }],
    ['meta', { name: 'bingbot', content: 'index, follow, max-image-preview:large, max-snippet:-1, max-video-preview:-1' }],
    ['meta', { property: 'og:locale', content: 'en_US' }],
    ['meta', { property: 'og:site_name', content: `${siteName} — ERAG` }],
    ['meta', { property: 'og:image', content: socialImage }],
    ['meta', { property: 'og:image:type', content: 'image/png' }],
    ['meta', { property: 'og:image:width', content: '1200' }],
    ['meta', { property: 'og:image:height', content: '630' }],
    ['meta', { name: 'twitter:card', content: 'summary_large_image' }],
    ['meta', { name: 'twitter:creator', content: '@_eramitgupta' }],
    ['meta', { name: 'twitter:image', content: socialImage }],
    [
      'link',
      {
        rel: 'icon',
        href: 'https://avatars.githubusercontent.com/u/72160684?v=4&size=64'
      }
    ]
  ].concat(searchConsoleVerification ? [
    ['meta', { name: 'google-site-verification', content: searchConsoleVerification }]
  ] : []),
  transformHead({ page, pageData, title, description, head }) {
    const url = canonicalUrl(page)
    const isHomePage = page === 'index.md'
    const isNotFound = page === '404.md'
    const articleTitle = pageData.title || title
    const hasCanonical = (head || []).some(
      (entry: any) => entry[0] === 'link' && entry[1]?.rel === 'canonical'
    )
    const published = pageData.frontmatter.date
      ? new Date(pageData.frontmatter.date).toISOString()
      : firstCommitDate(page)
    const modified = pageData.lastUpdated ? new Date(pageData.lastUpdated).toISOString() : null
    const dates = {
      ...(published ? { datePublished: published } : {}),
      ...(modified ? { dateModified: modified } : {}),
    }

    const graph: Record<string, unknown>[] = isHomePage
      ? [
        {
          '@type': 'WebPage',
          '@id': `${url}#webpage`,
          url,
          name: articleTitle,
          description,
          inLanguage: 'en-US',
          isPartOf: { '@id': websiteId },
          primaryImageOfPage: { '@type': 'ImageObject', url: socialImage, width: 1200, height: 630 },
          mainEntity: { '@id': softwareId },
          author,
          publisher,
          ...dates,
        },
        {
          '@type': 'SoftwareApplication',
          '@id': softwareId,
          name: siteName,
          description,
          url,
          image: socialImage,
          applicationCategory: 'DeveloperApplication',
          operatingSystem: 'Any',
          license: 'https://opensource.org/licenses/MIT',
          downloadUrl: cratesIo,
          offers: { '@type': 'Offer', price: '0', priceCurrency: 'USD' },
          author,
          publisher,
        },
        {
          '@type': 'SoftwareSourceCode',
          '@id': sourceCodeId,
          name: crateName,
          description,
          url: repository,
          codeRepository: repository,
          programmingLanguage: 'Rust',
          runtimePlatform: 'Laravel for Rust',
          license: 'https://opensource.org/licenses/MIT',
          targetProduct: { '@id': softwareId },
          author,
          publisher,
        },
      ]
      : [
        {
          '@type': 'TechArticle',
          headline: articleTitle,
          description,
          url,
          image: socialImage,
          inLanguage: 'en-US',
          mainEntityOfPage: { '@type': 'WebPage', '@id': url },
          isPartOf: { '@id': websiteId },
          about: { '@id': softwareId },
          author,
          publisher,
          ...dates,
        },
        {
          '@type': 'BreadcrumbList',
          itemListElement: [
            { name: 'erag.in', item: `${siteOrigin}/` },
            { name: siteName, item: `${siteUrl}/` },
            { name: articleTitle, item: url },
          ].map((crumb, index) => ({ '@type': 'ListItem', position: index + 1, ...crumb })),
        },
      ]

    const structuredData = { '@context': 'https://schema.org', '@graph': graph }

    const headElements: any[] = [
      ...(hasCanonical ? [] : [['link', { rel: 'canonical', href: url }]]),
      ['meta', { property: 'og:type', content: isHomePage ? 'website' : 'article' }],
      ['meta', { property: 'og:title', content: articleTitle }],
      ['meta', { property: 'og:description', content: description }],
      ['meta', { property: 'og:url', content: url }],
      ['meta', { name: 'twitter:title', content: articleTitle }],
      ['meta', { name: 'twitter:description', content: description }],
      ...(isNotFound
        ? []
        : [['link', { rel: 'alternate', type: 'text/markdown', href: `${rawMarkdownBase}${pageData.relativePath}` }]]),
      ...(!isHomePage && published ? [['meta', { property: 'article:published_time', content: published }]] : []),
      ...(!isHomePage && modified ? [['meta', { property: 'article:modified_time', content: modified }]] : []),
      ...(isNotFound
        ? []
        : [['script', { type: 'application/ld+json' }, JSON.stringify(structuredData)]]),
    ]

    return headElements
  },
  themeConfig: {
    logo: { light: '/logo-light.svg', dark: '/logo-dark.svg', alt: '' },
    siteTitle: 'Laravel PWA <span class="rd-title-tag">for Rust</span>',
    logoLink: `${siteBase}/`,
    nav: [
      { text: 'Get started', link: '/introduction.html' },
      { text: 'crates.io', link: cratesIo },
      {
        text: 'Support the Project',
        link: repository,
        noIcon: true
      },
    ],
    sidebar: [
      {
        text: 'Docs',
        items: [
          { text: 'Overview', link: '/' },
          { text: 'Introduction', link: '/introduction.html' },
          { text: 'Installation', link: '/installation.html' },
          { text: 'Configuration', link: '/configuration.html' }
        ]
      },
      {
        text: 'Usage',
        items: [
          { text: 'Head tags', link: '/head-tags.html' },
          { text: 'The pwa_scripts() line', link: '/pwa-scripts.html' },
          { text: 'Manifest and icons', link: '/manifest-and-icons.html' },
          { text: 'Service worker and caching', link: '/service-worker.html' },
          { text: 'Offline page', link: '/offline-page.html' },
          { text: 'Install button', link: '/install-button.html' },
          { text: 'Updating the manifest', link: '/updating-the-manifest.html' }
        ]
      },
      {
        text: 'Help',
        items: [
          { text: 'Testing', link: '/testing.html' },
          { text: 'Troubleshooting', link: '/troubleshooting.html' }
        ]
      }
    ],
    search: {
      provider: 'local'
    },
    outline: {
      level: [2, 3],
      label: 'On this page'
    },
    docFooter: {
      prev: 'Previous',
      next: 'Next'
    }
  }
})
