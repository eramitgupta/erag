export type PackageInfo = {
  name: string
  docs: string
  repo: string
  stack: 'Laravel' | 'Vue' | 'React' | 'Inertia' | 'Rust'
  color: string
  /** The one command that installs the package, shown in the post's "Get started" box. */
  install?: string
  /** The package registry page, such as crates.io, linked from the "Get started" box. */
  registry?: { label: string, url: string }
}

/**
 * Every package a post can be filed under, keyed by the `package` frontmatter value.
 */
export const packages: Record<string, PackageInfo> = {
  'laravel-disposable-email': {
    name: 'Laravel Disposable Email',
    docs: 'https://erag.in/laravel-disposable-email/',
    repo: 'https://github.com/eramitgupta/laravel-disposable-email',
    stack: 'Laravel',
    color: '#ff4a3d',
    install: 'composer require erag/laravel-disposable-email',
    registry: { label: 'Packagist', url: 'https://packagist.org/packages/erag/laravel-disposable-email' },
  },
  'laravel-inertia-toast': {
    name: 'Laravel Inertia Toast',
    docs: 'https://erag.in/laravel-inertia-toast/',
    repo: 'https://github.com/eramitgupta/laravel-inertia-toast',
    stack: 'Inertia',
    color: '#a996ff',
  },
  'laravel-lang-sync-inertia': {
    name: 'Laravel Lang Sync Inertia',
    docs: 'https://erag.in/laravel-lang-sync-inertia/',
    repo: 'https://github.com/eramitgupta/laravel-lang-sync-inertia',
    stack: 'Inertia',
    color: '#a996ff',
  },
  'laravel-inertia-forms': {
    name: 'Laravel Inertia Forms',
    docs: 'https://erag.in/laravel-inertia-forms/',
    repo: 'https://github.com/eramitgupta/laravel-Inertia-forms',
    stack: 'Inertia',
    color: '#a996ff',
  },
  'laravel-pwa': {
    name: 'Laravel PWA',
    docs: 'https://erag.in/laravel-pwa/',
    repo: 'https://github.com/eramitgupta/laravel-pwa',
    stack: 'Laravel',
    color: '#ff4a3d',
    install: 'composer require erag/laravel-pwa',
    registry: { label: 'Packagist', url: 'https://packagist.org/packages/erag/laravel-pwa' },
  },
  'phone-number-vue': {
    name: 'Phone Number Vue',
    docs: 'https://erag.in/phone-number-vue/',
    repo: 'https://github.com/eramitgupta/phone-number-vue',
    stack: 'Vue',
    color: '#42b883',
    install: 'npm install @erag/phone-number-vue',
    registry: { label: 'npm', url: 'https://www.npmjs.com/package/@erag/phone-number-vue' },
  },
  'phone-number-react': {
    name: 'Phone Number React',
    docs: 'https://erag.in/phone-number-react/',
    repo: 'https://github.com/eramitgupta/phone-number-react',
    stack: 'React',
    color: '#61dafb',
    install: 'npm install @erag/phone-number-react',
    registry: { label: 'npm', url: 'https://www.npmjs.com/package/@erag/phone-number-react' },
  },
  'vue-toastification': {
    name: 'Vue Toastification',
    docs: 'https://erag.in/vue-toastification/',
    repo: 'https://github.com/eramitgupta/vue-toastification',
    stack: 'Vue',
    color: '#42b883',
    install: 'npm install @erag/vue-toastification',
    registry: { label: 'npm', url: 'https://www.npmjs.com/package/@erag/vue-toastification' },
  },
  'text-editor-vue': {
    name: 'Text Editor Vue',
    docs: 'https://erag.in/text-editor-vue/',
    repo: 'https://github.com/eramitgupta/text-editor-vue',
    stack: 'Vue',
    color: '#42b883',
    install: 'npm install @erag/text-editor-vue',
    registry: { label: 'npm', url: 'https://www.npmjs.com/package/@erag/text-editor-vue' },
  },
  'text-editor-react': {
    name: 'Text Editor React',
    docs: 'https://erag.in/text-editor-react/',
    repo: 'https://github.com/the-erag/text-editor-react',
    stack: 'React',
    color: '#61dafb',
    install: 'npm install @erag/text-editor-react',
    registry: { label: 'npm', url: 'https://www.npmjs.com/package/@erag/text-editor-react' },
  },
  'laravel-rust-disposable-email': {
    name: 'Laravel Rust Disposable Email',
    docs: 'https://erag.in/laravel-rust-disposable-email/',
    repo: 'https://github.com/eramitgupta/laravel-rust-disposable-email',
    stack: 'Rust',
    color: '#ce422b',
    install: 'cargo add laravel-rust-disposable-email',
    registry: { label: 'crates.io', url: 'https://crates.io/crates/laravel-rust-disposable-email' },
  },
  'laravel-rust-pwa': {
    name: 'Laravel Rust PWA',
    docs: 'https://erag.in/laravel-rust-pwa/',
    repo: 'https://github.com/eramitgupta/laravel-rust-pwa',
    stack: 'Rust',
    color: '#ce422b',
    install: 'cargo add laravel-rust-pwa',
    registry: { label: 'crates.io', url: 'https://crates.io/crates/laravel-rust-pwa' },
  },
}
