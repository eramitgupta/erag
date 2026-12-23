<script setup lang="ts">
import { shallowRef } from 'vue';
import {
    Editor,
    type EditorCommandName,
    type EditorInit,
} from '@erag/text-editor-vue';

interface ToolbarButton {
    command: EditorCommandName;
    label: string;
}

const content = shallowRef(
    '<p>This toolbar is plain HTML, not part of the editor. Select some text and try the buttons.</p>',
);

const init: EditorInit = {
    headless: true,
    placeholder: 'Write something...',
};

const buttons: ToolbarButton[] = [
    { command: 'bold', label: 'Bold' },
    { command: 'italic', label: 'Italic' },
    { command: 'bullist', label: 'Bullet list' },
    { command: 'undo', label: 'Undo' },
    { command: 'redo', label: 'Redo' },
];
</script>

<template>
    <div class="my-editor">
        <Editor v-model="content" :init="init" aria-label="Headless editor demo">
            <template #controls="{ runCommand, isActive, canRun, openDialog }">
                <div class="my-toolbar" role="toolbar" aria-label="Formatting">
                    <button
                        v-for="button in buttons"
                        :key="button.command"
                        type="button"
                        :aria-pressed="isActive(button.command)"
                        :disabled="!canRun(button.command)"
                        @mousedown.prevent
                        @click="runCommand(button.command)"
                    >
                        {{ button.label }}
                    </button>
                    <button
                        type="button"
                        @mousedown.prevent
                        @click="openDialog('link')"
                    >
                        Link
                    </button>
                </div>
            </template>
        </Editor>
    </div>
</template>

<style scoped>
.my-editor {
    border: 1px solid var(--vp-c-border);
    border-radius: 8px;
}

.my-editor:focus-within {
    border-color: var(--vp-c-brand-1);
}

.my-editor :deep(.erag-editor__content) {
    min-height: 160px;
    padding: 16px;
}

.my-toolbar {
    display: flex;
    flex-wrap: wrap;
    gap: 4px;
    padding: 8px;
    border-bottom: 1px solid var(--vp-c-border);
}

.my-toolbar button {
    padding: 4px 10px;
    border-radius: 6px;
    font-size: 0.85rem;
}

.my-toolbar button:hover:not(:disabled) {
    background: var(--vp-c-bg-soft);
}

.my-toolbar button:focus-visible {
    outline: 2px solid var(--vp-c-brand-1);
}

.my-toolbar button:disabled {
    opacity: 0.45;
    cursor: not-allowed;
}

.my-toolbar button[aria-pressed='true'] {
    color: var(--vp-c-brand-1);
    background: var(--vp-c-brand-soft);
}
</style>
