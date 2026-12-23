<script setup lang="ts">
import { withBase } from 'vitepress';
import HomeEditorCode from './HomeEditorCode.vue';
import HomeSectionHeading from './HomeSectionHeading.vue';

interface EditorMode {
    title: string;
    text: string;
    points: string[];
    code: string;
    link: string;
    linkText: string;
    note?: string;
}

const modes: EditorMode[] = [
    {
        title: 'Ready-made editor',
        text: 'A complete editor from one component. Choose the buttons and menus you want.',
        points: [
            'Menubar, toolbar and status bar included',
            'Light and dark theme',
            'Change any color with CSS variables',
        ],
        code: `<Editor
    v-model="content"
    :init="{
        toolbar: 'bold italic | bullist numlist | link',
        menubar: false,
        height: 320,
    }"
/>`,
        link: '/usage.html',
        linkText: 'Read the usage guide',
    },
    {
        title: 'Headless editor',
        text: 'The same editor without its interface. Build the toolbar with your own components.',
        points: [
            'No frame, no padding, no toolbar to undo',
            'Typed commands and live button state',
            'Built-in dialogs when you want them',
        ],
        code: `<Editor v-model="content" :init="{ headless: true }">
    <template #controls="{ runCommand, isActive }">
        <MyButton
            :pressed="isActive('bold')"
            @mousedown.prevent
            @click="runCommand('bold')"
        />
    </template>
</Editor>`,
        link: '/headless.html',
        linkText: 'Read the headless guide',
        note: 'Coming after 1.3.0',
    },
];
</script>

<template>
    <section id="modes" class="home-modes">
        <HomeSectionHeading eyebrow="Two ways to use it" title="Use our interface, or bring your own">
            Start with the full editor in minutes. Go headless when the design
            has to be yours.
        </HomeSectionHeading>

        <div class="home-modes__grid">
            <article v-for="mode in modes" :key="mode.title" class="home-mode">
                <div class="home-mode__body">
                    <h3 class="home-mode__title">
                        {{ mode.title }}
                        <span v-if="mode.note" class="home-mode__note">{{
                            mode.note
                        }}</span>
                    </h3>
                    <p class="home-mode__text">{{ mode.text }}</p>
                    <ul class="home-mode__points">
                        <li
                            v-for="point in mode.points"
                            :key="point"
                            class="home-mode__point"
                        >
                            {{ point }}
                        </li>
                    </ul>
                </div>
                <div class="home-mode__code" tabindex="0">
                    <HomeEditorCode
                        :code="mode.code"
                        :label="`${mode.title} code example`"
                    />
                </div>
                <a class="home-mode__link" :href="withBase(mode.link)"
                    >{{ mode.linkText }} <span aria-hidden="true">→</span></a
                >
            </article>
        </div>
    </section>
</template>

<style scoped>
.home-modes {
    max-width: 1200px;
    margin: 0 auto;
    padding: 5rem 2rem 2rem;
}

.home-modes__grid {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: 1.5rem;
}

.home-mode {
    display: flex;
    flex-direction: column;
    padding: 1.75rem;
    border: 1px solid var(--vp-c-border);
    border-radius: 16px;
    background: var(--vp-c-bg-soft);
}

.home-mode__title {
    display: flex;
    flex-wrap: wrap;
    gap: 0.6rem;
    align-items: center;
    margin: 0 0 0.5rem;
    font-size: 1.35rem;
    font-weight: 700;
}

.home-mode__note {
    padding: 0.15rem 0.6rem;
    border-radius: 999px;
    color: var(--vp-c-brand-1);
    background: var(--vp-c-brand-soft);
    font-size: 0.75rem;
    font-weight: 600;
    letter-spacing: 0;
}

.home-mode__text {
    margin: 0 0 1rem;
    color: var(--vp-c-text-2);
    line-height: 1.6;
}

.home-mode__points {
    margin: 0 0 1.25rem;
    padding: 0;
    list-style: none;
}

.home-mode__point {
    position: relative;
    margin: 0.35rem 0;
    padding-left: 1.5rem;
    color: var(--vp-c-text-2);
    font-size: 0.95rem;
    line-height: 1.5;
}

.home-mode__point::before {
    position: absolute;
    left: 0;
    color: var(--vp-c-brand-1);
    font-weight: 700;
    content: '✓';
}

.home-mode__code {
    flex: 1 1 auto;
    overflow-x: auto;
    border: 1px solid #27272a;
    border-radius: 10px;
    background: #111113;
}

.home-mode__code:focus-visible {
    outline: 2px solid var(--vp-c-brand-1);
    outline-offset: 2px;
}

.home-mode__link {
    align-self: flex-start;
    margin-top: 1.25rem;
    font-weight: 600;
    text-decoration: none;
}

.home-mode__link:hover {
    text-decoration: underline;
}

@media (max-width: 900px) {
    .home-modes {
        padding: 3.5rem 0 1rem;
    }

    .home-modes__grid {
        grid-template-columns: minmax(0, 1fr);
    }

    .home-mode {
        padding: 1.25rem;
    }
}
</style>
