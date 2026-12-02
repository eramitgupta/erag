import type { Theme } from 'vitepress'
import DefaultTheme from 'vitepress/theme'
import { h } from 'vue'
import CopyPage from './components/CopyPage.vue'
import RustHome from './components/RustHome.vue'
import SiteFooter from './components/SiteFooter.vue'
import { useSectionMotion } from './motion'
import './style.css'
import './motion.css'

export default {
  extends: DefaultTheme,
  Layout: () =>
    h(DefaultTheme.Layout, null, {
      'doc-before': () => h(CopyPage),
      'doc-after': () => h(SiteFooter, { compact: true }),
    }),
  enhanceApp({ app }) {
    app.component('RustHome', RustHome)
  },
  setup() {
    useSectionMotion()
  }
} satisfies Theme
