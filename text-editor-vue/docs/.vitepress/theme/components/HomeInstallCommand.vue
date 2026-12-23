<script setup lang="ts">
import { onBeforeUnmount, shallowRef } from 'vue';

const command = 'npm install @erag/text-editor-vue';
const copied = shallowRef(false);
let resetTimer: ReturnType<typeof setTimeout> | undefined;

async function copyCommand(): Promise<void> {
    try {
        await navigator.clipboard.writeText(command);
    } catch {
        return;
    }
    copied.value = true;
    clearTimeout(resetTimer);
    resetTimer = setTimeout(() => (copied.value = false), 2000);
}

onBeforeUnmount(() => clearTimeout(resetTimer));
</script>

<template>
    <div class="home-install">
        <code class="home-install__command"
            ><span class="home-install__prompt" aria-hidden="true">$ </span
            >{{ command }}</code
        >
        <button
            type="button"
            class="home-install__copy"
            aria-label="Copy the install command"
            @click="copyCommand"
        >
            <span aria-live="polite">{{ copied ? 'Copied' : 'Copy' }}</span>
        </button>
    </div>
</template>

<style scoped>
.home-install {
    display: inline-flex;
    gap: 0.75rem;
    align-items: center;
    max-width: 100%;
    padding: 0.4rem 0.4rem 0.4rem 1rem;
    border: 1px solid var(--vp-c-border);
    border-radius: 10px;
    background: var(--vp-c-bg-soft);
    box-sizing: border-box;
}

.home-install__command {
    overflow-x: auto;
    padding: 0;
    color: var(--vp-c-text-1);
    background: transparent;
    font-family: var(--vp-font-family-mono);
    font-size: 0.9rem;
    font-weight: 500;
    white-space: nowrap;
}

.home-install__prompt {
    color: var(--vp-c-brand-1);
    user-select: none;
}

.home-install__copy {
    flex: 0 0 auto;
    min-width: 4.5rem;
    min-height: 32px;
    padding: 0.25rem 0.75rem;
    border: 1px solid var(--vp-c-border);
    border-radius: 7px;
    color: var(--vp-c-text-1);
    background: var(--vp-c-bg);
    font-size: 0.8rem;
    font-weight: 600;
    cursor: pointer;
    transition:
        border-color 0.2s ease,
        color 0.2s ease;
}

.home-install__copy:hover {
    border-color: var(--vp-c-brand-1);
    color: var(--vp-c-brand-1);
}

.home-install__copy:focus-visible {
    outline: 2px solid var(--vp-c-brand-1);
    outline-offset: 2px;
}

@media (max-width: 640px) {
    .home-install__command {
        font-size: 0.78rem;
    }
}
</style>
