<script setup lang="ts">
import { shallowRef } from 'vue';
import { withBase } from 'vitepress';
import { Editor, type EditorInit } from '@erag/text-editor-vue';
import '@erag/text-editor-vue/style.css';
import { demoImageUpload } from './demoImageUpload';
import HomeComparison from './HomeComparison.vue';
import HomeEditorDemo from './HomeEditorDemo.vue';
import HomeFaq from './HomeFaq.vue';
import HomeFeatures from './HomeFeatures.vue';
import HomeInstallCommand from './HomeInstallCommand.vue';
import HomeModes from './HomeModes.vue';
import HomeWhyUseIt from './HomeWhyUseIt.vue';

const facts = [
    'MIT License',
    '73 KB gzipped',
    'No runtime dependencies',
    'TypeScript',
    'Vue 3.5+',
    'Light and dark theme',
];
const heroContent = shallowRef(
    '<p>Welcome to <strong>@erag/text-editor-vue</strong> 👋</p>' +
        '<p>Hey <span class="erag-mention" data-erag-mention="true" data-erag-mention-id="developer" data-erag-mention-label="Developer" data-erag-mention-value="developer@example.com" contenteditable="false">@Developer</span>, explore the <span class="erag-merge-tag" data-erag-merge-tag="true" data-erag-merge-tag-value="{{project.name}}" data-erag-merge-tag-name="Project Name" contenteditable="false">{{project.name}}</span> workspace.</p>' +
        '<p>Type <strong>@</strong> or <strong>{{</strong> to try it here, or scroll down for the full editor.</p>',
);
const heroEditorConfig: EditorInit = {
    height: 250,
    minHeight: 200,
    menubar: ['file', 'edit', 'view', 'insert', 'format', 'table', 'help'],
    toolbar: false,
    statusbar: false,
    resize: false,
    imagesUploadHandler: demoImageUpload,
    mentions: {
        enabled: true,
        items: [
            {
                id: 'developer',
                label: 'Developer',
                description: 'Frontend developer',
                value: 'developer@example.com',
            },
            {
                id: 'jane-smith',
                label: 'Jane Smith',
                description: 'Product designer',
                value: 'jane.smith@example.com',
            },
        ],
    },
    mergeTags: {
        enabled: true,
        items: [
            {
                name: 'Invoice total',
                value: '{{invoice.total}}',
                group: 'Invoice',
            },
            {
                name: 'Client name',
                value: '{{client.name}}',
                group: 'Client',
            },
        ],
    },
};
</script>

<template>
    <div class="custom-home">
        <section class="hero-section">
            <div class="hero-container">
                <div class="hero-content">
                    <div class="hero-badge">Free and open source</div>
                    <h1 class="hero-title">
                        Rich text editor
                        <span class="text-gradient">for Vue 3</span>
                    </h1>
                    <p class="hero-subtitle">
                        One component with formatting, tables, images, mentions
                        and merge tags. Bind it with <code>v-model</code> and
                        start writing.
                    </p>
                    <div class="hero-actions">
                        <a
                            :href="withBase('/installation.html')"
                            class="btn btn-primary"
                            >Get started</a
                        >
                        <a href="#live-demo" class="btn btn-secondary"
                            >Try the demo</a
                        >
                        <a
                            href="https://github.com/eramitgupta/text-editor-vue"
                            class="btn btn-secondary"
                            target="_blank"
                            rel="noopener"
                            >GitHub</a
                        >
                    </div>
                    <HomeInstallCommand />
                </div>

                <div class="hero-visual">
                    <div class="editor-mockup">
                        <div class="editor-inner vp-raw">
                            <div class="editor-header" aria-hidden="true">
                                <div class="editor-dots">
                                    <i></i><i></i><i></i>
                                </div>
                            </div>
                            <Editor
                                v-model="heroContent"
                                :init="heroEditorConfig"
                                aria-label="Interactive text editor demo"
                            />
                        </div>
                    </div>
                </div>
            </div>

            <ul class="hero-facts">
                <li v-for="fact in facts" :key="fact" class="hero-facts__item">
                    {{ fact }}
                </li>
            </ul>
        </section>

        <HomeEditorDemo />
        <HomeWhyUseIt />
        <HomeModes />
        <HomeFeatures />
        <HomeComparison />
        <HomeFaq />

        <section class="home-cta">
            <h2 class="home-cta__title">Add it to your Vue app</h2>
            <p class="home-cta__text">
                Install the package, import the stylesheet and add one
                component.
            </p>
            <HomeInstallCommand />
            <div class="hero-actions home-cta__actions">
                <a
                    :href="withBase('/installation.html')"
                    class="btn btn-primary"
                    >Read the setup guide</a
                >
                <a
                    :href="withBase('/examples.html')"
                    class="btn btn-secondary"
                    >Browse examples</a
                >
            </div>
        </section>
    </div>
