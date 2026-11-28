import { execFileSync } from 'node:child_process'
import { readFileSync } from 'node:fs'
import { dirname, join, resolve } from 'node:path'
import { fileURLToPath } from 'node:url'
import { defineConfig } from 'vitepress'

const siteOrigin = 'https://erag.in'
const siteBase = '/laravel-inertia-toast'
const siteUrl = `${siteOrigin}${siteBase}`
const siteFolder = 'laravel-inertia-toast'
const siteName = 'Laravel Inertia Toast'
const repository = 'https://github.com/eramitgupta/laravel-inertia-toast'
const composerPackage = 'erag/laravel-inertia-toast'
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
    'https://packagist.org/packages/erag/',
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
  lang: 'en-US',
  title: 'Laravel Inertia Toast',
  titleTemplate: ':title | Laravel Inertia Toast',
  description:
    'Toast notifications and confirmation dialog modals for Laravel with Inertia.js (Vue 3 and React). Send flash alerts from controllers with zero boilerplate.',
  cleanUrls: false,
  lastUpdated: true,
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
    [
      'link',
      {
        rel: 'icon',
        href: 'https://avatars.githubusercontent.com/u/72160684?v=4&size=64',
      },
    ],
    ['meta', { name: 'theme-color', content: '#f24e1e' }],
    ['meta', { name: 'author', content: 'Er Amit Gupta' }],
    ['meta', { name: 'robots', content: 'index, follow, max-image-preview:large, max-snippet:-1, max-video-preview:-1' }],
    ['meta', { name: 'googlebot', content: 'index, follow, max-image-preview:large, max-snippet:-1, max-video-preview:-1' }],
    ['meta', { name: 'bingbot', content: 'index, follow, max-image-preview:large, max-snippet:-1, max-video-preview:-1' }],
    ['meta', { property: 'og:locale', content: 'en_US' }],
    ['meta', { property: 'og:site_name', content: 'Laravel Inertia Toast — ERAG' }],
    ['meta', { property: 'og:image', content: socialImage }],
    ['meta', { property: 'og:image:type', content: 'image/png' }],
    ['meta', { property: 'og:image:width', content: '1200' }],
    ['meta', { property: 'og:image:height', content: '630' }],
    ['meta', { property: 'og:image:alt', content: 'Laravel Inertia Toast documentation' }],
    ['meta', { name: 'twitter:card', content: 'summary_large_image' }],
    ['meta', { name: 'twitter:creator', content: '@_eramitgupta' }],
    ['meta', { name: 'twitter:image', content: socialImage }],
    ['meta', { name: 'twitter:image:alt', content: 'Laravel Inertia Toast documentation' }],
  ].concat(searchConsoleVerification ? [
    ['meta', { name: 'google-site-verification', content: searchConsoleVerification }]
  ] : []),
  transformHead({ page, pageData, description, title }) {
    const url = canonicalUrl(page)
    const articleTitle = pageData.title || title || siteName
    const isHomePage = page === 'index.md'
    const isNotFound = page === '404.md'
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
          downloadUrl: `https://packagist.org/packages/${composerPackage}`,
          offers: { '@type': 'Offer', price: '0', priceCurrency: 'USD' },
          author,
          publisher,
        },
        {
          '@type': 'SoftwareSourceCode',
          '@id': sourceCodeId,
          name: composerPackage,
          description,
          url: repository,
          codeRepository: repository,
          programmingLanguage: 'PHP',
          runtimePlatform: 'Laravel',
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

    return [
      ['link', { rel: 'canonical', href: url }],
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
  },
  themeConfig: {
    nav: [
      { text: 'Demo', link: '/demo.html' },
      { text: 'Laravel', link: '/laravel.html' },
      { text: 'Vue', link: '/vue.html' },
      { text: 'React', link: '/react.html' },
    ],
    sidebar: [
      {
        text: 'Getting Started',
        items: [
          { text: 'Overview', link: '/' },
          { text: 'Demo', link: '/demo.html' },
          { text: 'Installation', link: '/installation.html' },
        ],
      },
      {
        text: 'Usage',
        items: [
          { text: 'Laravel Usage', link: '/laravel.html' },
          { text: 'Vue Usage', link: '/vue.html' },
          { text: 'React Usage', link: '/react.html' },
          { text: 'Modal Usage', link: '/modal-usage.html' },
          { text: 'Styling', link: '/styling.html' },
        ],
      },
      {
        text: 'Reference',
        items: [
          { text: 'API Reference', link: '/api-reference.html' },
          { text: 'Contributing', link: '/contributing.html' },
        ],
      },
    ],
    outline: {
      level: [2, 3],
      label: 'On this page',
    },
    search: {
      provider: 'local',
    },
    footer: {
      message: 'MIT License © <a href="https://github.com/eramitgupta">eramitgupta</a>',
    },
    socialLinks: [
      { icon: 'github', link: 'https://github.com/eramitgupta/laravel-inertia-toast' }
    ],
  },
})
