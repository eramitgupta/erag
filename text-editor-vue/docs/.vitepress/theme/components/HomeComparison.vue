<script setup lang="ts">
import HomeSectionHeading from './HomeSectionHeading.vue';

type SupportLevel = 'included' | 'partial' | 'paid' | 'missing';
type ComparisonCell = [level: SupportLevel, text: string];

interface ComparisonRow {
    feature: string;
    cells: ComparisonCell[];
}

interface ComparisonGroup {
    title: string;
    rows: ComparisonRow[];
}

const editors = [
    '@erag/text-editor-vue',
    'TinyMCE',
    'CKEditor',
    'Quill',
    'Tiptap',
];

const groups: ComparisonGroup[] = [
    {
        title: 'Setup',
        rows: [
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
                feature: 'Packages for Vue 3',
                cells: [
                    ['included', 'One'],
                    ['partial', 'Editor and Vue wrapper'],
                    ['partial', 'Editor and Vue wrapper'],
                    ['partial', 'Editor and wrapper'],
                    ['partial', 'Several'],
                ],
            },
            {
                feature: 'Vue 3 component',
                cells: [
                    ['included', 'Built for Vue 3'],
                    ['included', 'Official wrapper'],
                    ['included', 'Official wrapper'],
                    ['partial', 'Community wrapper'],
                    ['included', 'Official package'],
                ],
            },
            {
                feature: 'TypeScript types',
                cells: [
                    ['included', 'Included'],
                    ['included', 'Included'],
                    ['included', 'Included'],
                    ['included', 'Included'],
                    ['included', 'Included'],
                ],
            },
            {
                feature: 'Colors and themes',
                cells: [
                    ['included', '60+ CSS variables'],
                    ['included', 'Skins'],
                    ['included', 'CSS variables'],
                    ['included', 'Theme CSS'],
                    ['included', 'Your own CSS'],
                ],
            },
            {
                feature: 'Build your own interface',
                cells: [
                    ['included', 'Headless mode'],
                    ['partial', 'Through its API'],
                    ['included', 'Supported'],
                    ['included', 'Supported'],
                    ['included', 'Always'],
                ],
            },
            {
                feature: 'Right-to-left text',
                cells: [
                    ['included', 'Included'],
                    ['included', 'Plugin'],
                    ['included', 'Included'],
                    ['included', 'Included'],
                    ['included', 'Included'],
                ],
            },
            {
                feature: 'Laravel guide',
                cells: [
                    ['included', 'Laravel and Inertia'],
                    ['included', 'Laravel'],
                    ['included', 'Laravel'],
                    ['missing', 'Not in its docs'],
                    ['included', 'Laravel Livewire'],
                ],
            },
        ],
    },
    {
        title: 'Interface',
        rows: [
            {
                feature: 'Toolbar',
                cells: [
                    ['included', 'Included'],
                    ['included', 'Included'],
                    ['included', 'Included'],
                    ['included', 'Included'],
                    ['missing', 'Build your own'],
                ],
            },
            {
                feature: 'Menubar',
                cells: [
                    ['included', 'Included'],
                    ['included', 'Included'],
                    ['included', 'Included'],
                    ['missing', 'Build your own'],
                    ['missing', 'Build your own'],
                ],
            },
            {
                feature: 'Toolbar fits narrow screens',
                cells: [
                    ['included', 'Included'],
                    ['included', 'Included'],
                    ['included', 'Included'],
                    ['missing', 'Build your own'],
                    ['missing', 'Build your own'],
                ],
            },
            {
                feature: 'Status bar',
                cells: [
                    ['included', 'Included'],
                    ['included', 'Included'],
                    ['missing', 'Build your own'],
                    ['missing', 'Build your own'],
                    ['missing', 'Build your own'],
                ],
            },
            {
                feature: 'Word and character count',
                cells: [
                    ['included', 'Included'],
                    ['included', 'Plugin'],
                    ['included', 'Plugin'],
                    ['missing', 'Build your own'],
                    ['included', 'Extension'],
                ],
            },
            {
                feature: 'Fullscreen',
                cells: [
                    ['included', 'Included'],
                    ['included', 'Plugin'],
                    ['included', 'Plugin'],
                    ['missing', 'Build your own'],
                    ['missing', 'Build your own'],
                ],
            },
            {
                feature: 'Preview',
                cells: [
                    ['included', 'Included'],
                    ['included', 'Plugin'],
                    ['missing', 'Build your own'],
                    ['missing', 'Build your own'],
                    ['missing', 'Build your own'],
                ],
            },
            {
                feature: 'Print',
                cells: [
                    ['included', 'Included'],
                    ['included', 'Included'],
                    ['missing', 'Build your own'],
                    ['missing', 'Build your own'],
                    ['missing', 'Build your own'],
                ],
            },
        ],
    },
    {
        title: 'Writing',
        rows: [
            {
                feature: 'Find and replace',
                cells: [
                    ['included', 'Included'],
                    ['included', 'Plugin'],
                    ['included', 'Plugin'],
                    ['missing', 'Build your own'],
                    ['included', 'Extension'],
                ],
            },
            {
                feature: 'Checklists',
                cells: [
                    ['included', 'Included'],
                    ['paid', 'Paid'],
                    ['included', 'Plugin'],
                    ['included', 'Included'],
                    ['included', 'Extension'],
                ],
            },
            {
                feature: 'Change case',
                cells: [
                    ['included', 'Included'],
                    ['paid', 'Paid'],
                    ['paid', 'Paid'],
                    ['missing', 'Build your own'],
                    ['missing', 'Build your own'],
                ],
            },
            {
                feature: 'Line height',
                cells: [
                    ['included', 'Included'],
                    ['included', 'Included'],
                    ['paid', 'Paid'],
                    ['missing', 'Build your own'],
                    ['included', 'Extension'],
                ],
            },
            {
                feature: 'Emoji',
                cells: [
                    ['included', 'Included'],
                    ['included', 'Plugin'],
                    ['included', 'Plugin'],
                    ['missing', 'Build your own'],
                    ['included', 'Extension'],
                ],
            },
            {
                feature: 'Special characters',
                cells: [
                    ['included', 'Included'],
                    ['included', 'Plugin'],
                    ['included', 'Plugin'],
                    ['missing', 'Build your own'],
                    ['missing', 'Build your own'],
                ],
            },
            {
                feature: 'Anchors',
                cells: [
                    ['included', 'Included'],
                    ['included', 'Plugin'],
                    ['included', 'Plugin'],
                    ['missing', 'Build your own'],
                    ['missing', 'Build your own'],
                ],
            },
            {
                feature: 'Date and time',
                cells: [
                    ['included', 'Included'],
                    ['included', 'Plugin'],
                    ['missing', 'Build your own'],
                    ['missing', 'Build your own'],
                    ['missing', 'Build your own'],
                ],
            },
        ],
    },
    {
        title: 'Tables and media',
        rows: [
            {
                feature: 'Tables',
                cells: [
                    ['included', 'Included'],
                    ['included', 'Plugin'],
                    ['included', 'Plugin'],
                    ['partial', 'Basic'],
                    ['included', 'Extension'],
                ],
            },
            {
                feature: 'Merge and split cells',
                cells: [
                    ['included', 'Included'],
                    ['included', 'Plugin'],
                    ['included', 'Plugin'],
                    ['missing', 'Build your own'],
                    ['included', 'Extension'],
                ],
            },
            {
                feature: 'Table and cell properties',
                cells: [
                    ['included', 'Included'],
                    ['included', 'Plugin'],
                    ['included', 'Plugin'],
                    ['missing', 'Build your own'],
                    ['missing', 'Build your own'],
                ],
            },
            {
                feature: 'Image upload to your server',
                cells: [
                    ['included', 'Included'],
                    ['included', 'Included'],
                    ['included', 'Plugin'],
                    ['missing', 'Build your own'],
                    ['partial', 'Extension and own code'],
                ],
            },
            {
                feature: 'Drag and drop images',
                cells: [
                    ['partial', 'On the upload card'],
                    ['included', 'Included'],
                    ['included', 'Plugin'],
                    ['partial', 'Saved as Base64'],
                    ['included', 'Extension'],
                ],
            },
            {
                feature: 'Image resizing',
                cells: [
                    ['included', 'Included'],
                    ['included', 'Included'],
                    ['included', 'Plugin'],
                    ['partial', 'Third-party'],
                    ['included', 'Extension'],
                ],
            },
            {
                feature: 'Delete images on your server',
                cells: [
                    ['included', 'Included'],
                    ['missing', 'Build your own'],
                    ['missing', 'Build your own'],
                    ['missing', 'Build your own'],
                    ['missing', 'Build your own'],
                ],
            },
            {
                feature: 'Video and audio',
                cells: [
                    ['included', 'Included'],
                    ['included', 'Plugin'],
                    ['partial', 'Embeds'],
                    ['partial', 'Video embeds'],
                    ['partial', 'Extensions'],
                ],
            },
        ],
    },
    {
        title: 'Personal content',
        rows: [
            {
                feature: 'Mentions',
                cells: [
                    ['included', 'Included'],
                    ['paid', 'Paid'],
                    ['included', 'Plugin'],
                    ['partial', 'Third-party'],
                    ['included', 'Extension'],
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
        ],
    },
    {
        title: 'HTML',
        rows: [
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
            {
                feature: 'Removes unsafe HTML',
                cells: [
                    ['included', 'Included'],
                    ['included', 'Included'],
                    ['included', 'By its features'],
                    ['included', 'By its formats'],
                    ['included', 'By its schema'],
                ],
            },
        ],
    },
];
</script>

<template>
    <section id="compare" class="home-compare">
        <HomeSectionHeading eyebrow="Compare" title="How it compares">
            Feature by feature: what is included, what is a free add-on, and
            what you have to buy or build.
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
                <tbody v-for="group in groups" :key="group.title">
                    <tr>
                        <th
                            class="home-compare__group"
                            :colspan="editors.length + 1"
                            scope="colgroup"
                        >
                            {{ group.title }}
                        </th>
                    </tr>
                    <tr v-for="row in group.rows" :key="row.feature">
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
            ✓ included or a free add-on · ~ partly, or extra work · $ paid ·
            × not included. Checked in December 2026 with TinyMCE 8, CKEditor 5,
            Quill 2 and Tiptap 3. Plans change, so check each editor's website
            before you decide.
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

.home-compare__group {
    padding: 0.9rem 1rem 0.6rem;
    border: 0;
    border-top: 1px solid var(--vp-c-divider);
    color: var(--vp-c-brand-1);
    background: var(--vp-c-bg-soft);
    font-size: 0.8rem;
    font-weight: 700;
    letter-spacing: 0.06em;
    text-align: left;
    text-transform: uppercase;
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
