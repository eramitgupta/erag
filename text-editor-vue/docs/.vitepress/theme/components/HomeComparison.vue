<script setup lang="ts">
import HomeSectionHeading from './HomeSectionHeading.vue';

type SupportLevel = 'included' | 'partial' | 'paid' | 'missing';
type ComparisonCell = [level: SupportLevel, text: string];

interface ComparisonRow {
    feature: string;
    cells: ComparisonCell[];
}

const editors = [
    '@erag/text-editor-vue',
    'TinyMCE',
    'CKEditor',
    'Quill',
    'Tiptap',
];

const rows: ComparisonRow[] = [
    {
        feature: 'License',
        cells: [
            ['included', 'MIT'],
            ['partial', 'GPL or commercial'],
            ['partial', 'GPL or commercial'],
            ['included', 'BSD-3-Clause'],
            ['included', 'MIT'],
        ],
    },
    {
        feature: 'Setup in Vue 3',
        cells: [
            ['included', 'One package'],
            ['partial', 'Editor and Vue wrapper'],
            ['partial', 'Editor and Vue wrapper'],
            ['partial', 'Editor and community wrapper'],
            ['partial', 'Several packages'],
        ],
    },
    {
        feature: 'Ready-made toolbar and menus',
        cells: [
            ['included', 'Included'],
            ['included', 'Included'],
            ['included', 'Included'],
            ['partial', 'Toolbar only'],
            ['missing', 'Build your own'],
        ],
    },
    {
        feature: 'Mentions',
        cells: [
            ['included', 'Included'],
            ['paid', 'Paid'],
            ['included', 'Plugin'],
            ['partial', 'Third-party'],
            ['partial', 'Extension'],
        ],
    },
    {
        feature: 'Merge tags',
        cells: [
            ['included', 'Included'],
            ['paid', 'Paid'],
            ['paid', 'Paid'],
            ['missing', 'Build your own'],
            ['missing', 'Build your own'],
        ],
    },
    {
        feature: 'Template picker',
        cells: [
            ['included', 'Included'],
            ['paid', 'Paid'],
            ['paid', 'Paid'],
            ['missing', 'Build your own'],
            ['missing', 'Build your own'],
        ],
    },
    {
        feature: 'Tables',
        cells: [
            ['included', 'Included'],
            ['included', 'Plugin'],
            ['included', 'Plugin'],
            ['partial', 'Basic'],
            ['partial', 'Extension'],
        ],
    },
    {
        feature: 'Image resizing',
        cells: [
            ['included', 'Included'],
            ['included', 'Included'],
            ['included', 'Plugin'],
            ['partial', 'Third-party'],
            ['partial', 'Extension'],
        ],
    },
    {
        feature: 'HTML source view',
        cells: [
            ['included', 'Included'],
            ['included', 'Plugin'],
            ['included', 'Plugin'],
            ['missing', 'Build your own'],
            ['missing', 'Build your own'],
        ],
    },
];
</script>

<template>
    <section id="compare" class="home-compare">
        <HomeSectionHeading eyebrow="Compare" title="How it compares">
            A quick look at what you get in a Vue 3 project before you write or
            buy anything extra.
        </HomeSectionHeading>

        <div
            class="home-compare__scroll"
            role="region"
            aria-label="Editor comparison"
            tabindex="0"
        >
            <table class="home-compare__table">
                <thead>
                    <tr>
                        <th class="home-compare__feature" scope="col">
                            Feature
                        </th>
                        <th
                            v-for="(editor, index) in editors"
                            :key="editor"
                            class="home-compare__editor"
                            :class="{ 'home-compare__cell--own': index === 0 }"
                            scope="col"
                        >
                            {{ editor }}
                        </th>
                    </tr>
                </thead>
                <tbody>
                    <tr v-for="row in rows" :key="row.feature">
                        <th class="home-compare__feature" scope="row">
                            {{ row.feature }}
                        </th>
                        <td
                            v-for="([level, text], index) in row.cells"
                            :key="editors[index]"
                            class="home-compare__cell"
                            :class="[
                                `home-compare__cell--${level}`,
                                { 'home-compare__cell--own': index === 0 },
                            ]"
                        >
                            {{ text }}
                        </td>
                    </tr>
                </tbody>
            </table>
        </div>
        <p class="home-compare__note">
            Plans and plugins change. Check each editor's website before you
            decide.
        </p>
    </section>
</template>

<style scoped>
.home-compare {
    max-width: 1200px;
    margin: 0 auto;
    padding: 4rem 2rem;
    border-top: 1px solid var(--vp-c-divider);
}

.home-compare__scroll {
    overflow-x: auto;
    border: 1px solid var(--vp-c-border);
    border-radius: 12px;
}

.home-compare__scroll:focus-visible {
    outline: 2px solid var(--vp-c-brand-1);
    outline-offset: 2px;
}

.home-compare__table {
    min-width: 860px;
    margin: 0;
    border: 0;
    border-radius: 0;
}

.home-compare__feature,
.home-compare__editor,
.home-compare__cell {
    padding: 0.8rem 1rem;
    border: 0;
    border-top: 1px solid var(--vp-c-divider);
    font-size: 0.9rem;
    line-height: 1.4;
    text-align: left;
}

thead .home-compare__feature,
thead .home-compare__editor {
    border-top: 0;
    color: var(--vp-c-text-1);
    font-weight: 700;
}

.home-compare__feature {
    color: var(--vp-c-text-1);
    background: transparent;
    font-weight: 600;
}

.home-compare__cell {
    color: var(--vp-c-text-2);
}

.home-compare__cell::before {
    display: inline-block;
    width: 1.25rem;
    font-weight: 700;
}

.home-compare__cell--included::before {
    color: #059669;
    content: '✓';
}

.home-compare__cell--partial::before {
    color: #b45309;
    content: '~';
}

.home-compare__cell--paid::before {
    color: #7c3aed;
    content: '$';
}

.home-compare__cell--missing::before {
    color: #dc2626;
    content: '×';
}

.dark .home-compare__cell--included::before {
    color: #34d399;
}

.dark .home-compare__cell--partial::before {
    color: #fbbf24;
}

.dark .home-compare__cell--paid::before {
    color: #a78bfa;
}

.dark .home-compare__cell--missing::before {
    color: #f87171;
}

.home-compare__table .home-compare__cell--own {
    color: var(--vp-c-brand-1);
    background: var(--vp-c-brand-soft);
    font-weight: 600;
}

.home-compare__note {
    margin: 1rem 0 0;
    color: var(--vp-c-text-3);
    font-size: 0.85rem;
    text-align: center;
}

@media (max-width: 900px) {
    .home-compare {
        padding: 2.5rem 0;
    }
}
</style>
