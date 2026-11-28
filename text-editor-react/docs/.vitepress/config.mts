import { execFileSync } from 'node:child_process';
import { existsSync, readFileSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { defineConfig, type HeadConfig } from 'vitepress';

const __dirname = dirname(fileURLToPath(import.meta.url));
const localLibrary = resolve(__dirname, '../../../../text-editor-react/src/index.ts');
const ciLibrary = resolve(__dirname, '../../../text-editor-react-library/src/index.ts');
const librarySource = existsSync(localLibrary) ? localLibrary : ciLibrary;
const srcDir = resolve(__dirname, '..');

const siteOrigin = 'https://erag.in';
const siteBase = '/text-editor-react';
const siteUrl = `${siteOrigin}${siteBase}`;
const siteName = 'Text Editor React';
const packageName = '@erag/text-editor-react';
const codeRepository = 'https://github.com/the-erag/text-editor-react';
const socialImage = 'https://erag.in/og-image-erag.png';
const markdownSourceBase =
    'https://raw.githubusercontent.com/eramitgupta/erag/main/text-editor-react/docs';

const softwareId = `${siteUrl}/#software`;
const sourceCodeId = `${siteUrl}/#source-code`;

const author = {
    '@type': 'Person',
    '@id': 'https://erag.in/#person',
    name: 'Er Amit Gupta',
    url: 'https://erag.in/about.html',
    sameAs: [
        'https://github.com/eramitgupta',
        'https://www.linkedin.com/in/eramitgupta/',
        'https://www.npmjs.com/~eramitgupta',
    ],
};

const publisher = {
    '@type': 'Organization',
    '@id': 'https://erag.in/#organization',
    name: 'ERAG',
    url: 'https://erag.in/',
    logo: {
        '@type': 'ImageObject',
        url: 'https://erag.in/erag-logo-512.png',
        width: 512,
        height: 512,
    },
    sameAs: ['https://github.com/the-erag', 'https://www.linkedin.com/company/the-erag', 'https://x.com/the_erag', 'https://www.instagram.com/the.erag', 'https://packagist.org/packages/erag/'],
};

/** The `version` of a package.json on disk, or null when the file is missing or unreadable. */
const readPackageVersion = (packageJsonPath: string): string | null => {
    try {
        const version = JSON.parse(readFileSync(packageJsonPath, 'utf8')).version;
        return typeof version === 'string' && version ? version : null;
    } catch {
        return null;
    }
};

const firstCommitDates = new Map<string, string | null>();

/** The date a docs page was first committed (ISO 8601), cached per file; null when git cannot tell. */
const firstCommitDate = (relativePath: string): string | null => {
    if (!firstCommitDates.has(relativePath)) {
        let date: string | null = null;
        try {
            const output = execFileSync(
                'git',
                ['log', '--diff-filter=A', '--follow', '--format=%cI', '--', relativePath],
                { cwd: srcDir, encoding: 'utf8', stdio: ['ignore', 'pipe', 'ignore'] },
            );
            date = output.trim().split('\n').filter(Boolean).pop() ?? null;
        } catch {
            date = null;
        }
        firstCommitDates.set(relativePath, date);
    }
    return firstCommitDates.get(relativePath) ?? null;
};

/** The frontmatter `date` when set, otherwise the page's first git commit date. */
const publishedDate = (frontmatterDate: unknown, relativePath: string): string | null => {
    if (frontmatterDate instanceof Date && !Number.isNaN(frontmatterDate.getTime())) {
        return frontmatterDate.toISOString();
    }
    if (typeof frontmatterDate === 'string' && frontmatterDate.trim()) {
        return frontmatterDate.trim();
    }
    return firstCommitDate(relativePath);
};

/** The Markdown source file behind a sitemap URL (e.g. `api.html` -> `api.md`). */
const sourceFileFromUrl = (url: string): string => {
    const path = url.replace(/^\/+/, '');
    if (!path || path.endsWith('/')) {
        return `${path}index.md`;
    }
    return path.replace(/\.html$/, '.md');
};

/** Whether a page's frontmatter sets a robots directive containing noindex. */
const isNoindexPage = (relativePath: string): boolean => {
    const file = resolve(srcDir, relativePath);
    if (!existsSync(file)) {
        return false;
    }
    const frontmatter =
        readFileSync(file, 'utf8').match(/^---\r?\n([\s\S]*?)\r?\n---/)?.[1] ?? '';
    return (
        /^robots:.*noindex/im.test(frontmatter) ||
        /name:\s*['"]?robots['"]?\s*\r?\n\s*content:\s*[^\n]*noindex/i.test(frontmatter)
    );
};

/** Read from the library checkout the docs build against (local sibling repo or the CI clone). */
const softwareVersion = readPackageVersion(resolve(dirname(librarySource), '..', 'package.json'));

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

export default defineConfig({
    base: `${siteBase}/`,
    lang: 'en-US',
    title: 'Text Editor React',
    titleTemplate: ':title | Text Editor React',
    description:
        'A modern dependency-free React rich text editor (WYSIWYG). Supports TypeScript, mentions, merge tags, templates, image uploads, tables, and customizable toolbars.',
    cleanUrls: false,
    lastUpdated: true,
    sitemap: {
        hostname: siteOrigin,
        transformItems: (items) =>
            items
                .filter((item) => !isNoindexPage(sourceFileFromUrl(item.url)))
                .map((item) => {
                    const pageUrl =
                        item.url.replace(/^\/+|\/+$/g, '') || 'index.html';

                    return {
                        ...item,
                        url:
                            pageUrl === 'index.html'
                                ? `${siteBase}/`
                                : `${siteBase}/${pageUrl}`,
                    };
                }),
    },
    head: [
        [
            'link',
            {
                rel: 'icon',
                href: `${siteBase}/logo.svg`,
                type: 'image/svg+xml',
            },
        ],
        ['meta', { name: 'theme-color', content: '#087ea4' }],
        ['meta', { name: 'author', content: 'Er Amit Gupta' }],
        ['meta', { name: 'robots', content: 'index, follow, max-image-preview:large, max-snippet:-1, max-video-preview:-1' }],
        ['meta', { name: 'googlebot', content: 'index, follow, max-image-preview:large, max-snippet:-1, max-video-preview:-1' }],
        ['meta', { name: 'bingbot', content: 'index, follow, max-image-preview:large, max-snippet:-1, max-video-preview:-1' }],
        [
            'meta',
            { property: 'og:site_name', content: 'Text Editor React — ERAG' },
        ],
        ['meta', { property: 'og:image', content: socialImage }],
        ['meta', { property: 'og:image:width', content: '1200' }],
        ['meta', { property: 'og:image:height', content: '630' }],
        [
            'meta',
            {
                property: 'og:image:alt',
                content: 'Text Editor React documentation',
            },
        ],
        ['meta', { name: 'twitter:card', content: 'summary_large_image' }],
        ['meta', { name: 'twitter:creator', content: '@_eramitgupta' }],
        ['meta', { name: 'twitter:image', content: socialImage }],
        [
            'meta',
            {
                name: 'twitter:image:alt',
                content: 'Text Editor React documentation',
            },
        ],
        [
            'meta',
            {
                name: 'google-site-verification',
                content: searchConsoleVerification,
            },
        ],
    ],
    transformHead({ page, pageData, description }) {
        const url = canonicalUrl(page);
        const pageTitle = pageData.title || 'React Rich Text Editor';
        const isHomePage = page === 'index.md';
        const isNotFoundPage = page === '404.md';
        const modified = pageData.lastUpdated
            ? new Date(pageData.lastUpdated).toISOString()
            : null;

        const head: HeadConfig[] = [
            ['link', { rel: 'canonical', href: url }],
            [
                'meta',
                {
                    property: 'og:type',
                    content: isHomePage ? 'website' : 'article',
                },
            ],
            ['meta', { property: 'og:title', content: pageTitle }],
            ['meta', { property: 'og:description', content: description }],
            ['meta', { property: 'og:url', content: url }],
            ['meta', { property: 'og:locale', content: 'en_US' }],
            ['meta', { name: 'twitter:title', content: pageTitle }],
            ['meta', { name: 'twitter:description', content: description }],
        ];

        if (isNotFoundPage) {
            return head;
        }

        head.push([
            'link',
            {
                rel: 'alternate',
                type: 'text/markdown',
                href: `${markdownSourceBase}/${pageData.relativePath}`,
            },
        ]);

        let graph: Record<string, unknown>[];

        if (isHomePage) {
            const webPageId = `${url}#webpage`;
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
                    offers: {
                        '@type': 'Offer',
                        price: '0',
                        priceCurrency: 'USD',
                    },
                    downloadUrl: `https://www.npmjs.com/package/${packageName}`,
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
            ];
        } else {
            const published = publishedDate(
                pageData.frontmatter.date,
                pageData.relativePath,
            );
            const crumbs = [
                { name: 'Home', item: `${siteOrigin}/` },
                { name: siteName, item: `${siteUrl}/` },
                { name: pageTitle, item: url },
            ];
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
                    isPartOf: {
                        '@type': 'WebSite',
                        name: `${packageName} documentation`,
                        url: `${siteUrl}/`,
                    },
                    about: { '@id': softwareId },
                    author,
                    publisher,
                    ...(published ? { datePublished: published } : {}),
                    ...(modified ? { dateModified: modified } : {}),
                },
                {
                    '@type': 'BreadcrumbList',
                    '@id': `${url}#breadcrumb`,
                    itemListElement: crumbs.map((crumb, index) => ({
                        '@type': 'ListItem',
                        position: index + 1,
                        ...crumb,
                    })),
                },
            ];
        }

        head.push([
            'script',
            { type: 'application/ld+json' },
            JSON.stringify({ '@context': 'https://schema.org', '@graph': graph }),
        ]);

        return head;
    },
    themeConfig: {
        logo: '/logo.svg',
        logoLink: `${siteBase}/`,
        siteTitle: 'Text Editor React',
        nav: [
            { text: 'Guide', link: '/introduction.html' },
            { text: 'Examples', link: '/examples.html' },
            { text: 'Features', link: '/#features' },
            { text: 'Live Demo', link: '/#live-demo' },
            { text: 'API Reference', link: '/api.html' },
        ],
        sidebar: [
            {
                text: 'Getting Started',
                items: [
                    { text: 'Overview', link: '/' },
                    { text: 'Introduction', link: '/introduction.html' },
                    { text: 'Installation', link: '/installation.html' },
                    { text: 'Configuration', link: '/configuration.html' },
                    { text: 'Examples and Demos', link: '/examples.html' },
                    {
                        text: 'Laravel and Inertia Setup',
                        link: '/laravel-integration.html',
                    },
                ],
            },
            {
                text: 'Core Features',
                items: [
                    { text: 'Basic and Controlled Usage', link: '/usage.html' },
                    {
                        text: 'Workflow and Responsive UI',
                        link: '/editing-experience.html',
                    },
                    {
                        text: 'Menubar Customization',
                        link: '/menubar-customization.html',
                    },
                    {
                        text: 'Text Formatting and Fonts',
                        link: '/text-formatting.html',
                    },
                    {
                        text: 'Lists and Indentation',
                        link: '/lists-and-indentation.html',
                    },
                    {
                        text: 'Links and Anchors',
                        link: '/links-and-anchors.html',
                    },
                    {
                        text: 'Media and Video Embeds',
                        link: '/media-and-embeds.html',
                    },
                    { text: 'Table Editor', link: '/table-editor.html' },
                ],
            },
            {
                text: 'Advanced Plugins',
                items: [
                    { text: 'Mentions (@)', link: '/mentions.html' },
                    { text: 'Merge Tags', link: '/merge-tags.html' },
                    { text: 'Templates', link: '/templates.html' },
                    {
                        text: 'Image Upload and Resizing',
                        link: '/image-upload.html',
                    },
                    {
                        text: 'Special Characters',
                        link: '/special-characters.html',
                    },
                    {
                        text: 'Code, Preview and Fullscreen',
                        link: '/code-and-preview.html',
                    },
                    { text: 'Find and Replace', link: '/find-and-replace.html' },
                    {
                        text: 'Horizontal Rules and Date-Time',
                        link: '/horizontal-rules-and-datetime.html',
                    },
                ],
            },
            {
                text: 'Styling and Reference',
                items: [
                    {
                        text: 'CSS Customization Guide',
                        link: '/css-customization.html',
                    },
                    { text: 'API Reference', link: '/api.html' },
                    { text: 'Public TypeScript Types', link: '/types.html' },
                    { text: 'Security and Sanitization', link: '/security.html' },
                    { text: 'Changelog', link: '/changelog.html' },
                    { text: 'Contributing', link: '/contributing.html' },
                ],
            },
        ],
        search: {
            provider: 'local',
            options: {
                detailedView: true,
            },
        },
        outline: { level: [2, 3], label: 'On this page' },
        docFooter: { prev: 'Previous', next: 'Next' },
        footer: {
            message:
                'MIT License © <a href="https://github.com/eramitgupta">eramitgupta</a>',
        },
        socialLinks: [
            {
                icon: 'github',
                link: 'https://github.com/the-erag/text-editor-react',
            },
        ],
    },
    vite: {
        resolve: {
            alias: [{ find: /^@erag\/text-editor-react$/, replacement: librarySource }],
            dedupe: ['react', 'react-dom'],
        },
        esbuild: { jsx: 'automatic' },
        ssr: { noExternal: ['@erag/text-editor-react'] },
    },
});
