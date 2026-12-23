<script setup lang="ts">
import { withBase } from 'vitepress';
import HomeSectionHeading from './HomeSectionHeading.vue';

interface Reason {
    title: string;
    text: string;
}

const reasons: Reason[] = [
    {
        title: 'Ready in minutes',
        text: 'Install one package, import one stylesheet and add one component.',
    },
    {
        title: 'Nothing else to install',
        text: 'Vue is all it needs, so there is less to update and maintain.',
    },
    {
        title: 'Every tool is free',
        text: 'Tables, images, mentions, merge tags and templates are included under the MIT license.',
    },
    {
        title: 'Fits your design',
        text: 'Change colors and spacing with CSS variables, or go headless and build your own toolbar.',
    },
    {
        title: 'Clean HTML to save',
        text: 'Your app gets plain HTML through v-model, with unsafe code removed.',
    },
    {
        title: 'Made for Vue 3',
        text: 'Typed props, events, slots and methods, plus a guide for Laravel and Inertia.',
    },
];
</script>

<template>
    <section id="why-use-it" class="home-why">
        <HomeSectionHeading
            eyebrow="Why use it"
            title="Lightweight, and still a full editor"
        >
            Text Editor Vue lets people write and format content inside your
            Vue 3 app, the way they do in a word processor.
        </HomeSectionHeading>

        <div class="home-why__grid">
            <div class="home-why__size">
                <span class="home-why__value">73 KB</span>
                <p class="home-why__size-text">
                    The whole editor, minified and gzipped. Menus, toolbar,
                    tables, images and every dialog are already inside.
                </p>
                <a class="home-why__link" :href="withBase('/introduction.html')"
                    >Read the introduction
                    <span aria-hidden="true">→</span></a
                >
            </div>

            <ul class="home-why__reasons">
                <li
                    v-for="reason in reasons"
                    :key="reason.title"
                    class="home-why__reason"
                >
                    <h3 class="home-why__title">{{ reason.title }}</h3>
                    <p class="home-why__text">{{ reason.text }}</p>
                </li>
            </ul>
        </div>
    </section>
</template>

<style scoped>
.home-why {
    max-width: 1200px;
    margin: 0 auto;
    padding: 5rem 2rem 2rem;
}

.home-why__grid {
    display: grid;
    grid-template-columns: minmax(0, 1fr) minmax(0, 2fr);
    gap: 1.5rem;
}

.home-why__size {
    display: flex;
    flex-direction: column;
    justify-content: center;
    padding: 2rem;
    border: 1px solid var(--vp-c-brand-1);
    border-radius: 16px;
    background: var(--vp-c-brand-soft);
}

.home-why__value {
    color: var(--vp-c-brand-1);
    font-size: 4rem;
    font-weight: 800;
    line-height: 1;
    letter-spacing: -0.03em;
}

.home-why .home-why__size-text {
    margin: 1rem 0 1.25rem;
    color: var(--vp-c-text-1);
    line-height: 1.6;
}

.home-why__link {
    align-self: flex-start;
    font-weight: 600;
    text-decoration: none;
}

.home-why__link:hover {
    text-decoration: underline;
}

.home-why .home-why__reasons {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: 1rem;
    margin: 0;
    padding: 0;
    list-style: none;
}

.home-why .home-why__reason {
    margin: 0;
    padding: 1.25rem 1.5rem;
    border: 1px solid var(--vp-c-border);
    border-radius: 16px;
    background: var(--vp-c-bg-soft);
}

.home-why .home-why__title {
    margin: 0 0 0.35rem;
    font-size: 1.05rem;
    font-weight: 700;
    line-height: 1.4;
}

.home-why .home-why__text {
    margin: 0;
    color: var(--vp-c-text-2);
    font-size: 0.95rem;
    line-height: 1.55;
}

@media (max-width: 900px) {
    .home-why {
        padding: 3.5rem 0 1rem;
    }

    .home-why__grid {
        grid-template-columns: minmax(0, 1fr);
    }
}

@media (max-width: 640px) {
    .home-why .home-why__reasons {
        grid-template-columns: minmax(0, 1fr);
    }

    .home-why__value {
        font-size: 3rem;
    }
}
</style>
