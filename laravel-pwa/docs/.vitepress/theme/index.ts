import type { Theme } from 'vitepress'
import DefaultTheme from 'vitepress/theme'
import { h } from 'vue'
import CopyPage from './components/CopyPage.vue'
import HomeLanding from './components/HomeLanding.vue'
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
    app.component('HomeLanding', HomeLanding)
  },
  setup() {
    useSectionMotion()
  }
} satisfies Theme
