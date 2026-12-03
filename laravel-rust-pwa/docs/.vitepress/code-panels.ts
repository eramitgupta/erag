import type { ShikiTransformer, ThemeRegistration } from 'shiki'

/**
 * Code panels for this section: the syntax colours of the landing page, and lines that wrap
 * under themselves instead of running off the panel. Every value here passes WCAG AA on the
 * section's background (#f7f4ee light, #14120f dark).
 */

type Tokens = { bg: string; base: string; keyword: string; type: string; fn: string; string: string; muted: string }

const light: Tokens = {
  bg: '#f7f4ee',
  base: '#2a2621', // 13.6:1
  keyword: '#6a3d9c', // 6.9:1
  type: '#7a5200', // 6.3:1
  fn: '#2b5a8a', // 6.5:1
  string: '#3e6a30', // 5.8:1
  muted: '#6c6358', // 5.4:1
}

const dark: Tokens = {
  bg: '#14120f',
  base: '#e4ddd2', // 13.9:1
  keyword: '#c3a9dd', // 8.9:1
  type: '#dcc38c', // 10.9:1
  fn: '#a0bfdc', // 9.8:1
  string: '#adc69e', // 10.1:1
  muted: '#968c7f', // 5.7:1
}

const theme = (name: string, type: 'light' | 'dark', c: Tokens): ThemeRegistration => ({
  name,
  type,
  fg: c.base,
  bg: c.bg,
  colors: { 'editor.background': c.bg, 'editor.foreground': c.base },
  tokenColors: [
    { settings: { foreground: c.base, background: c.bg } },
    { scope: ['comment', 'punctuation.definition.comment'], settings: { foreground: c.muted } },
    { scope: ['meta.attribute', 'punctuation.definition.attribute'], settings: { foreground: c.muted } },
    {
      scope: ['keyword', 'storage', 'storage.type', 'storage.modifier', 'variable.language', 'constant.language', 'keyword.operator.new'],
      settings: { foreground: c.keyword },
    },
    { scope: ['keyword.operator', 'punctuation'], settings: { foreground: c.base } },
    {
      scope: ['entity.name.type', 'entity.name.class', 'support.type', 'support.class', 'entity.name.section', 'constant.numeric', 'constant.character'],
      settings: { foreground: c.type },
    },
    {
      scope: ['entity.name.function', 'support.function', 'meta.function-call', 'entity.name.tag', 'entity.name.command'],
      settings: { foreground: c.fn },
    },
    { scope: ['string', 'punctuation.definition.string', 'markup.inserted'], settings: { foreground: c.string } },
    { scope: ['variable.other.key', 'support.type.property-name', 'keyword.other.definition.ini', 'entity.other.attribute-name'], settings: { foreground: c.keyword } },
    { scope: ['markup.deleted'], settings: { foreground: c.keyword } },
  ],
})

export const codeThemes = {
  light: theme('erag-warm-light', 'light', light),
  dark: theme('erag-warm-dark', 'dark', dark),
}

type Node = { type: string; value?: string; tagName?: string; properties?: Record<string, unknown>; children?: Node[] }

const wbr = (): Node => ({ type: 'element', tagName: 'wbr', properties: {}, children: [] })

/**
 * Break hints for long lines: a line may wrap after ->, ::, a namespace \ or a / in a path, before
 * anywhere else, and -> and :: never split in two. The hints carry no text, so copied code is unchanged.
 */
const addBreakHints = (token: Node) => {
  const text = token.children?.[0]
  if (token.children?.length !== 1 || text?.type !== 'text' || typeof text.value !== 'string') return
  if (!/->|::|\\|\/[\w-]/.test(text.value)) return
  const children: Node[] = []
  for (const part of text.value.split(/(->|::|\\|\/(?=[\w-]))/)) {
    if (!part) continue
    if (part === '->' || part === '::') {
      children.push({ type: 'element', tagName: 'span', properties: { class: 'nb' }, children: [{ type: 'text', value: part }] }, wbr())
    } else if (part === '\\' || part === '/') {
      children.push({ type: 'text', value: part }, wbr())
    } else {
      children.push({ type: 'text', value: part })
    }
  }
  token.children = children
}

