export const homeEditorExampleCode = String.raw`<script setup lang="ts">
import { computed, shallowRef, useTemplateRef } from 'vue';
import {
    Editor,
    type EditorInit,
    type EditorInstance,
    type EditorTemplateItem,
    type ImageDeleteInfo,
    type ImagesUploadHandler,
    type MentionRemoveEvent,
    type MentionSelectEvent,
    type MentionItem,
    type MergeTagRemoveEvent,
    type MergeTagSelectEvent,
    type MergeTagItem,
    type TemplateInsertEvent,
} from '@erag/text-editor-vue';
import '@erag/text-editor-vue/style.css';

// Editor content and interactive demo state.
const content = shallowRef('<h1>Welcome to @erag/text-editor-vue</h1>');
const editor = useTemplateRef<EditorInstance>('editor');
const showMenubar = shallowRef(true);
const isDisabled = shallowRef(false);
const isReadonly = shallowRef(false);

// Mention suggestions shown when the user types @.
const mentionItems: MentionItem[] = Array.from(
    { length: 50 },
    (_, index) => {
        const itemNumber = index + 1;

        return {
            id: itemNumber,
            label: 'Demo User ' + String(itemNumber).padStart(2, '0'),
            description: 'Team member ' + String(itemNumber).padStart(2, '0'),
            avatar: 'https://i.pravatar.cc/96?img=' + ((index % 70) + 1),
            value: 'user' + itemNumber + '@example.com',
        };
    },
);

// Generate grouped merge tags for the picker and autocomplete menu.
const mergeTagGroups = ['Client', 'Consultant', 'Company', 'Invoice', 'Appointment', 'Account'];
const mergeTagFields = [
    'name',
    'email',
    'phone',
    'address',
    'city',
    'state',
    'country',
    'reference',
    'created_at',
    'updated_at',
];

const mergeTagItems: MergeTagItem[] = mergeTagGroups.flatMap((group) =>
    mergeTagFields.map((field) => ({
        name: group + ' ' + field.replaceAll('_', ' '),
        value: '{{' + group.toLowerCase() + '.' + field + '}}',
        group,
    })),
);

// Create reusable templates grouped by business purpose.
const templateGroups = [
    { group: 'Sales', labels: ['Lead introduction', 'Product demo invitation', 'Proposal follow-up', 'Quote delivery', 'Trial ending reminder', 'Deal confirmation'] },
    { group: 'Marketing', labels: ['Newsletter welcome', 'Product launch', 'Webinar invitation', 'Event reminder', 'Feature announcement', 'Re-engagement message'] },
    { group: 'Support', labels: ['Ticket received', 'Issue update', 'Resolution confirmation', 'Feedback request', 'Maintenance notice', 'Service restored'] },
    { group: 'Customer Success', labels: ['Onboarding welcome', 'Kickoff scheduling', 'Customer check-in', 'Renewal reminder', 'Training invitation', 'Success review'] },
    { group: 'Billing', labels: ['Invoice issued', 'Payment receipt', 'Payment reminder', 'Overdue payment notice', 'Refund confirmation', 'Subscription renewal'] },
    { group: 'Human Resources', labels: ['Interview invitation', 'Interview follow-up', 'Offer letter', 'New employee welcome', 'Policy update', 'Leave approval'] },
    { group: 'Appointments', labels: ['Booking confirmation', 'Appointment reminder', 'Reschedule request', 'Cancellation confirmation', 'Appointment follow-up', 'No-show follow-up'] },
    { group: 'Operations', labels: ['Order confirmation', 'Shipping update', 'Delivery confirmation', 'Service scheduled', 'Status update', 'Completion report'] },
    { group: 'General', labels: ['Thank-you message', 'General announcement'] },
];

// Sample values for the tags used in the templates.
const mergeTagValues: Readonly<Record<string, string>> = {
    '{{client.name}}': 'Olivia Bennett',
    '{{consultant.name}}': 'Jordan Lee',
};

function resolveMergeTags(html: string): string {
    return Object.entries(mergeTagValues).reduce(
        (resolvedHtml, [tag, value]) => resolvedHtml.replaceAll(tag, value),
        html,
    );
}

const templateItems: EditorTemplateItem[] = templateGroups.flatMap(
    ({ group, labels }) =>
        labels.map((label, templateIndex) => {
            const description =
                label === 'Product demo invitation'
                    ? 'Invite a prospect to a product demonstration.'
                    : 'Ready-to-edit ' + label.toLowerCase() + '.';

            return {
                id: group.toLowerCase().replaceAll(' ', '-') + '-' + (templateIndex + 1),
                label,
                group,
                description,
                content: resolveMergeTags(
                    '<h2>' + label + '</h2>' +
                    '<p>Hi {{client.name}},</p>' +
                    '<p>' + description + '</p>' +
                    '<p>We have prepared the key information and recommended next steps for your review.</p>' +
                    '<p>Please review this update and reply if you have questions, changes, or additional details to share.</p>' +
                    '<p>Thank you for your time. We look forward to helping you move ahead with confidence.</p>' +
                    '<p>Best regards,<br>{{consultant.name}}</p>',
                ),
            };
        }),
);

// Send the file to your server and return the image URL.
const uploadImage: ImagesUploadHandler = async (blobInfo, progress) => {
    const body = new FormData();
    body.append('file', blobInfo.blob(), blobInfo.filename());

    const response = await fetch('/api/editor-images', { method: 'POST', body });
    if (!response.ok) throw new Error('The image could not be uploaded.');

    const data = (await response.json()) as { url: string };
    progress(100);

    return data.url;
};

// Configure the editor without mutating the source options.
const editorConfig = computed<EditorInit>(() => ({
    height: 440,
    minHeight: 320,
    maxHeight: 720,
    menubar: showMenubar.value,
    toolbar: true,
    statusbar: true,
    resize: true,
    placeholder: 'Start writing...',
    imagesUploadHandler: uploadImage,
    mentions: {
        enabled: true,
        limit: 50,
        items: mentionItems,
    },
    mergeTags: {
        enabled: true,
        limit: 50,
        items: mergeTagItems,
    },
    templates: {
        enabled: true,
        items: templateItems,
    },
}));

const isEditingLocked = computed(
    () => isDisabled.value || isReadonly.value,
);

// Public EditorInstance methods power external controls.
function insertSample(): void {
    if (isEditingLocked.value) return;

    editor.value?.focus();
    editor.value?.insertHtml('<p><strong>Sample content</strong></p>');
}

function clearContent(): void {
    if (isEditingLocked.value) return;

    editor.value?.clear();
}

function handleModelValueUpdate(value: string): void {
    console.log('update:modelValue', value);
}

// Feature events provide typed payloads for application callbacks.
function handleMentionSelect(event: MentionSelectEvent): void {
    console.log('mention-select', event);
}

function handleMentionRemove(event: MentionRemoveEvent): void {
    console.log('mention-remove', event);
}

function handleMergeTagSelect(event: MergeTagSelectEvent): void {
    console.log('merge-tag-select', event);
}

function handleMergeTagRemove(event: MergeTagRemoveEvent): void {
    console.log('merge-tag-remove', event);
}

function handleImageRemove(event: ImageDeleteInfo): void {
    console.log('image-remove', event);
}

function handleTemplateInsert(event: TemplateInsertEvent): void {
    console.log('template-insert', event);
}
</script>

<template>
    <div>
        <button type="button" @click="showMenubar = !showMenubar">
            Menubar
        </button>
        <button type="button" @click="isDisabled = !isDisabled">
            Disabled
        </button>
        <button type="button" @click="isReadonly = !isReadonly">
            Readonly
        </button>
        <button
            type="button"
            :disabled="isEditingLocked"
            @click="insertSample"
        >
            Insert sample
        </button>
        <button
            type="button"
            :disabled="isEditingLocked"
            @click="clearContent"
        >
            Clear
        </button>

        <Editor
            ref="editor"
            v-model="content"
            :init="editorConfig"
            :disabled="isDisabled"
            :readonly="isReadonly"
            aria-label="Rich text editor"
            @update:model-value="handleModelValueUpdate"
            @mention-select="handleMentionSelect"
            @mention-remove="handleMentionRemove"
            @merge-tag-select="handleMergeTagSelect"
            @merge-tag-remove="handleMergeTagRemove"
            @template-insert="handleTemplateInsert"
            @image-remove="handleImageRemove"
        />
    </div>
</template>`;