</template>

<style scoped>
.custom-home {
    width: 100%;
    max-width: 100%;
    margin-top: -64px;
    overflow-x: hidden;
    color: var(--vp-c-text-1);
    font-family: var(--vp-font-family-base);
}

/* Gradients and Text */
.text-gradient {
    background: linear-gradient(135deg, #0f766e 0%, #2dd4bf 100%);
    -webkit-background-clip: text;
    -webkit-text-fill-color: transparent;
    display: inline-block;
}
.dark .text-gradient {
    background: linear-gradient(135deg, #2dd4bf 0%, #38bdf8 100%);
    -webkit-background-clip: text;
    -webkit-text-fill-color: transparent;
}

/* Hero */
.hero-section {
    padding: 6.5rem 2rem 2.5rem;
    background: radial-gradient(
        circle at 50% -20%,
        var(--vp-c-brand-soft) 0%,
        transparent 60%
    );
}
.hero-container {
    display: grid;
    grid-template-columns: minmax(0, 1fr) minmax(0, 1.1fr);
    gap: 3.5rem;
    align-items: center;
    width: 100%;
    max-width: 1240px;
    margin: 0 auto;
    box-sizing: border-box;
}
.hero-content,
.hero-visual {
    width: 100%;
    max-width: 100%;
    box-sizing: border-box;
}
.hero-badge {
    display: inline-block;
    margin-bottom: 1.25rem;
    padding: 0.35rem 0.9rem;
    border: 1px solid var(--vp-c-border);
    border-radius: 50px;
    color: var(--vp-c-brand-1);
    background: var(--vp-c-bg-soft);
    font-size: 0.85rem;
    font-weight: 600;
}
.hero-title {
    margin: 0 0 1.25rem;
    font-size: 3.5rem;
    font-weight: 800;
    line-height: 1.08;
    letter-spacing: -0.03em;
}
.hero-subtitle {
    margin: 0 0 2rem;
    color: var(--vp-c-text-2);
    font-size: 1.2rem;
    line-height: 1.6;
}
.hero-actions {
    display: flex;
    flex-wrap: wrap;
    gap: 0.75rem;
    margin-bottom: 1.25rem;
}
.hero-facts {
    display: flex;
    flex-wrap: wrap;
    gap: 0.75rem 2rem;
    justify-content: center;
    max-width: 1240px;
    margin: 4rem auto 0;
    padding: 1.5rem 0 0;
    border-top: 1px solid var(--vp-c-divider);
    list-style: none;
}
.hero-facts__item {
    margin: 0;
    color: var(--vp-c-text-2);
    font-size: 0.95rem;
    font-weight: 500;
}
.hero-facts__item::before {
    margin-right: 0.5rem;
    color: var(--vp-c-brand-1);
    font-weight: 700;
    content: '✓';
}

/* Buttons */
.btn {
    padding: 0.75rem 1.5rem;
    border-radius: 8px;
    font-weight: 600;
    text-decoration: none !important;
    transition: all 0.2s ease;
}
.btn-primary {
    background: var(--vp-button-brand-bg);
    color: var(--vp-button-brand-text);
    border: 1px solid var(--vp-button-brand-border);
}
.btn-primary:hover {
    background: var(--vp-button-brand-hover-bg);
    color: var(--vp-button-brand-hover-text);
    transform: translateY(-2px);
    box-shadow: 0 10px 15px -3px rgba(15, 118, 110, 0.2);
}
.btn-secondary {
    background: var(--vp-c-bg-soft);
    color: var(--vp-c-text-1);
    border: 1px solid var(--vp-c-border);
}
.btn-secondary:hover {
    border-color: var(--vp-c-brand-1);
    transform: translateY(-2px);
}
.btn:focus-visible {
    outline: 2px solid var(--vp-c-brand-1);
    outline-offset: 2px;
}

/* Editor Mockup */
.editor-mockup {
    --hero-editor-border-color: var(--vp-c-border);

    background: var(--vp-c-bg);
    border: 1px solid var(--hero-editor-border-color);
    border-radius: 12px;
    box-shadow: 0 25px 50px -12px rgba(0, 0, 0, 0.15);
    position: relative;
    z-index: 2;
    transition:
        box-shadow 0.3s ease,
        border-color 0.3s ease;
}
.editor-mockup::after {
    position: absolute;
    z-index: 3;
    right: -1px;
    bottom: -1px;
    left: -1px;
    height: 13px;
    pointer-events: none;
    content: '';
    border-right: 1px solid var(--hero-editor-border-color);
    border-bottom: 1px solid var(--hero-editor-border-color);
    border-left: 1px solid var(--hero-editor-border-color);
    border-radius: 0 0 12px 12px;
}
.editor-inner {
    max-width: 100%;
    overflow: hidden;
    border-radius: 11px;
    box-sizing: border-box;
}
.dark .editor-mockup {
    box-shadow: 0 25px 50px -12px rgba(0, 0, 0, 0.5);
}
.editor-mockup:hover {
    --hero-editor-border-color: color-mix(
        in srgb,
        var(--vp-c-brand-1) 45%,
        var(--vp-c-border)
    );
    border-color: var(--hero-editor-border-color);
    box-shadow: 0 28px 55px -12px rgba(0, 0, 0, 0.2);
}
.editor-header {
    background: var(--vp-c-bg-soft);
    padding: 0.75rem 1rem;
    border-bottom: 1px solid var(--vp-c-border);
    border-radius: 11px 11px 0 0;
}
.editor-dots i {
    display: inline-block;
    width: 10px;
    height: 10px;
    border-radius: 50%;
    background: #ff5f56;
    margin-right: 6px;
}
.editor-dots i:nth-child(2) {
    background: #ffbd2e;
}
.editor-dots i:nth-child(3) {
    background: #27c93f;
}
.editor-inner :deep(.erag-editor) {
    border: 0;
    border-radius: 0 0 11px 11px;
}
.editor-inner :deep(.erag-editor:focus-within) {
    box-shadow: none;
}
.editor-inner :deep(.erag-menu),
.editor-inner :deep(.erag-mention-dropdown),
.editor-inner :deep(.erag-merge-tag-dropdown),
.editor-inner :deep(.erag-mention-hover-card) {
    z-index: 10;
}
.editor-inner :deep(.erag-menubar),
.editor-inner :deep(.erag-toolbar) {
    max-width: 100%;
    overflow-x: auto;
    flex-wrap: wrap;
    box-sizing: border-box;
}

/* Closing call to action */
.home-cta {
    margin: 1rem 2rem 4rem;
    padding: 3.5rem 1.5rem;
    border: 1px solid var(--vp-c-border);
    border-radius: 20px;
    background: radial-gradient(
        circle at 50% 0%,
        var(--vp-c-brand-soft) 0%,
        var(--vp-c-bg-soft) 70%
    );
    text-align: center;
}
.home-cta__title {
    margin: 0 0 0.75rem;
    font-size: 2rem;
    font-weight: 800;
    line-height: 1.2;
}
.home-cta__text {
    margin: 0 0 1.5rem;
    color: var(--vp-c-text-2);
    font-size: 1.1rem;
}
.home-cta__actions {
    justify-content: center;
    margin: 1.5rem 0 0;
}

@media (max-width: 1100px) {
    .hero-container {
        gap: 2.5rem;
    }
    .hero-title {
        font-size: 2.75rem;
    }
}

@media (max-width: 900px) {
    .hero-section {
        padding: 5.5rem 0 2rem;
    }
    .hero-container {
        grid-template-columns: minmax(0, 1fr);
        text-align: center;
    }
    .hero-actions {
        justify-content: center;
    }
    .hero-facts {
        margin-top: 2.5rem;
    }
    .home-cta {
        margin: 0 0 3rem;
        padding: 2.5rem 1rem;
    }
}

@media (max-width: 640px) {
    .hero-title {
        font-size: 2.1rem;
        line-height: 1.2;
    }
    .hero-subtitle {
        margin-bottom: 1.5rem;
        font-size: 1.05rem;
    }
    .btn {
        width: 100%;
        box-sizing: border-box;
        text-align: center;
    }
    .hero-facts {
        gap: 0.5rem 1.25rem;
    }
    .home-cta__title {
        font-size: 1.6rem;
    }
}

@media (prefers-reduced-motion: reduce) {
    .btn,
    .btn:hover {
        transition: none;
        transform: none;
    }
}
</style>
