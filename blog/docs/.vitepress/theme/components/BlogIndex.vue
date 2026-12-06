<script setup lang="ts">
import { computed, ref } from 'vue'
import { withBase } from 'vitepress'
import { data as posts, type Post } from '../posts.data.mts'
import { packages } from '../packages'
import { formatDate } from '../format'

type FilterKind = 'all' | 'stack' | 'category' | 'package'
type Filter = { kind: FilterKind, value: string }

const activeFilter = ref<Filter>({ kind: 'all', value: '' })
const query = ref('')

const matchesStack = (post: Post, stack: string): boolean => packages[post.package]?.stack === stack
  || post.tags.includes(stack.toLowerCase())

const matchesFilter = (post: Post, filter: Filter): boolean => {
  switch (filter.kind) {
    case 'stack':
      return matchesStack(post, filter.value)
    case 'category':
      return post.category === filter.value
    case 'package':
      return post.package === filter.value
    default:
      return true
  }
}

const countFor = (filter: Filter): number => posts.filter((post) => matchesFilter(post, filter)).length

const groups = computed(() => [
  {
    title: 'Stack',
    options: ['Laravel', 'Rust', 'Inertia', 'Vue', 'React'].map((value) => ({ kind: 'stack' as const, value, label: value })),
  },
  {
    title: 'Type',
    options: ['Tutorial', 'Guide', 'Use case', 'Comparison', 'Best practices']
      .map((value) => ({ kind: 'category' as const, value, label: value })),
  },
  {
    title: 'Packages',
    options: Object.entries(packages).map(([value, info]) => ({ kind: 'package' as const, value, label: info.name })),
  },
].map((group) => ({
  ...group,
  options: group.options
    .map((option) => ({ ...option, count: countFor(option) }))
    .filter((option) => option.count > 0),
})))

const isActive = (filter: Filter): boolean => activeFilter.value.kind === filter.kind
  && activeFilter.value.value === filter.value

const selectFilter = (filter: Filter): void => {
  activeFilter.value = isActive(filter) ? { kind: 'all', value: '' } : { kind: filter.kind, value: filter.value }
}

const visiblePosts = computed(() => {
  const search = query.value.trim().toLowerCase()

  return posts.filter((post) => matchesFilter(post, activeFilter.value)
    && (!search || `${post.headline} ${post.description} ${post.tags.join(' ')}`.toLowerCase().includes(search)))
})

type Topic = { id: string, title: string, intro: string, packages: string[] }

/**
 * Topic sections for the default "All articles" view. Posts are placed by their `package` frontmatter;
 * posts without a package go to "SaaS starter kits", except the package overview, which opens the page.
 */
const topics: Topic[] = [
  {
    id: 'start-here',
    title: 'Start here',
    intro: 'A short tour of the free ERAG packages for Laravel and Inertia apps, with what each one is for.',
    packages: [],
  },
  {
    id: 'laravel-rust',
    title: 'Laravel Rust',
    intro: 'Packages for Laravel Rust, the full-stack Rust framework: block disposable email sign-ups and make your app an installable, offline-ready PWA.',
    packages: ['laravel-rust-disposable-email', 'laravel-rust-pwa'],
  },
  {
    id: 'forms',
    title: 'Forms',
    intro: 'Define forms once in a PHP class and render them in Inertia pages: fields, validation, conditional logic, file uploads, edit screens and multi-step wizards.',
    packages: ['laravel-inertia-forms'],
  },
  {
    id: 'validation',
    title: 'Email validation and spam sign-ups',
    intro: 'Stop throwaway email addresses at registration, in APIs, Livewire and Filament, and decide where validation belongs so real users are not blocked.',
    packages: ['laravel-disposable-email'],
  },
  {
    id: 'translations',
    title: 'Translations',
    intro: 'Use Laravel lang files in Vue, React and Svelte pages: sharing translations through Inertia, plurals, locale switching, translated errors and language-specific guides.',
    packages: ['laravel-lang-sync-inertia'],
  },
  {
    id: 'toasts',
    title: 'Toasts and dialogs',
    intro: 'Show flash messages, API errors and confirmation dialogs as toasts, from a Laravel controller or straight from Vue and React code.',
    packages: ['laravel-inertia-toast', 'vue-toastification'],
  },
  {
    id: 'editors',
    title: 'Rich text editors',
    intro: 'Add a rich text editor to Vue 3, Nuxt, React or Next.js, then handle image uploads, mentions, merge tags, embeds and safe HTML on the Laravel side.',
    packages: ['text-editor-vue', 'text-editor-react'],
  },
  {
    id: 'phone-numbers',
    title: 'Phone number input',
    intro: 'Collect international phone numbers in Vue and React forms, store them in E.164 format and validate them again in Laravel.',
    packages: ['phone-number-vue', 'phone-number-react'],
  },
  {
    id: 'pwa',
    title: 'Progressive web apps',
    intro: 'Turn a Laravel app into an installable PWA: manifest, service worker, icons, splash screens, an install button and offline support on iPhone.',
    packages: ['laravel-pwa'],
  },
  {
    id: 'saas',
    title: 'SaaS starter kits',
    intro: 'Setting up a multi-tenant Laravel SaaS: choosing a starter kit, first setup, the first tenant feature, sign-up checks and onboarding.',
    packages: [],
  },
]

