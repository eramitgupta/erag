// https://vitepress.dev/guide/custom-theme
import { useData, type Theme } from 'vitepress';
import DefaultTheme from 'vitepress/theme';
import CopyPage from './components/CopyPage.vue';
import { defineAsyncComponent, defineComponent, h, onMounted, resolveComponent } from 'vue';
import HeroBadge from './components/HeroBadge.vue';
import HeroFloaters from './components/HeroFloaters.vue';
import HeroInstall from './components/HeroInstall.vue';
import PromptLibrary from './components/PromptLibrary.vue';
import StackTabs from './components/StackTabs.vue';
import './demo-reset.css';
import './demo.css';
import { installFrameworkTabs } from './framework-tabs';
import './style.css';

// Loaded on demand so pages without the demo don't download the forms package.
const FormPlayground = defineAsyncComponent(() => import('./components/FormPlayground.vue'));

/**
 * On the home page the playground renders only in the browser, so its chunks
 * (the forms package, Rating and the other demo fields) aren't preloaded with
 * the page. The demo page still renders it on the server.
 */
const LazyFormPlayground = defineComponent({
    name: 'LazyFormPlayground',
    inheritAttrs: false,
    setup(_, { attrs }) {
        const { page } = useData();
        // VitePress registers <ClientOnly> globally; it isn't exported from 'vitepress' in 1.x.
        const ClientOnly = resolveComponent('ClientOnly');

        return () =>
            page.value.relativePath === 'index.md'
                ? h(ClientOnly, null, { default: () => h(FormPlayground, attrs) })
                : h(FormPlayground, attrs);
    },
});

export default {
    extends: DefaultTheme,
    Layout: () =>
        h(DefaultTheme.Layout, null, {
            'home-hero-info-before': () => [h(HeroFloaters), h(HeroBadge)],
            'home-hero-actions-after': () => h(HeroInstall),
            'doc-before': () => h(CopyPage),
        }),
    enhanceApp({ app, router, siteData }) {
        app.component('PromptLibrary', PromptLibrary);
        app.component('StackTabs', StackTabs);
        app.component('FormPlayground', LazyFormPlayground);
        app.component(
            'IconGallery',
            defineAsyncComponent(() => import('./components/IconGallery.vue')),
        );
        app.component(
            'Example',
            defineAsyncComponent(() => import('./components/Example.vue')),
        );
    },
    setup() {
        // Picking Vue, React or Svelte, or Laravel (PHP) or Laravel Rust, in one code group switches them all.
        onMounted(installFrameworkTabs);
    },
} satisfies Theme;
