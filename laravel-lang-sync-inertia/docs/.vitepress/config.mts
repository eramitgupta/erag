import { execFileSync } from 'node:child_process';
import { readFileSync } from 'node:fs';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { defineConfig } from 'vitepress';

const siteOrigin = 'https://erag.in';
const siteBase = '/laravel-lang-sync-inertia';
const siteUrl = `${siteOrigin}${siteBase}`;
const siteFolder = 'laravel-lang-sync-inertia';
const siteName = 'Laravel Lang Sync Inertia';
const repository = 'https://github.com/eramitgupta/laravel-lang-sync-inertia';
const composerPackage = 'erag/laravel-lang-sync-inertia';
const socialImage = `${siteOrigin}/og-image-erag.png`;
const docsDir = resolve(dirname(fileURLToPath(import.meta.url)), '..');
const rawMarkdownBase = `https://raw.githubusercontent.com/eramitgupta/erag/main/${siteFolder}/docs/`;
const websiteId = `${siteOrigin}/#website`;
const softwareId = `${siteUrl}/#software`;
const sourceCodeId = `${siteUrl}/#source-code`;

const author = {
    '@type': 'Person',
    '@id': `${siteOrigin}/#person`,
    name: 'Er Amit Gupta',
    url: `${siteOrigin}/about.html`,
    sameAs: [
        'https://github.com/eramitgupta',
        'https://www.linkedin.com/in/eramitgupta/',
        'https://www.npmjs.com/~eramitgupta',
    ],
};

const publisher = {
    '@type': 'Organization',
    '@id': `${siteOrigin}/#organization`,
    name: 'ERAG',
    url: `${siteOrigin}/`,
    logo: {
        '@type': 'ImageObject',
        url: `${siteOrigin}/erag-logo-512.png`,
        width: 512,
        height: 512,
    },
    sameAs: [
        'https://github.com/the-erag',
        'https://www.linkedin.com/company/the-erag',
        'https://x.com/the_erag',
        'https://www.instagram.com/the.erag',
        'https://packagist.org/packages/erag/',
    ],
};

const searchConsoleVerification = 'OZHlBl5qnZRHEArDBmPQeDqrhUr0K32DjQDZ8YxrtuM';

const canonicalUrl = (page: string): string => {
    const path = page
        .replace(/(^|\/)index\.md$/, '$1')
        .replace(/\.md$/, '.html');

    if (!path || path === '/') {
        return `${siteUrl}/`;
    }
    return `${siteUrl}/${path.replace(/^\//, '')}`;
};

const firstCommitDates = new Map<string, string | null>();

/** The date a page's source file was first committed, or null when git can't tell. */
const firstCommitDate = (relativePath: string): string | null => {
    if (!firstCommitDates.has(relativePath)) {
        let date: string | null = null;
        try {
            const output = execFileSync(
                'git',
                ['log', '--diff-filter=A', '--follow', '--format=%cI', '--', relativePath],
                { cwd: docsDir, encoding: 'utf8', stdio: ['ignore', 'pipe', 'ignore'] },
            );
            date = output.trim().split('\n').filter(Boolean).pop() ?? null;
        } catch {
            date = null;
        }
        firstCommitDates.set(relativePath, date);
    }
    return firstCommitDates.get(relativePath) ?? null;
};