const overviewPostUrl = '/laravel-inertia-packages.html'

const topicFor = (post: Post): string => {
  if (post.url === overviewPostUrl) {
    return 'start-here'
  }

  return topics.find((topic) => topic.packages.includes(post.package))?.id ?? 'saas'
}

const isBrowsingAll = computed(() => activeFilter.value.kind === 'all' && !query.value.trim())

const groupedPosts = computed(() => topics
  .map((topic) => ({ ...topic, posts: posts.filter((post) => topicFor(post) === topic.id) }))
  .filter((topic) => topic.posts.length > 0))

const packageName = (slug: string): string => packages[slug]?.name ?? ''
const packageColor = (slug: string): string => packages[slug]?.color ?? '#a996ff'
</script>

<template>
  <main class="blog-index">
    <header class="blog-hero">
      <span class="blog-kicker">The ERAG Blog</span>
      <h1>Build better Laravel apps, <span class="blog-hero-accent">one real problem at a time.</span></h1>
      <p>
        Hands-on guides for Laravel, Inertia, Vue and React. Every post starts with a problem you will actually run
        into, like fake sign-ups, messy phone numbers or untranslated error messages, and ends with working code you
        can drop into your app today.
      </p>
      <div class="blog-byline">
        <img src="https://avatars.githubusercontent.com/u/72160684?v=4&size=64" alt="" width="32" height="32">
        <span>by <strong>Er Amit Gupta</strong> · {{ posts.length }} articles</span>
      </div>
    </header>

    <div class="blog-layout">
      <aside class="blog-sidebar" aria-label="Filter articles">
        <input
          v-model="query"
          class="blog-search"
          type="search"
          placeholder="Search articles…"
          aria-label="Search articles"
        >

        <button
          type="button"
          class="blog-topic blog-topic-all"
          :aria-pressed="activeFilter.kind === 'all'"
          @click="activeFilter = { kind: 'all', value: '' }"
        >
          <span>All articles</span>
          <span class="blog-topic-count">{{ posts.length }}</span>
        </button>

        <nav v-for="group in groups" :key="group.title" class="blog-topic-group" :aria-label="group.title">
          <h2>{{ group.title }}</h2>
          <button
            v-for="option in group.options"
            :key="option.value"
            type="button"
            class="blog-topic"
            :aria-pressed="isActive(option)"
            @click="selectFilter(option)"
          >
            <span>{{ option.label }}</span>
            <span class="blog-topic-count">{{ option.count }}</span>
          </button>
        </nav>
      </aside>

      <section class="blog-list" aria-label="Articles">
        <p class="blog-list-summary">
          {{ visiblePosts.length }} {{ visiblePosts.length === 1 ? 'article' : 'articles' }}
        </p>

        <template v-if="isBrowsingAll">
          <section
            v-for="topic in groupedPosts"
            :id="topic.id"
            :key="topic.id"
            class="blog-group"
            :aria-labelledby="`${topic.id}-heading`"
          >
            <h2 :id="`${topic.id}-heading`" class="blog-group-title">{{ topic.title }}</h2>
            <p class="blog-group-intro">{{ topic.intro }}</p>

            <a v-for="post in topic.posts" :key="post.url" class="blog-row" :href="withBase(post.url)">
              <div class="blog-row-tags">
                <span class="post-chip">{{ post.category }}</span>
                <span
                  v-if="post.package"
                  class="blog-card-package"
                  :style="{ '--chip-color': packageColor(post.package) }"
                >{{ packageName(post.package) }}</span>
              </div>
              <h3>{{ post.headline }}</h3>
              <p>{{ post.description }}</p>
              <span class="blog-row-meta">
                <time :datetime="post.date">{{ formatDate(post.date) }}</time> · {{ post.readingMinutes }} min read
              </span>
            </a>
          </section>
        </template>

        <template v-else>
          <a v-for="post in visiblePosts" :key="post.url" class="blog-row" :href="withBase(post.url)">
            <div class="blog-row-tags">
              <span class="post-chip">{{ post.category }}</span>
              <span
                v-if="post.package"
                class="blog-card-package"
                :style="{ '--chip-color': packageColor(post.package) }"
              >{{ packageName(post.package) }}</span>
            </div>
            <h3>{{ post.headline }}</h3>
            <p>{{ post.description }}</p>
            <span class="blog-row-meta">
              <time :datetime="post.date">{{ formatDate(post.date) }}</time> · {{ post.readingMinutes }} min read
            </span>
          </a>

          <p v-if="!visiblePosts.length" class="blog-empty">No articles match your search.</p>
        </template>
      </section>
    </div>
  </main>
</template>
