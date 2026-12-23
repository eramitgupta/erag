<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref, useId, useSlots } from 'vue';
import {
    onBackendChange,
    onFrameworkChange,
    preferredBackend,
    preferredFramework,
    setPreferredBackend,
    setPreferredFramework,
} from '../framework-tabs';

/**
 * Tabs for Markdown content (tables, lists, text), one slot per tab:
 *
 *   <StackTabs choice="backend">
 *   <template #php>…</template>
 *   <template #rust>…</template>
 *   </StackTabs>
 *
 * The picked tab is the same choice as the code groups' "Laravel (PHP)" /
 * "Laravel Rust" (or Vue / React / Svelte) tabs, so they all switch together
 * and the choice is remembered. Every panel is in the HTML; only the picked
 * one is shown.
 */
const props = defineProps<{ choice: 'backend' | 'framework' }>();

const ALL = {
    backend: [
        { value: 'php', label: 'Laravel (PHP)' },
        { value: 'rust', label: 'Laravel Rust' },
    ],
    framework: [
        { value: 'vue', label: 'Vue' },
        { value: 'react', label: 'React' },
        { value: 'svelte', label: 'Svelte' },
    ],
} as const;

const slots = useSlots();
const tabs = computed(() => ALL[props.choice].filter((tab) => slots[tab.value]));
const selected = ref<string>(tabs.value[0]?.value ?? '');
const id = useId();

function show(value: string | null): void {
    if (value && tabs.value.some((tab) => tab.value === value)) {
        selected.value = value;
    }
}

function pick(value: string): void {
    selected.value = value;

    if (props.choice === 'backend') {
        setPreferredBackend(value as 'php' | 'rust');
    } else {
        setPreferredFramework(value as 'vue' | 'react' | 'svelte');
    }
}

function move(event: KeyboardEvent, index: number): void {
    const step = event.key === 'ArrowRight' ? 1 : event.key === 'ArrowLeft' ? -1 : 0;

    if (!step) {
        return;
    }

    const next = tabs.value[(index + step + tabs.value.length) % tabs.value.length];
    pick(next.value);
    (event.currentTarget as HTMLElement).parentElement?.querySelector<HTMLElement>(`#${id}-tab-${next.value}`)?.focus();
}

let stop: (() => void) | undefined;

onMounted(() => {
    if (props.choice === 'backend') {
        show(preferredBackend());
        stop = onBackendChange(show);
    } else {
        show(preferredFramework());
        stop = onFrameworkChange(show);
    }
});

onBeforeUnmount(() => stop?.());
</script>

<template>
    <div class="stack-tabs">
        <div class="stack-tabs-bar" role="tablist">
            <button
                v-for="(tab, index) in tabs"
                :id="`${id}-tab-${tab.value}`"
                :key="tab.value"
                type="button"
                role="tab"
                class="demo-framework-tab"
                :data-backend="props.choice === 'backend' ? tab.value : undefined"
                :data-framework="props.choice === 'framework' ? tab.value : undefined"
                :aria-selected="tab.value === selected"
                :aria-controls="`${id}-panel-${tab.value}`"
                :tabindex="tab.value === selected ? 0 : -1"
                @click="pick(tab.value)"
                @keydown="move($event, index)"
            >
                {{ tab.label }}
            </button>
        </div>
        <div
            v-for="tab in tabs"
            v-show="tab.value === selected"
            :id="`${id}-panel-${tab.value}`"
            :key="tab.value"
            class="stack-tabs-panel"
            role="tabpanel"
            :aria-labelledby="`${id}-tab-${tab.value}`"
        >
            <slot :name="tab.value" />
        </div>
    </div>
</template>

<style scoped>
.stack-tabs {
    margin: 16px 0;
    border: 1px solid var(--vp-c-divider);
    border-radius: 8px;
}

.stack-tabs-bar {
    display: flex;
    padding: 0 12px;
    overflow-x: auto;
    border-radius: 8px 8px 0 0;
    background-color: var(--vp-code-tab-bg);
    box-shadow: inset 0 -1px var(--vp-code-tab-divider);
}

.stack-tabs-bar button {
    position: relative;
    display: inline-flex;
    align-items: center;
    padding: 0 12px;
    color: var(--vp-code-tab-text-color);
    font-size: 14px;
    font-weight: 500;
    line-height: 48px;
    white-space: nowrap;
    transition: color 0.25s;
}

.stack-tabs-bar button::after {
    position: absolute;
    right: 8px;
    bottom: 0;
    left: 8px;
    height: 2px;
    border-radius: 2px;
    background-color: transparent;
    content: '';
    transition: background-color 0.25s;
}

/* The logo comes from the global `.demo-framework-tab[data-backend|data-framework]::before` rules; sized like the code group tabs. */
.stack-tabs-bar button.demo-framework-tab::before {
    width: 16px;
    height: 16px;
    margin-right: 7px;
}

.stack-tabs-bar button:hover {
    color: var(--vp-code-tab-hover-text-color);
}

.stack-tabs-bar button[aria-selected='true'] {
    color: var(--vp-code-tab-active-text-color);
}

.stack-tabs-bar button[aria-selected='true']::after {
    background-color: var(--vp-code-tab-active-bar-color);
}

.stack-tabs-panel {
    padding: 4px 20px;
}

.stack-tabs-panel > :deep(table) {
    margin: 16px 0;
}

/* On phones VitePress pulls code blocks out to the screen edge; inside a tab they stay in the card. */
.stack-tabs-panel > :deep(div[class*='language-']) {
    margin: 16px 0;
    border-radius: 8px;
}
</style>