/** Whether a sitemap URL's source page sets robots to noindex in its frontmatter. */
const isNoindexPage = (url: string): boolean => {
    const page = url
        .replace(/^\//, '')
        .replace(/(^|\/)$/, '$1index.html')
        .replace(/\.html$/, '.md');
    try {
        const frontmatter =
            readFileSync(join(docsDir, page), 'utf8').match(/^---\r?\n([\s\S]*?)\r?\n---/)?.[1] ?? '';
        return (
            /name:\s*['"]?robots['"]?\s*\n\s*content:\s*['"]?[^\n]*noindex/i.test(frontmatter) ||
            /^robots:\s*['"]?[^\n]*noindex/im.test(frontmatter)
        );
    } catch {
        return false;
    }
};

export default defineConfig({
    appearance: false,
    base: `${siteBase}/`,
    cleanUrls: false,
    title: 'Laravel Lang Sync Inertia',
    titleTemplate: ':title | Laravel Lang Sync',
    lang: 'en-US',

    description:
        'Seamlessly export and synchronize Laravel PHP language and translation files to Inertia.js applications with Vue, React, and Svelte i18n helpers.',

    lastUpdated: true,

    sitemap: {
        hostname: siteOrigin,
        transformItems: (items) =>
            items
                .filter((item) => !isNoindexPage(item.url))
                .map((item) => ({
                    ...item,
                    url: `${siteBase}/${item.url}`.replace(/\/+/g, '/'),
                })),
    },

    head: [
        // Force light mode
        ['meta', { name: 'color-scheme', content: 'light' }],
        ['meta', { name: 'theme-color', content: '#ffffff' }],
        [
            'script',
            {},
            "document.documentElement.classList.remove('dark');try{localStorage.removeItem('vitepress-theme-appearance');}catch(e){}",
        ],

        // Basic SEO
        ['meta', { name: 'author', content: 'Er Amit Gupta' }],
        [
            'meta',
            {
                name: 'robots',
                content:
                    'index, follow, max-image-preview:large, max-snippet:-1, max-video-preview:-1',
            },
        ],
        [
            'meta',
            {
                name: 'googlebot',
                content:
                    'index, follow, max-image-preview:large, max-snippet:-1, max-video-preview:-1',
            },
        ],
        [
            'meta',
            {
                name: 'bingbot',
                content:
                    'index, follow, max-image-preview:large, max-snippet:-1, max-video-preview:-1',
            },
        ],

        // Google Verification
        [
            'meta',
            {
                name: 'google-site-verification',
                content: searchConsoleVerification,
            },
        ],

        [
            'meta',
            {
                property: 'og:site_name',
                content: 'Laravel Lang Sync Inertia — ERAG',
            },
        ],
        [
            'meta',
            {
                property: 'og:image',
                content: socialImage,
            },
        ],
        ['meta', { property: 'og:image:type', content: 'image/png' }],
        ['meta', { property: 'og:image:width', content: '1200' }],
        ['meta', { property: 'og:image:height', content: '630' }],
        ['meta', { property: 'og:locale', content: 'en_US' }],

        // Twitter
        ['meta', { name: 'twitter:card', content: 'summary_large_image' }],
        [
            'meta',
            {
                name: 'twitter:image',
                content: socialImage,
            },
        ],
        ['meta', { name: 'twitter:creator', content: '@_eramitgupta' }],

        // Favicon
        [
            'link',
            {
                rel: 'icon',
                href: 'https://avatars.githubusercontent.com/u/72160684?v=4&size=64',
            },
        ],
    ],

    transformHead({ page, pageData, title, description }) {
        const url = canonicalUrl(page);
        const isHomePage = page === 'index.md';
        const isNotFound = page === '404.md';
        const articleTitle = pageData.title || title;
        const published = pageData.frontmatter.date
            ? new Date(pageData.frontmatter.date).toISOString()
            : firstCommitDate(page);
        const modified = pageData.lastUpdated
            ? new Date(pageData.lastUpdated).toISOString()
            : null;
        const dates = {
            ...(published ? { datePublished: published } : {}),
            ...(modified ? { dateModified: modified } : {}),
        };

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
                      primaryImageOfPage: {
                          '@type': 'ImageObject',
                          url: socialImage,
                          width: 1200,
                          height: 630,
                      },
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
                      ].map((crumb, index) => ({
                          '@type': 'ListItem',
                          position: index + 1,
                          ...crumb,
                      })),
                  },
              ];

        return [
            ['link', { rel: 'canonical', href: url }],
            [
                'meta',
                {
                    property: 'og:type',
                    content: isHomePage ? 'website' : 'article',
                },
            ],
            ['meta', { property: 'og:title', content: articleTitle }],
            ['meta', { property: 'og:description', content: description }],
            ['meta', { property: 'og:url', content: url }],
            ['meta', { name: 'twitter:title', content: articleTitle }],
            ['meta', { name: 'twitter:description', content: description }],
            ...(isNotFound
                ? []
                : [
                      [
                          'link',
                          {
                              rel: 'alternate',
                              type: 'text/markdown',
                              href: `${rawMarkdownBase}${pageData.relativePath}`,
                          },
                      ] as [string, Record<string, string>],
                  ]),
            ...(!isHomePage && published
                ? [['meta', { property: 'article:published_time', content: published }] as [string, Record<string, string>]]
                : []),
            ...(!isHomePage && modified
                ? [['meta', { property: 'article:modified_time', content: modified }] as [string, Record<string, string>]]
                : []),
            ...(isNotFound
                ? []
                : [
                      [
                          'script',
                          { type: 'application/ld+json' },
                          JSON.stringify({ '@context': 'https://schema.org', '@graph': graph }),
                      ] as [string, Record<string, string>, string],
                  ]),
        ];
    },

    themeConfig: {
        logoLink: `${siteBase}/`,

        nav: [
            {
                text: '<span class="nav-support-btn">Support the Project <svg class="nav-star-icon" viewBox="0 0 24 24" width="14" height="14" fill="#fbbf24"><path d="M12 2l3.09 6.26L22 9.27l-5 4.87 1.18 6.88L12 17.77l-6.18 3.25L7 14.14 2 9.27l6.91-1.01L12 2z"/></svg></span>',
                link: 'https://github.com/eramitgupta/laravel-lang-sync-inertia',
                noIcon: true,
            },
        ],

        sidebar: [
            { text: 'Overview', link: '/' },
            { text: 'Introduction', link: '/introduction.html' },
            { text: 'Installation', link: '/installation.html' },
            { text: 'Config', link: '/config.html' },
            {
                text: 'Framework Guides',
                items: [
                    { text: 'Laravel', link: '/laravel.html' },
                    { text: 'Export to JSON', link: '/exporting.html' },
                    { text: 'Vue', link: '/vue.html' },
                    { text: 'React', link: '/react.html' },
                    { text: 'Svelte', link: '/svelte.html' },
                ],
            },
            {
                text: 'Reference',
                items: [
                    { text: 'API Helpers', link: '/api.html' },
                    { text: 'Contributing', link: '/contributing.html' },
                ],
            },
        ],

        search: {
            provider: 'local',
        },

        socialLinks: [
            {
                icon: 'github',
                link: 'https://github.com/eramitgupta/laravel-lang-sync-inertia',
            },
        ],

        footer: {
            message: 'MIT License © <a href="https://github.com/eramitgupta">eramitgupta</a>',
        },

        outline: {
            level: [2, 3],
            label: 'On this page',
        },

        docFooter: {
            prev: 'Previous page',
            next: 'Next page',
        },
    },
});
