/**
 * A post's FAQ, from its `faq` frontmatter: `q` is the question, `a` the answer, in plain text
 * with `inline code` and [links](https://example.com). The same list renders the visible section
 * (PostFaq.vue) and the FAQPage structured data (config.mts), so the two never drift apart.
 */
export type FaqItem = { q: string, a: string }

const escapeHtml = (value: string): string => value
  .replaceAll('&', '&amp;')
  .replaceAll('<', '&lt;')
  .replaceAll('>', '&gt;')
  .replaceAll('"', '&quot;')

const linkPattern = /\[([^\]]+)\]\(([^)\s]+)\)/g
const codePattern = /`([^`]+)`/g

/** The answer as HTML: escaped text, with its code spans and links. */
export const faqAnswerHtml = (answer: string): string => escapeHtml(answer)
  .replace(codePattern, '<code>$1</code>')
  .replace(linkPattern, (_match, text: string, href: string) => `<a href="${href}">${text}</a>`)

/** The answer as the plain text a reader sees, for the structured data. */
export const faqAnswerText = (answer: string): string => answer
  .replace(linkPattern, '$1')
  .replace(codePattern, '$1')

/** The question's anchor id. */
export const faqSlug = (question: string): string => question
  .toLowerCase()
  .replace(/[^a-z0-9]+/g, '-')
  .replace(/^-|-$/g, '')
