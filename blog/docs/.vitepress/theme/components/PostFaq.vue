<script setup lang="ts">
import { computed } from 'vue'
import { useData } from 'vitepress'
import { faqAnswerHtml, faqSlug, type FaqItem } from '../faq'

/**
 * The post's "Frequently asked questions" section, from the `faq` frontmatter. The FAQPage
 * structured data is built from the same list in config.mts, so the two always match.
 */
const { frontmatter } = useData()

const items = computed<FaqItem[]>(() => (Array.isArray(frontmatter.value.faq) ? frontmatter.value.faq : []))
</script>

<template>
  <section v-if="items.length" class="post-faq">
    <h2 id="frequently-asked-questions" tabindex="-1">
      Frequently asked questions
      <a class="header-anchor" href="#frequently-asked-questions" aria-label="Permalink to &quot;Frequently asked questions&quot;">&#8203;</a>
    </h2>
    <div v-for="item in items" :key="item.q" class="post-faq-item">
      <h3 :id="faqSlug(item.q)" tabindex="-1">
        {{ item.q }}
        <a class="header-anchor" :href="`#${faqSlug(item.q)}`" :aria-label="`Permalink to &quot;${item.q}&quot;`">&#8203;</a>
      </h3>
      <p v-html="faqAnswerHtml(item.a)" />
    </div>
  </section>
</template>