/**
 * Marks each line's indentation so a long line wraps under its own code, and puts the leading
 * spaces in their own span so phones can draw them narrower. The spaces stay in the text, so
 * copied code keeps its indentation.
 */
export const panelLines: ShikiTransformer = {
  name: 'erag:panel-lines',
  pre(node) {
    // A table drawn with box characters would lose its columns if it wrapped: it scrolls instead.
    if (/[┌│╞└]/.test(this.source)) this.addClassToHast(node, 'is-drawn')
  },
  line(node) {
    const line = node as unknown as Node
    let indent = 0
    const tokens = line.children ?? []
    for (let index = 0; index < tokens.length; index++) {
      const token = tokens[index]
      const text = token.children?.[0]
      if (token.type !== 'element' || text?.type !== 'text' || typeof text.value !== 'string') break
      const spaces = text.value.length - text.value.trimStart().length
      indent += spaces
      if (spaces === 0) break
      if (spaces < text.value.length) {
        // Split the token: its leading spaces become their own span.
        tokens.splice(index, 0, { type: 'element', tagName: 'span', properties: { class: 'indent' }, children: [{ type: 'text', value: text.value.slice(0, spaces) }] })
        text.value = text.value.slice(spaces)
        break
      }
      token.properties = { ...token.properties, class: 'indent' }
    }
    if (this.options.lang === 'diff') {
      // A diff line starts with its + or - marker: the code's indentation comes after it.
      const text = (line.children ?? []).map((token) => token.children?.map((child) => child.value ?? '').join('') ?? '').join('')
      indent = 1 + text.slice(1).length - text.slice(1).trimStart().length
    }
    for (const token of line.children ?? []) {
      if (token.type === 'element' && token.properties?.class !== 'indent') addBreakHints(token)
    }
    const style = typeof line.properties?.style === 'string' ? `${line.properties.style};` : ''
    line.properties = { ...line.properties, style: `${style}--indent:${indent}` }
  },
  code(node) {
    // Lines are blocks, so the newlines between them would print as empty lines.
    const code = node as unknown as Node
    code.children = (code.children ?? []).filter((child) => !(child.type === 'text' && child.value === '\n'))
  },
}

type Fence = (tokens: { info: string }[], index: number, ...rest: unknown[]) => string
type Inline = (tokens: { attrSet: (name: string, value: string) => void }[], index: number, ...rest: unknown[]) => string
type Markdown = { renderer: { rules: { fence?: Fence; code_inline?: Inline } }; utils: { escapeHtml: (text: string) => string } }

/**
 * A file name in a code block's info string, such as ```rust [src/app.rs], becomes the block's
 * header label in place of its language. Blocks without one keep their language label.
 */
export const fileTitles = (md: Markdown) => {
  const fence = md.renderer.rules.fence
  if (!fence) return
  md.renderer.rules.fence = (tokens, index, ...rest) => {
    // Read the title first: VitePress's own fence renderer removes it from the info string.
    const title = tokens[index].info.match(/\[([^\]]+)\]/)?.[1]?.trim()
    const html = fence(tokens, index, ...rest)
    if (!title) return html
    const attribute = ` data-title="${md.utils.escapeHtml(title)}"`
    // The label is the span's ::after, and attr() reads the span's own attributes.
    return html
      .replace(/^<div class="language-[^"]*"/, (open) => open + attribute)
      .replace('<span class="lang">', `<span class="lang"${attribute}>`)
  }
}

/**
 * Inline code is shown as written: the guides quote template code such as {{ pwa_scripts() }},
 * which Vue would otherwise read as an expression of its own.
 */
export const inlineCodeAsWritten = (md: Markdown) => {
  const codeInline = md.renderer.rules.code_inline
  if (!codeInline) return
  md.renderer.rules.code_inline = (tokens, index, ...rest) => {
    tokens[index].attrSet('v-pre', '')
    return codeInline(tokens, index, ...rest)
  }
}
