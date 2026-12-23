<script setup lang="ts">
import { withBase } from 'vitepress';
import HomeSectionHeading from './HomeSectionHeading.vue';

interface HomeFeature {
    title: string;
    text: string;
    link: string;
    /** SVG path data for a 24x24 outline icon. */
    icon: string;
}

interface FeatureGroup {
    title: string;
    text: string;
    features: HomeFeature[];
}

const groups: FeatureGroup[] = [
    {
        title: 'Write',
        text: 'Everything people expect from an editor, already built in.',
        features: [
            {
                title: 'Text formatting',
                text: 'Headings, fonts, colors, alignment, lists and checklists.',
                link: '/text-formatting.html',
                icon: 'M4 7V4h16v3M9 20h6M12 4v16',
            },
            {
                title: 'Tables',
                text: 'Add rows and columns, merge and split cells, edit borders and headers.',
                link: '/table-editor.html',
                icon: 'M5 3h14a2 2 0 0 1 2 2v14a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2zM3 9h18M3 15h18M9 9v12M15 9v12',
            },
            {
                title: 'Images',
                text: 'Pick or paste an image, upload it to your server and drag to resize.',
                link: '/image-upload.html',
                icon: 'M5 3h14a2 2 0 0 1 2 2v14a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2zM11 9a2 2 0 1 1-4 0 2 2 0 0 1 4 0zM21 15l-3.1-3.1a2 2 0 0 0-2.8 0L6 21',
            },
            {
                title: 'Links and media',
                text: 'Links, anchors, video, audio and embeds, with unsafe URLs blocked.',
                link: '/media-and-embeds.html',
                icon: 'M10 13a5 5 0 0 0 7.5.5l3-3a5 5 0 0 0-7-7l-1.8 1.7M14 11a5 5 0 0 0-7.5-.5l-3 3a5 5 0 0 0 7 7l1.8-1.7',
            },
            {
                title: 'Find and replace',
                text: 'Search the text, match case or whole words, and undo it all in one step.',
                link: '/find-and-replace.html',
                icon: 'M19 11a8 8 0 1 1-16 0 8 8 0 0 1 16 0zM21 21l-4.3-4.3',
            },
            {
                title: 'Preview, print and fullscreen',
                text: 'Check the result, print only the content, or write without distractions.',
                link: '/code-and-preview.html',
                icon: 'M8 3H5a2 2 0 0 0-2 2v3M21 8V5a2 2 0 0 0-2-2h-3M3 16v3a2 2 0 0 0 2 2h3M16 21h3a2 2 0 0 0 2-2v-3',
            },
        ],
    },
    {
        title: 'Personalize',
        text: 'Connect the text to the people and data in your app.',
        features: [
            {
                title: 'Mentions',
                text: 'Type @ to search people from a list or your own API.',
                link: '/mentions.html',
                icon: 'M16 12a4 4 0 1 1-8 0 4 4 0 0 1 8 0zM16 8v5a3 3 0 0 0 6 0v-1a10 10 0 1 0-4 8',
            },
            {
                title: 'Merge tags',
                text: 'Type {{ to insert placeholders, such as a client name.',
                link: '/merge-tags.html',
                icon: 'M8 3H7a2 2 0 0 0-2 2v5a2 2 0 0 1-2 2 2 2 0 0 1 2 2v5c0 1.1.9 2 2 2h1M16 21h1a2 2 0 0 0 2-2v-5c0-1.1.9-2 2-2a2 2 0 0 1-2-2V5a2 2 0 0 0-2-2h-1',
            },
            {
                title: 'Templates',
                text: 'Let people insert ready-made content from a searchable list.',
                link: '/templates.html',
                icon: 'M4 3h16a1 1 0 0 1 1 1v5a1 1 0 0 1-1 1H4a1 1 0 0 1-1-1V4a1 1 0 0 1 1-1zM4 14h7a1 1 0 0 1 1 1v5a1 1 0 0 1-1 1H4a1 1 0 0 1-1-1v-5a1 1 0 0 1 1-1zM17 14h3a1 1 0 0 1 1 1v5a1 1 0 0 1-1 1h-3a1 1 0 0 1-1-1v-5a1 1 0 0 1 1-1z',
            },
        ],
    },
    {
        title: 'Build',
        text: 'Made for Vue developers, from the first import to production.',
        features: [
            {
                title: 'TypeScript',
                text: 'Typed props, events, slots, methods and options.',
                link: '/types.html',
                icon: 'M14 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V8zM14 2v6h6M9 13h6M9 17h6',
            },
            {
                title: 'Safe HTML',
                text: 'Scripts, unsafe links and unknown tags are removed in the browser.',
                link: '/security.html',
                icon: 'M12 22s8-4 8-10V5l-8-3-8 3v7c0 6 8 10 8 10M9 12l2 2 4-4',
            },
            {
                title: 'Your colors',
                text: 'Light and dark themes, with 60+ CSS variables to change.',
                link: '/css-customization.html',
                icon: 'M12 2.7l5.7 5.7a8 8 0 1 1-11.4 0zM12 2.7V22',
            },
            {
                title: 'HTML source',
                text: 'View and edit the HTML in a dialog, or make it view only.',
                link: '/code-and-preview.html',
                icon: 'M18 16l4-4-4-4M6 8l-4 4 4 4M14.5 4l-5 16',
            },
            {
                title: 'Keyboard friendly',
                text: 'Familiar shortcuts, labelled controls and clear focus styles.',
                link: '/editing-experience.html',
                icon: 'M4 4h16a2 2 0 0 1 2 2v12a2 2 0 0 1-2 2H4a2 2 0 0 1-2-2V6a2 2 0 0 1 2-2zM6 8h.01M10 8h.01M14 8h.01M18 8h.01M8 12h.01M12 12h.01M16 12h.01M7 16h10',
            },
            {
                title: 'Laravel and Inertia',
                text: 'A full guide for saving content, uploading images and cleaning HTML.',
                link: '/laravel-integration.html',
                icon: 'M12 2l9 5v10l-9 5-9-5V7zM12 12l9-5M12 12v10M12 12L3 7',
            },
        ],
    },
];
</script>

