<script setup lang="ts">
import { withBase } from 'vitepress';
import HomeSectionHeading from './HomeSectionHeading.vue';

interface FaqEntry {
    question: string;
    answer: string;
    link?: string;
    linkText?: string;
}

const entries: FaqEntry[] = [
    {
        question: 'Is it free for commercial projects?',
        answer: 'Yes. It is open source under the MIT License. There are no paid plans, API keys or locked features.',
    },
    {
        question: 'Is it built on TinyMCE, CKEditor or Quill?',
        answer: 'No. It has its own editing engine, written for Vue 3. Vue is the only package it needs.',
        link: '/introduction.html',
        linkText: 'Read the introduction',
    },
    {
        question: 'Can I use my own toolbar design?',
        answer: 'Yes, with headless mode. It hides the built-in interface and gives you typed commands and live button state for your own components. It arrives with the next release after 1.3.0.',
        link: '/headless.html',
        linkText: 'See headless mode',
    },
    {
        question: 'How do mentions and merge tags work?',
        answer: 'Type @ to search people, or {{ to pick a placeholder. The lists come from an array or from your own API, and the choice is saved in the HTML as a small chip.',
        link: '/mentions.html',
        linkText: 'Set up mentions',
    },
    {
        question: 'Can people upload images?',
        answer: 'Yes. They can pick a file, drop it on the upload card or paste it. You set the upload URL or your own upload function, and images can be resized by dragging a corner.',
        link: '/image-upload.html',
        linkText: 'Set up image uploads',
    },
    {
        question: 'Does it work with Laravel and Inertia?',
        answer: 'Yes. The guide covers saving content, uploading images and cleaning the HTML on your server.',
        link: '/laravel-integration.html',
        linkText: 'Open the Laravel guide',
    },
    {
        question: 'Is the HTML safe to show on my site?',
        answer: 'The editor removes scripts, unsafe links and unknown tags in the browser. People can skip the browser, so always clean the HTML on your server too.',
        link: '/security.html',
        linkText: 'Read about security',
    },
];
</script>

<template>
    <section id="faq" class="home-faq">
        <HomeSectionHeading title="Frequently asked questions" />

        <details
            v-for="(entry, index) in entries"
            :key="entry.question"
            class="home-faq__item"
            name="home-faq"
            :open="index === 0"
        >
            <summary class="home-faq__question">{{ entry.question }}</summary>
            <p class="home-faq__answer">
                {{ entry.answer }}
                <a v-if="entry.link" :href="withBase(entry.link)">{{
                    entry.linkText
                }}</a>
            </p>
        </details>
    </section>
</template>

<style scoped>
.home-faq {
    max-width: 820px;
    margin: 0 auto;
    padding: 4rem 2rem;
}

.home-faq__item {
    margin-bottom: 0.75rem;
    border: 1px solid var(--vp-c-border);
    border-radius: 12px;
    background: var(--vp-c-bg-soft);
}

.home-faq__item[open] {
    border-color: var(--vp-c-brand-1);
}

.home-faq__question {
    display: flex;
    gap: 1rem;
    align-items: center;
    justify-content: space-between;
    margin: 0;
    padding: 1rem 1.25rem;
    border-radius: 12px;
    color: var(--vp-c-text-1);
    font-weight: 600;
    line-height: 1.5;
    list-style: none;
    cursor: pointer;
}

.home-faq__question::-webkit-details-marker {
    display: none;
}

.home-faq__question::after {
    flex: 0 0 auto;
    color: var(--vp-c-brand-1);
    font-size: 1.25rem;
    line-height: 1;
    content: '+';
}

.home-faq__item[open] .home-faq__question::after {
    content: '−';
}

.home-faq__question:focus-visible {
    outline: 2px solid var(--vp-c-brand-1);
    outline-offset: 2px;
}

.home-faq__answer {
    margin: 0;
    padding: 0 1.25rem 1.1rem;
    color: var(--vp-c-text-2);
    font-size: 1rem;
    line-height: 1.7;
}

@media (max-width: 900px) {
    .home-faq {
        padding: 2.5rem 0;
    }
}
</style>
