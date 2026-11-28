import { execFileSync } from 'node:child_process'
import { existsSync, readdirSync } from 'node:fs'
import { readFile, writeFile } from 'node:fs/promises'
import { join, resolve } from 'node:path'

/**
 * Sets every <lastmod> in public/sitemap.xml to the last git commit date of the page's source file.
 * URLs, their order, priorities and images are left exactly as they are.
 *
 * Needs full git history (CI checks out with fetch-depth: 0); in a shallow clone every file
 * would report the same commit date.
 */
const siteOrigin = 'https://erag.in'
const sitemapPath = resolve('public/sitemap.xml')

const lastCommitDate = (paths) => {
  const existing = paths.filter((path) => existsSync(path))

  if (!existing.length) {
    return null
  }

  const output = execFileSync('git', ['log', '-1', '--format=%cI', '--', ...existing], { encoding: 'utf8' }).trim()

  return output ? new Date(output) : null
}

const toLastmod = (date) => `${date.toISOString().slice(0, 19)}+00:00`

const componentFiles = (directory) => (existsSync(directory)
  ? readdirSync(directory).filter((file) => file.endsWith('.vue')).map((file) => join(directory, file))
  : [])

/**
 * Source files whose changes alter the page at this URL.
 */
const sourcesFor = (url) => {
  const path = url.slice(siteOrigin.length + 1)

  if (path === '') {
    return ['index.html']
  }

  if (!path.includes('/')) {
    return [path]
  }

  const [section, ...rest] = path.split('/')
  const page = rest.join('/')

  if (section === 'blog' && page === '') {
    const posts = readdirSync('blog/docs').filter((file) => file.endsWith('.md')).map((file) => join('blog/docs', file))

    return [...posts, 'blog/docs/.vitepress/theme/components/BlogIndex.vue']
  }

  if (page === '' || page.endsWith('/')) {
    const index = join(section, 'docs', page, 'index.md')

    // Package home pages render most of their content from theme components.
    return page === '' ? [index, ...componentFiles(join(section, 'docs/.vitepress/theme/components'))] : [index]
  }

  return [join(section, 'docs', page.replace(/\.html$/, '.md'))]
}

const sitemap = await readFile(sitemapPath, 'utf8')
const missing = []
let changed = 0

const updated = sitemap.replace(
  /(<loc>([^<]+)<\/loc>\s*<lastmod>)([^<]+)(<\/lastmod>)/g,
  (match, before, url, lastmod, after) => {
    const date = lastCommitDate(sourcesFor(url))

    if (!date) {
      missing.push(url)

      return match
    }

    const next = toLastmod(date)

    if (next !== lastmod) {
      changed++
    }

    return `${before}${next}${after}`
  },
)

await writeFile(sitemapPath, updated)

console.log(`Sitemap lastmod synced from git: ${changed} updated.`)

if (missing.length) {
  console.warn(`No git history for ${missing.length} URL(s), lastmod left unchanged:\n${missing.join('\n')}`)
}
