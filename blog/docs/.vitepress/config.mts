import { execFileSync } from 'node:child_process'
import { readFileSync } from 'node:fs'
import { writeFile } from 'node:fs/promises'
import { dirname, join, resolve } from 'node:path'
import { fileURLToPath } from 'node:url'
import { createContentLoader, defineConfig } from 'vitepress'
import { packages } from './theme/packages'
import { faqAnswerText, type FaqItem } from './theme/faq'

const siteOrigin = 'https://erag.in'
const siteBase = '/blog'
const siteUrl = `${siteOrigin}${siteBase}`
const socialImage = `${siteOrigin}/og-image-erag.png`
const docsDir = resolve(dirname(fileURLToPath(import.meta.url)), '..')
const rawMarkdownBase = 'https://raw.githubusercontent.com/eramitgupta/erag/main/blog/docs/'
const authorName = 'Er Amit Gupta'
const author = {
  '@type': 'Person',
  '@id': `${siteOrigin}/#person`,
  name: authorName,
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
const searchConsoleVerification = 'OZHlBl5qnZRHEArDBmPQeDqrhUr0K32DjQDZ8YxrtuM'

const escapeXml = (value: string): string => value
  .replaceAll('&', '&amp;')
  .replaceAll('<', '&lt;')
  .replaceAll('>', '&gt;')
  .replaceAll('"', '&quot;')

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

/** The date a post's source file was first committed, or null when git can't tell. */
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

export default defineConfig({
  base: `${siteBase}/`,
  title: 'ERAG Blog',
  titleTemplate: ':title | ERAG Blog',
  description:
    'Practical guides for Laravel, Inertia.js, Vue and React developers: validation, forms, notifications, PWAs, rich text editors and more.',
  appearance: 'dark',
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
    ['meta', { name: 'theme-color', content: '#7c5cff' }],
    ['meta', { name: 'author', content: authorName }],
    ['meta', { name: 'robots', content: 'index, follow, max-image-preview:large, max-snippet:-1, max-video-preview:-1' }],
    ['meta', { property: 'og:locale', content: 'en_US' }],
    ['meta', { property: 'og:site_name', content: 'ERAG Blog' }],
    ['meta', { name: 'twitter:card', content: 'summary_large_image' }],
    ['meta', { name: 'twitter:creator', content: '@_eramitgupta' }],
    ['meta', { name: 'google-site-verification', content: searchConsoleVerification }],
    ['link', { rel: 'icon', href: 'https://avatars.githubusercontent.com/u/72160684?v=4&size=64' }],
    ['link', { rel: 'alternate', type: 'application/rss+xml', title: 'ERAG Blog', href: `${siteUrl}/feed.xml` }],
  ],
  markdown: {
    config(md) {
      const renderLinkOpen = md.renderer.rules.link_open
        ?? ((tokens, index, options, env, self) => self.renderToken(tokens, index, options))

      // Links to the erag.in docs are internal to the site, so they open in the same tab.
      md.renderer.rules.link_open = (tokens, index, options, env, self) => {
        const html = renderLinkOpen(tokens, index, options, env, self)
        const href = tokens[index].attrGet('href') ?? ''

        return href.startsWith(`${siteOrigin}/`)
          ? html.replace(/\s(target|rel)="[^"]*"/g, '')
          : html
      }

      const renderCodeInline = md.renderer.rules.code_inline
        ?? ((tokens, index, options, env, self) => self.renderToken(tokens, index, options))

      // Inline code is shown as written: `{{ pwa_scripts() }}` must not be read as a Vue expression.
      md.renderer.rules.code_inline = (tokens, index, options, env, self) => {
        tokens[index].attrSet('v-pre', '')

        return renderCodeInline(tokens, index, options, env, self)
      }

      const renderFence = md.renderer.rules.fence
        ?? ((tokens, index, options, env, self) => self.renderToken(tokens, index, options))

      // A code block whose info names a file, such as ```rust [src/app.rs], gets a panel header
      // with that path. Code groups keep their own tabs.
      md.renderer.rules.fence = (tokens, index, options, env, self) => {
        // Read the path first: VitePress strips it from the info while rendering.
        const path = tokens[index].info.match(/\[([^\]]+)\]/)?.[1]?.trim()
        const html = renderFence(tokens, index, options, env, self)
        let depth = 0
        for (let previous = index - 1; previous >= 0; previous--) {
          if (tokens[previous].type === 'container_code-group_close') depth--
          if (tokens[previous].type === 'container_code-group_open') depth++
        }

        if (!path || depth > 0) {
          return html
        }

        return `<div class="code-panel"><div class="code-panel-head"><span class="code-panel-dots" aria-hidden="true"><i></i><i></i><i></i></span><span class="code-panel-path">${md.utils.escapeHtml(path)}</span></div>${html}</div>`
      }

      const renderImage = md.renderer.rules.image
        ?? ((tokens, index, options, env, self) => self.renderToken(tokens, index, options))

      // The first /images/ picture in a post is its 1200x630 hero, usually the LCP element:
      // reserve its space and fetch it first.
      md.renderer.rules.image = (tokens, index, options, env, self) => {
        const token = tokens[index]

        if (!env.heroImageRendered && (token.attrGet('src') ?? '').startsWith('/images/')) {
          env.heroImageRendered = true
          token.attrSet('width', '1200')
          token.attrSet('height', '630')
          token.attrSet('fetchpriority', 'high')
        }

        return renderImage(tokens, index, options, env, self)
      }
    },
  },
  async buildEnd({ outDir }) {
    const posts = (await createContentLoader('*.md').load())
      .filter(({ url }) => url !== '/' && url !== '/index.html')
      .sort((first, second) => new Date(second.frontmatter.date).getTime() - new Date(first.frontmatter.date).getTime())

    const items = posts.map(({ url, frontmatter }) => {
      const link = `${siteUrl}${url}`

      return [
        '    <item>',
        `      <title>${escapeXml(frontmatter.headline ?? frontmatter.title)}</title>`,
        `      <link>${link}</link>`,
        `      <guid isPermaLink="true">${link}</guid>`,
        `      <description>${escapeXml(frontmatter.description)}</description>`,
        `      <pubDate>${new Date(frontmatter.date).toUTCString()}</pubDate>`,
        `      <dc:creator>${authorName}</dc:creator>`,
        '    </item>',
      ].join('\n')
    })

    const feed = [
      '<?xml version="1.0" encoding="UTF-8"?>',
      '<rss version="2.0" xmlns:dc="http://purl.org/dc/elements/1.1/">',
      '  <channel>',
      '    <title>ERAG Blog</title>',
      `    <link>${siteUrl}/</link>`,
      '    <description>Practical guides for Laravel, Inertia.js, Vue and React developers.</description>',
      '    <language>en-us</language>',
      ...items,
      '  </channel>',
      '</rss>',
      '',
    ].join('\n')

    await writeFile(join(outDir, 'feed.xml'), feed)
  },
  transformPageData(pageData) {
    if (pageData.relativePath !== 'index.md' && !pageData.frontmatter.layout) {
      pageData.frontmatter.aside ??= true
      pageData.frontmatter.sidebar = false
      pageData.frontmatter.prev = false
      pageData.frontmatter.next = false
      pageData.frontmatter.editLink = false
    }
  },
  transformHead({ page, pageData, title, description }) {
    const url = canonicalUrl(page)
    const isIndex = page === 'index.md'
    const isNotFound = page === '404.md'
    const frontmatter = pageData.frontmatter
    const headline = frontmatter.headline || pageData.title || title
    const image = typeof frontmatter.image === 'string' && frontmatter.image.startsWith('/')
      ? `${siteUrl}${frontmatter.image}`
      : socialImage
    const published = frontmatter.date
      ? new Date(frontmatter.date).toISOString()
      : isIndex || isNotFound ? null : firstCommitDate(page)
    const modified = pageData.lastUpdated ? new Date(pageData.lastUpdated).toISOString() : published

    const graph: Record<string, unknown>[] = isIndex
      ? [{
        '@type': 'Blog',
        '@id': `${url}#blog`,
        name: 'ERAG Blog',
        description,
        url,
        inLanguage: 'en-US',
        isPartOf: { '@id': `${siteOrigin}/#website` },
        author,
        publisher,
      }]
      : [
        {
          '@type': frontmatter.schemaType === 'TechArticle' ? 'TechArticle' : 'BlogPosting',
          '@id': `${url}#article`,
          headline,
          description,
          url,
          image,
          inLanguage: 'en-US',
          mainEntityOfPage: { '@type': 'WebPage', '@id': url },
          isPartOf: { '@id': `${siteUrl}/#blog` },
          author,
          publisher,
          ...(published ? { datePublished: published } : {}),
          ...(modified ? { dateModified: modified } : {}),
          ...(Array.isArray(frontmatter.tags) ? { keywords: frontmatter.tags.join(', ') } : {}),
          ...(typeof frontmatter.dependencies === 'string' ? { dependencies: frontmatter.dependencies } : {}),
          ...(frontmatter.package && packages[frontmatter.package]
            ? {
              about: {
                '@type': 'SoftwareSourceCode',
                name: packages[frontmatter.package].name,
                url: packages[frontmatter.package].docs,
                codeRepository: packages[frontmatter.package].repo,
                ...(packages[frontmatter.package].stack === 'Rust' ? { programmingLanguage: 'Rust' } : {}),
              },
            }
            : {}),
        },
        {
          '@type': 'BreadcrumbList',
          itemListElement: [
            { name: 'ERAG', item: `${siteOrigin}/` },
            { name: 'Blog', item: `${siteUrl}/` },
            { name: headline, item: url },
          ].map((crumb, index) => ({ '@type': 'ListItem', position: index + 1, ...crumb })),
        },
        ...(Array.isArray(frontmatter.faq) && frontmatter.faq.length
          ? [{
            '@type': 'FAQPage',
            '@id': `${url}#faq`,
            mainEntity: (frontmatter.faq as FaqItem[]).map((item) => ({
              '@type': 'Question',
              name: item.q,
              acceptedAnswer: { '@type': 'Answer', text: faqAnswerText(item.a) },
            })),
          }]
          : []),
      ]

    return [
      ['link', { rel: 'canonical', href: url }],
      ['meta', { property: 'og:type', content: isIndex ? 'website' : 'article' }],
      ['meta', { property: 'og:title', content: headline }],
      ['meta', { property: 'og:description', content: description }],
      ['meta', { property: 'og:url', content: url }],
      ['meta', { property: 'og:image', content: image }],
      ['meta', { property: 'og:image:width', content: '1200' }],
      ['meta', { property: 'og:image:height', content: '630' }],
      ['meta', { name: 'twitter:image', content: image }],
      ...(typeof frontmatter.imageAlt === 'string'
        ? [
          ['meta', { property: 'og:image:alt', content: frontmatter.imageAlt }],
          ['meta', { name: 'twitter:image:alt', content: frontmatter.imageAlt }],
        ]
        : []),
      ['meta', { name: 'twitter:title', content: headline }],
      ['meta', { name: 'twitter:description', content: description }],
      ...(isNotFound
        ? []
        : [['link', { rel: 'alternate', type: 'text/markdown', href: `${rawMarkdownBase}${pageData.relativePath}` }]]),
      ...(isIndex ? [] : [['meta', { property: 'article:author', content: authorName }]]),
      ...(!isIndex && published ? [['meta', { property: 'article:published_time', content: published }]] : []),
      ...(!isIndex && modified ? [['meta', { property: 'article:modified_time', content: modified }]] : []),
      ...(isNotFound
        ? []
        : [['script', { type: 'application/ld+json' }, JSON.stringify({ '@context': 'https://schema.org', '@graph': graph })]]),
    ]
  },
  themeConfig: {
    siteTitle: 'ERAG Blog',
    logoLink: `${siteBase}/`,
    nav: [
      { text: 'All posts', link: '/' },
      {
        text: 'Packages',
        items: Object.values(packages).map((item) => ({ text: item.name, link: item.docs, target: '_self' })),
      },
      { text: 'erag.in', link: 'https://erag.in/', target: '_self' },
      { text: 'SaaS Laravel', link: 'https://saas-laravel.com/' },
    ],
    sidebar: false,
    search: {
      provider: 'local',
    },
    outline: {
      level: [2, 3],
      label: 'On this page',
    },
    socialLinks: [
      { icon: 'github', link: 'https://github.com/eramitgupta' },
      { icon: 'linkedin', link: 'https://www.linkedin.com/in/eramitgupta/' },
    ],
    footer: {
      message: 'Code samples: MIT License © <a href="https://github.com/eramitgupta">eramitgupta</a>',
      copyright: 'ERAG — Engineer • Research • Advance • Grow',
    },
  },
})
