<script setup lang="ts">
import HomeSectionHeading from './HomeSectionHeading.vue';

interface Highlight {
    value: string;
    label: string;
    text: string;
}

interface EditorSize {
    name: string;
    kilobytes: number;
    isOurs?: boolean;
}

const highlights: Highlight[] = [
    {
        value: '73 KB',
        label: 'Everything included',
        text: 'JavaScript and CSS together, minified and gzipped.',
    },
    {
        value: '0',
        label: 'Extra packages',
        text: 'Vue is all it needs, so there is less to update.',
    },
    {
        value: '1',
        label: 'Component to add',
        text: 'Menus, tables, images and dialogs are already inside.',
    },
];

const sizes: EditorSize[] = [
    { name: 'Quill', kilobytes: 63 },
    { name: '@erag/text-editor-vue', kilobytes: 73, isOurs: true },
    { name: 'Tiptap', kilobytes: 210 },
    { name: 'CKEditor', kilobytes: 359 },
    { name: 'TinyMCE', kilobytes: 516 },
];
const largestSize = Math.max(...sizes.map((size) => size.kilobytes));

function barWidth(kilobytes: number): string {
    return `${(kilobytes / largestSize) * 100}%`;
}
</script>

<template>
    <section id="lightweight" class="home-light">
        <HomeSectionHeading
            eyebrow="Lightweight"
            title="A full editor in 73 KB"
        >
            Your pages stay fast. The toolbar, menus, tables, images, mentions
            and every dialog fit in one small download.
        </HomeSectionHeading>

        <div class="home-light__grid">
            <ul class="home-light__highlights">
                <li
                    v-for="highlight in highlights"
                    :key="highlight.label"
                    class="home-light__highlight"
                >
                    <span class="home-light__value">{{ highlight.value }}</span>
                    <span class="home-light__detail">
                        <strong class="home-light__label">{{
                            highlight.label
                        }}</strong>
                        {{ highlight.text }}
                    </span>
                </li>
            </ul>

            <div class="home-light__chart">
                <h3 class="home-light__chart-title">
                    Download size, minified and gzipped
                </h3>
                <ul class="home-light__sizes">
                    <li
                        v-for="size in sizes"
                        :key="size.name"
                        class="home-light__size"
                        :class="{ 'home-light__size--ours': size.isOurs }"
                    >
                        <span class="home-light__name">{{ size.name }}</span>
                        <span class="home-light__kilobytes"
                            >{{ size.kilobytes }} KB</span
                        >
                        <span class="home-light__track" aria-hidden="true">
                            <span
                                class="home-light__bar"
                                :style="{ width: barWidth(size.kilobytes) }"
                            ></span>
                        </span>
                    </li>
                </ul>
                <p class="home-light__note">
                    Measured in December 2026, without Vue itself: version 1.4.0
                    against Quill 2.0, Tiptap 3.35, CKEditor 49.3 and TinyMCE
                    8.12. Tiptap, CKEditor and TinyMCE have similar tools turned
                    on. Quill has fewer built-in tools, and Tiptap leaves the
                    interface to you.
                </p>
            </div>
        </div>
    </section>
</template>

<style scoped>
.home-light {
    max-width: 1200px;
    margin: 0 auto;
    padding: 5rem 2rem 2rem;
}

.home-light__grid {
    display: grid;
    grid-template-columns: minmax(0, 2fr) minmax(0, 3fr);
    gap: 1.5rem;
}

.home-light .home-light__highlights,
.home-light .home-light__sizes {
    margin: 0;
    padding: 0;
    list-style: none;
}

.home-light .home-light__highlights {
    display: grid;
    gap: 1rem;
}

.home-light .home-light__highlight {
    display: flex;
    gap: 1.25rem;
    align-items: center;
    margin: 0;
    padding: 1.25rem 1.5rem;
    border: 1px solid var(--vp-c-border);
    border-radius: 16px;
    background: var(--vp-c-bg-soft);
}

.home-light__value {
    flex: 0 0 6.5rem;
    color: var(--vp-c-brand-1);
    font-size: 2rem;
    font-weight: 800;
    line-height: 1.1;
    letter-spacing: -0.02em;
}

.home-light__detail {
    color: var(--vp-c-text-2);
    font-size: 0.95rem;
    line-height: 1.5;
}

.home-light__label {
    display: block;
    color: var(--vp-c-text-1);
    font-size: 1.05rem;
}

.home-light__chart {
    padding: 1.75rem;
    border: 1px solid var(--vp-c-border);
    border-radius: 16px;
    background: var(--vp-c-bg-soft);
}

.home-light .home-light__chart-title {
    margin: 0 0 1.25rem;
    font-size: 1.1rem;
    font-weight: 700;
}

.home-light .home-light__size {
    display: grid;
    grid-template-columns: minmax(0, 1fr) auto;
    gap: 0.35rem 1rem;
    margin: 0 0 1rem;
    color: var(--vp-c-text-2);
    font-size: 0.95rem;
    line-height: 1.4;
}

.home-light .home-light__size--ours {
    color: var(--vp-c-text-1);
    font-weight: 700;
}

.home-light__kilobytes {
    font-variant-numeric: tabular-nums;
}

.home-light__track {
    grid-column: 1 / -1;
    height: 10px;
}

.home-light__bar {
    display: block;
    height: 100%;
    border-radius: 0 4px 4px 0;
    background: var(--vp-c-text-3);
}

.home-light__size--ours .home-light__bar {
    background: var(--vp-c-brand-1);
}

.home-light .home-light__note {
    margin: 1.25rem 0 0;
    color: var(--vp-c-text-2);
    font-size: 0.85rem;
    line-height: 1.6;
}

@media (max-width: 900px) {
    .home-light {
        padding: 3.5rem 0 1rem;
    }

    .home-light__grid {
        grid-template-columns: minmax(0, 1fr);
    }

    .home-light__chart {
        padding: 1.25rem;
    }
}
</style>