<template>
    <section id="features" class="home-features">
        <HomeSectionHeading eyebrow="Features" title="Everything you need to write">
            No add-ons to buy and no extra packages to install. Pick a card to
            read its guide.
        </HomeSectionHeading>

        <div
            v-for="group in groups"
            :key="group.title"
            class="home-features__group"
        >
            <div class="home-features__intro">
                <h3 class="home-features__group-title">{{ group.title }}</h3>
                <p class="home-features__group-text">{{ group.text }}</p>
            </div>
            <div class="home-features__grid">
                <a
                    v-for="feature in group.features"
                    :key="feature.title"
                    class="home-feature"
                    :href="withBase(feature.link)"
                >
                    <svg
                        class="home-feature__icon"
                        viewBox="0 0 24 24"
                        aria-hidden="true"
                    >
                        <path :d="feature.icon" />
                    </svg>
                    <span class="home-feature__title">{{ feature.title }}</span>
                    <span class="home-feature__text">{{ feature.text }}</span>
                </a>
            </div>
        </div>
    </section>
</template>

<style scoped>
.home-features {
    max-width: 1200px;
    margin: 0 auto;
    padding: 5rem 2rem 4rem;
}

.home-features__group {
    display: grid;
    grid-template-columns: 220px minmax(0, 1fr);
    gap: 2rem;
    padding: 2rem 0;
    border-top: 1px solid var(--vp-c-divider);
}

.home-features__group-title {
    margin: 0 0 0.5rem;
    font-size: 1.5rem;
    font-weight: 700;
}

.home-features__group-text {
    margin: 0;
    color: var(--vp-c-text-2);
    font-size: 1rem;
    line-height: 1.6;
}

.home-features__grid {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(240px, 1fr));
    gap: 1rem;
}

.home-feature {
    display: flex;
    flex-direction: column;
    padding: 1.25rem;
    border: 1px solid var(--vp-c-border);
    border-radius: 12px;
    background: var(--vp-c-bg-soft);
    text-decoration: none;
    transition:
        border-color 0.2s ease,
        transform 0.2s ease;
}

.home-feature:hover {
    border-color: var(--vp-c-brand-1);
    transform: translateY(-2px);
}

.home-feature:focus-visible {
    outline: 2px solid var(--vp-c-brand-1);
    outline-offset: 2px;
}

.home-feature__icon {
    width: 22px;
    height: 22px;
    margin-bottom: 0.9rem;
    fill: none;
    stroke: var(--vp-c-brand-1);
    stroke-width: 2;
    stroke-linecap: round;
    stroke-linejoin: round;
}

.home-feature__title {
    margin-bottom: 0.35rem;
    color: var(--vp-c-text-1);
    font-size: 1.05rem;
    font-weight: 700;
    line-height: 1.4;
}

.home-feature__text {
    color: var(--vp-c-text-2);
    font-size: 0.92rem;
    font-weight: 400;
    line-height: 1.55;
}

@media (max-width: 900px) {
    .home-features {
        padding: 3.5rem 0 2.5rem;
    }

    .home-features__group {
        grid-template-columns: minmax(0, 1fr);
        gap: 1.25rem;
    }
}

@media (prefers-reduced-motion: reduce) {
    .home-feature,
    .home-feature:hover {
        transition: none;
        transform: none;
    }
}
</style>
