<script setup lang="ts">
defineProps<{
    title: string;
    eyebrow?: string;
}>();
</script>

<template>
    <div class="home-heading">
        <span v-if="eyebrow" class="home-heading__eyebrow">{{ eyebrow }}</span>
        <h2 class="home-heading__title">{{ title }}</h2>
        <p v-if="$slots.default" class="home-heading__text"><slot /></p>
    </div>
</template>

<style scoped>
.home-heading {
    max-width: 720px;
    margin: 0 auto 2.5rem;
    text-align: center;
}

.home-heading__eyebrow {
    display: inline-flex;
    margin-bottom: 0.9rem;
    padding: 0.35rem 0.8rem;
    border: 1px solid var(--vp-c-brand-1);
    border-radius: 999px;
    color: var(--vp-c-brand-1);
    background: var(--vp-c-brand-soft);
    font-size: 0.8rem;
    font-weight: 700;
    letter-spacing: 0.08em;
    text-transform: uppercase;
}

.home-heading__title {
    margin: 0 0 1rem;
    font-size: 2.5rem;
    font-weight: 800;
    line-height: 1.2;
    letter-spacing: -0.02em;
}

.home-heading__text {
    margin: 0;
    color: var(--vp-c-text-2);
    font-size: 1.1rem;
    line-height: 1.7;
}

@media (max-width: 640px) {
    .home-heading {
        margin-bottom: 1.75rem;
    }

    .home-heading__title {
        font-size: 1.75rem;
    }

    .home-heading__text {
        font-size: 1rem;
    }
}
</style>
