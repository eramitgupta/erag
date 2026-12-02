<script setup lang="ts">
import { withBase } from 'vitepress'
import { ref } from 'vue'

const repository = 'https://github.com/eramitgupta/laravel-rust-disposable-email'
const crate = 'laravel-rust-disposable-email'

const badges = [
  {
    alt: 'CI',
    src: `https://img.shields.io/github/actions/workflow/status/eramitgupta/${crate}/ci.yml?branch=main&label=CI`,
    href: `${repository}/actions/workflows/ci.yml`,
  },
  {
    alt: 'crates.io',
    src: `https://img.shields.io/crates/v/${crate}`,
    href: `https://crates.io/crates/${crate}`,
  },
  {
    alt: 'docs.rs',
    src: `https://img.shields.io/docsrs/${crate}`,
    href: `https://docs.rs/${crate}`,
  },
  {
    alt: 'License: MIT',
    src: 'https://img.shields.io/badge/license-MIT-blue.svg',
    href: `${repository}/blob/main/LICENSE.md`,
  },
]

const providerCode = `use laravel::Application;
use laravel::foundation::ApplicationBuilder;

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_providers(|providers| {
            providers.add(erag_disposable::DisposableEmailServiceProvider);
        })
}`

const providerHtml = `<span class="t-k">use</span> laravel::<span class="t-t">Application</span>;
<span class="t-k">use</span> laravel::foundation::<span class="t-t">ApplicationBuilder</span>;

<span class="t-k">pub fn</span> <span class="t-f">configure</span>() -&gt; <span class="t-t">ApplicationBuilder</span> {
    <span class="t-t">Application</span>::<span class="t-f">configure</span>()
        .<span class="t-f">with_providers</span>(|providers| {
            providers.<span class="t-f">add</span>(erag_disposable::<span class="t-t">DisposableEmailServiceProvider</span>);
        })
}`

const steps = [
  {
    title: 'Add the crate',
    text: 'Add the package to your application.',
    code: `cargo add ${crate}`,
    html: `<span class="t-p">$</span> cargo add ${crate}`,
    file: 'Terminal',
  },
  {
    title: 'Register the service provider',
    text: 'Add the provider in your application\'s Application::configure(), in src/app.rs.',
    code: providerCode,
    html: providerHtml,
    file: 'src/app.rs',
  },
  {
    title: 'Sync the domain list',
    text: 'Download the maintained list, which grows every day.',
    code: 'laravel erag:sync-disposable-email-list',
    html: '<span class="t-p">$</span> laravel erag:sync-disposable-email-list',
    file: 'Terminal',
  },
]

const validationCode = `use erag_disposable::disposable_email;
use laravel::prelude::*;

#[laravel::input]
#[validate(anyone)]
pub struct Register {
    #[transform(lowercase)]
    #[validate(bail, required, email, disposable_email())]
    pub email: String,
}`

const validationLines = [
  '<span class="t-k">use</span> erag_disposable::disposable_email;',
  '<span class="t-k">use</span> laravel::prelude::*;',
  '',
  '<span class="t-a">#[laravel::input]</span>',
  '<span class="t-a">#[validate(anyone)]</span>',
  '<span class="t-k">pub struct</span> <span class="t-t">Register</span> {',
  '    <span class="t-a">#[transform(lowercase)]</span>',
  '    <span class="t-a">#[validate(bail, required, email, </span><span class="t-hl">disposable_email()</span><span class="t-a">)]</span>',
  '    <span class="t-k">pub</span> email: <span class="t-t">String</span>,',
  '}',
]
const highlightedLine = 7

// The example output on the commands page.
const statsOutput = `┌──────────────────────────┬─────────────────────┐
│ Metric                   ┆ Value               │
╞══════════════════════════╪═════════════════════╡
│ Built-in domains         ┆ 3,759               │
│ Custom blacklist domains ┆ 149,011             │
│ Total domains            ┆ 149,017             │
│ Whitelist domains        ┆ 0                   │
│ Remote sources           ┆ 1                   │
│ Cache enabled            ┆ no                  │
│ Cache TTL                ┆ 60                  │
│ Block subdomains         ┆ yes                 │
│ Last synced              ┆ 2026-12-01 19:45:41 │
└──────────────────────────┴─────────────────────┘`

const features = [
  {
    icon: 'shield',
    title: 'Runs on your server',
    text: 'Checks run on your server against local lists. No email address is sent to an outside API, and no API key is needed.',
  },
  {
    icon: 'box',
    title: 'Built-in list',
    text: 'The package ships with a built-in list: 3,759 entries (3,751 unique domains). It works the moment you install the package, with nothing to download.',
  },
  {
    icon: 'sync',
    title: 'Daily synced list',
    text: 'The Disposable Email Blocklist is rebuilt every day and holds about 149,000 domains. erag:sync-disposable-email-list downloads it and adds the new domains each time it runs.',
  },
  {
    icon: 'file',
    title: 'Your own lists',
    text: 'Every .txt file in the list folder is read, so you can add your own files next to the synced one.',
  },
  {
    icon: 'check',
    title: 'Whitelist first',
    text: 'The whitelist sits above both lists: a whitelisted domain always passes.',
  },
  {
    icon: 'layers',
    title: 'Subdomain blocking',
    text: 'With subdomain blocking, which is on by default, inbox.mailinator.com also matches mailinator.com.',
  },
]

const copied = ref<string | null>(null)

const copy = async (key: string, text: string) => {
  try {
    if (navigator.clipboard?.writeText) {
      await navigator.clipboard.writeText(text)
    } else {
      const textarea = document.createElement('textarea')
      textarea.value = text
      textarea.style.position = 'fixed'
      textarea.style.opacity = '0'
      document.body.appendChild(textarea)
      textarea.select()
      document.execCommand('copy')
      document.body.removeChild(textarea)
    }
    copied.value = key
    setTimeout(() => {
      if (copied.value === key) copied.value = null
    }, 2000)
  } catch {
    copied.value = null
  }
}
</script>

<template>
  <div class="rh">
    <header class="rh-hero">
      <div class="rh-glow" aria-hidden="true"></div>
      <div class="rh-hero-grid">
        <div class="rh-hero-copy">
          <span class="rh-label">
            <svg viewBox="0 0 24 24" aria-hidden="true"><circle cx="12" cy="12" r="3.2" /><path d="M12 2.5v3M12 18.5v3M2.5 12h3M18.5 12h3M5.3 5.3l2.1 2.1M16.6 16.6l2.1 2.1M5.3 18.7l2.1-2.1M16.6 7.4l2.1-2.1" /></svg>
            Laravel Rust
          </span>
          <h1 class="rh-title">Laravel Disposable Email <span>for Rust</span></h1>
          <p class="rh-lead">
            Detect and block temporary, disposable and throwaway email addresses in Laravel for Rust applications.
          </p>
          <ul class="rh-badges" aria-label="Project status">
            <li v-for="badge in badges" :key="badge.alt">
              <a :href="badge.href" target="_blank" rel="noopener"><img :src="badge.src" :alt="badge.alt" height="20" loading="lazy" /></a>
            </li>
          </ul>
          <div class="rh-actions">
            <a class="rh-btn rh-btn-primary" :href="withBase('/introduction.html')">
              Get started
              <svg viewBox="0 0 24 24" aria-hidden="true"><path d="M5 12h14M13 6l6 6-6 6" /></svg>
            </a>
            <a class="rh-btn rh-btn-secondary" :href="repository" target="_blank" rel="noopener">
              <svg viewBox="0 0 24 24" aria-hidden="true" class="rh-gh"><path d="M12 2a10 10 0 0 0-3.16 19.49c.5.09.68-.22.68-.48v-1.7c-2.78.6-3.37-1.34-3.37-1.34-.45-1.16-1.11-1.47-1.11-1.47-.91-.62.07-.6.07-.6 1 .07 1.53 1.03 1.53 1.03.9 1.52 2.34 1.08 2.91.83.09-.65.35-1.08.63-1.33-2.22-.25-4.55-1.11-4.55-4.94 0-1.09.39-1.98 1.03-2.68-.1-.25-.45-1.27.1-2.64 0 0 .84-.27 2.75 1.02a9.56 9.56 0 0 1 5 0c1.91-1.29 2.75-1.02 2.75-1.02.55 1.37.2 2.39.1 2.64.64.7 1.03 1.59 1.03 2.68 0 3.84-2.34 4.68-4.57 4.93.36.31.68.92.68 1.85v2.75c0 .27.18.58.69.48A10 10 0 0 0 12 2Z" /></svg>
              GitHub
            </a>
          </div>
        </div>

        <div class="rh-hero-card">
          <div class="rh-code rh-code-hero">
            <div class="rh-code-head">
              <span class="rh-dots" aria-hidden="true"><i></i><i></i><i></i></span>
              <span class="rh-code-file">Terminal</span>
            </div>
            <pre><code><span class="t-p">$</span> laravel disposable:stats
{{ statsOutput }}</code></pre>
          </div>
        </div>
      </div>
    </header>

    <section class="rh-requirements" aria-labelledby="rh-requirements-title">
      <h2 id="rh-requirements-title" class="rh-strip-title">Requirements</h2>
      <ul>
        <li>
          <svg viewBox="0 0 24 24" aria-hidden="true"><rect x="3" y="4" width="18" height="16" rx="2" /><path d="M3 9h18M8 14h3" /></svg>
          <span>A <a href="https://laravel.com/rust/docs/installation" target="_blank" rel="noopener">Laravel for Rust application</a> on <code>laravel-rust</code> 0.1</span>
        </li>
        <li>
          <svg viewBox="0 0 24 24" aria-hidden="true"><circle cx="12" cy="12" r="3.2" /><path d="M12 2.5v3M12 18.5v3M2.5 12h3M18.5 12h3M5.3 5.3l2.1 2.1M16.6 16.6l2.1 2.1M5.3 18.7l2.1-2.1M16.6 7.4l2.1-2.1" /></svg>
          <span>Rust 1.99 or newer</span>
        </li>
      </ul>
    </section>

    <section class="rh-section" aria-labelledby="rh-quick-start">
      <div class="rh-section-head">
        <span class="rh-kicker">Quick start</span>
        <h2 id="rh-quick-start">Up and running in three steps</h2>
      </div>
      <ol class="rh-steps">
        <li v-for="(step, index) in steps" :key="step.title" class="rh-step">
          <div class="rh-step-head">
            <span class="rh-step-num" aria-hidden="true">{{ index + 1 }}</span>
            <div>
              <h3>{{ step.title }}</h3>
              <p>{{ step.text }}</p>
            </div>
          </div>
          <div class="rh-code">
            <div class="rh-code-head">
              <span class="rh-code-file">{{ step.file }}</span>
              <button
                type="button"
                class="rh-copy"
                :aria-label="`Copy: ${step.title}`"
                @click="copy(`step-${index}`, step.code)"
              >
                {{ copied === `step-${index}` ? 'Copied' : 'Copy' }}
              </button>
            </div>
            <pre><code v-html="step.html"></code></pre>
          </div>
        </li>
      </ol>
    </section>

    <section class="rh-section rh-validation" aria-labelledby="rh-validation-title">
      <div class="rh-validation-copy">
        <span class="rh-kicker">Validation</span>
        <h2 id="rh-validation-title">One rule on your input</h2>
        <p>
          Add the <code>disposable_email()</code> rule to your input. A disposable address never reaches the handler: the user gets
          <q>The email belongs to an unauthorized email provider.</q>
        </p>
        <div class="rh-rule">
          <code>#[validate(bail, required, email, disposable_email())]</code>
          <button type="button" class="rh-copy" aria-label="Copy the validation attribute" @click="copy('rule', '#[validate(bail, required, email, disposable_email())]')">
            {{ copied === 'rule' ? 'Copied' : 'Copy' }}
          </button>
        </div>
        <a class="rh-text-link" :href="withBase('/validation.html')">Read the validation guide <span aria-hidden="true">→</span></a>
      </div>
      <div class="rh-code">
        <div class="rh-code-head">
          <span class="rh-code-file">Rust</span>
          <button type="button" class="rh-copy" aria-label="Copy the validation example" @click="copy('validation', validationCode)">
            {{ copied === 'validation' ? 'Copied' : 'Copy' }}
          </button>
        </div>
        <pre><code><template v-for="(line, index) in validationLines" :key="index"><span class="rh-line" :class="{ 'is-highlighted': index === highlightedLine }" v-html="line || ' '"></span>
</template></code></pre>
      </div>
    </section>

    <section class="rh-section" aria-labelledby="rh-features">
      <div class="rh-section-head">
        <span class="rh-kicker">Features</span>
        <h2 id="rh-features">What the package does</h2>
      </div>
      <ul class="rh-features">
        <li v-for="feature in features" :key="feature.title" class="rh-feature">
          <span class="rh-feature-icon" aria-hidden="true">
            <svg v-if="feature.icon === 'shield'" viewBox="0 0 24 24"><path d="M12 3 4.5 6v5.5c0 4.6 3.2 8.4 7.5 9.5 4.3-1.1 7.5-4.9 7.5-9.5V6L12 3Z" /><path d="m9 12 2 2 4-4" /></svg>
            <svg v-else-if="feature.icon === 'box'" viewBox="0 0 24 24"><path d="M21 8 12 3 3 8v8l9 5 9-5V8Z" /><path d="M3 8l9 5 9-5M12 13v8" /></svg>
            <svg v-else-if="feature.icon === 'sync'" viewBox="0 0 24 24"><path d="M20 11a8 8 0 0 0-14.3-4.9L4 8" /><path d="M4 4v4h4" /><path d="M4 13a8 8 0 0 0 14.3 4.9L20 16" /><path d="M20 20v-4h-4" /></svg>
            <svg v-else-if="feature.icon === 'file'" viewBox="0 0 24 24"><path d="M14 3H7a2 2 0 0 0-2 2v14a2 2 0 0 0 2 2h10a2 2 0 0 0 2-2V8l-5-5Z" /><path d="M14 3v5h5M9 13h6M9 17h4" /></svg>
            <svg v-else-if="feature.icon === 'check'" viewBox="0 0 24 24"><circle cx="12" cy="12" r="9" /><path d="m8 12 3 3 5-6" /></svg>
            <svg v-else viewBox="0 0 24 24"><path d="m12 3 9 5-9 5-9-5 9-5Z" /><path d="m3 13 9 5 9-5" /></svg>
          </span>
          <h3>{{ feature.title }}</h3>
          <p>{{ feature.text }}</p>
        </li>
      </ul>
      <a class="rh-text-link" :href="withBase('/introduction.html')">Read the introduction <span aria-hidden="true">→</span></a>
    </section>
  </div>
</template>

<style scoped>
.rh {
  /* Colours for this page only. Each text pair meets WCAG AA (4.5:1) in its mode. */
  --rh-accent: #a3410e;          /* 6.0:1 on the light page */
  --rh-accent-solid: #b4501a;    /* white text on it: 5.1:1 */
  --rh-accent-solid-2: #9c4413;  /* white text on it: 6.5:1 */
  --rh-accent-soft: rgba(196, 90, 30, 0.12);
  --rh-accent-border: rgba(196, 90, 30, 0.28);
  --rh-surface: #ffffff;
  --rh-surface-2: #fbf8f5;
  --rh-border: rgba(95, 114, 140, 0.16);
  --rh-text: var(--vp-c-text-1);
  --rh-muted: var(--vp-c-text-2);
  --rh-shadow: 0 10px 30px rgba(15, 23, 42, 0.06);
  --rh-code-bg: #0f1623;
  --rh-code-head: #151e2d;
  --rh-code-text: #e6e9ef;
  --rh-glow: radial-gradient(circle at 18% 20%, rgba(196, 90, 30, 0.16), transparent 42%),
    radial-gradient(circle at 85% 10%, rgba(222, 165, 132, 0.22), transparent 38%);

  max-width: 1180px;
  margin: 0 auto;
  padding: 0 24px 96px;
  color: var(--rh-text);
}

.dark .rh {
  --rh-accent: #f2a66e;          /* 9.4:1 or more on the dark page */
  --rh-accent-soft: rgba(196, 90, 30, 0.18);
  --rh-accent-border: rgba(242, 166, 110, 0.28);
  --rh-surface: #0d0d0f;
  --rh-surface-2: #121214;
  --rh-border: rgba(148, 163, 184, 0.16);
  --rh-shadow: 0 14px 36px rgba(0, 0, 0, 0.5);
  --rh-code-bg: #0f1623;
  --rh-code-head: #151e2d;
  --rh-glow: radial-gradient(circle at 18% 20%, rgba(196, 90, 30, 0.22), transparent 42%),
    radial-gradient(circle at 85% 10%, rgba(242, 166, 110, 0.12), transparent 38%);
}

/* Hero */
.rh-hero {
  position: relative;
  padding: 72px 0 40px;
}

.rh-glow {
  position: absolute;
  inset: 0 -24px;
  background: var(--rh-glow);
  pointer-events: none;
  z-index: 0;
}

.rh-hero-grid {
  position: relative;
  z-index: 1;
  display: grid;
  grid-template-columns: minmax(0, 1.05fr) minmax(0, 1fr);
  gap: 48px;
  align-items: center;
}

.rh-label {
  display: inline-flex;
  align-items: center;
  gap: 8px;
  padding: 6px 12px;
  border-radius: 999px;
  border: 1px solid var(--rh-accent-border);
  background: var(--rh-accent-soft);
  color: var(--rh-accent);
  font-size: 13px;
  font-weight: 600;
  letter-spacing: 0.02em;
}

.rh-label svg {
  width: 16px;
  height: 16px;
  fill: none;
  stroke: currentColor;
  stroke-width: 1.8;
  stroke-linecap: round;
}

.rh-title {
  margin: 20px 0 16px;
  font-size: clamp(36px, 5vw, 56px);
  line-height: 1.08;
  font-weight: 800;
  letter-spacing: -0.03em;
  color: var(--rh-text);
}

.rh-title span {
  color: var(--rh-accent);
}

.rh-lead {
  margin: 0 0 22px;
  max-width: 560px;
  font-size: 18px;
  line-height: 1.6;
  color: var(--rh-muted);
}

.rh-badges {
  display: flex;
  flex-wrap: wrap;
  gap: 8px;
  margin: 0 0 28px;
  padding: 0;
  list-style: none;
}

.rh-badges a {
  display: inline-flex;
}

.rh-badges img {
  display: block;
  height: 20px;
}

.rh-actions {
  display: flex;
  flex-wrap: wrap;
  gap: 12px;
}

.rh-btn {
  display: inline-flex;
  align-items: center;
  gap: 8px;
  padding: 12px 20px;
  border-radius: 10px;
  font-size: 15px;
  font-weight: 600;
  text-decoration: none;
  transition: transform 0.15s ease, box-shadow 0.15s ease, background 0.15s ease, border-color 0.15s ease;
}

.rh-btn svg {
  width: 18px;
  height: 18px;
  fill: none;
  stroke: currentColor;
  stroke-width: 2;
  stroke-linecap: round;
  stroke-linejoin: round;
}

.rh-btn .rh-gh {
  fill: currentColor;
  stroke: none;
}

.rh-btn-primary {
  color: #ffffff;
  background-color: var(--rh-accent-solid-2);
  background-image: linear-gradient(135deg, var(--rh-accent-solid) 0%, var(--rh-accent-solid-2) 100%);
  box-shadow: 0 8px 22px rgba(180, 80, 26, 0.28);
}

.rh-btn-primary:hover {
  transform: translateY(-1px);
  box-shadow: 0 12px 28px rgba(180, 80, 26, 0.34);
}

.rh-btn-secondary {
  color: var(--rh-text);
  background: var(--rh-surface);
  border: 1px solid var(--rh-border);
}

.rh-btn-secondary:hover {
  border-color: var(--rh-accent-border);
  color: var(--rh-accent);
}

.rh-btn:focus-visible,
.rh-copy:focus-visible,
.rh a:focus-visible {
  outline: 2px solid var(--rh-accent);
  outline-offset: 2px;
}

/* Code panels */
.rh-code {
  overflow: hidden;
  border-radius: 14px;
  border: 1px solid rgba(148, 163, 184, 0.18);
  background: var(--rh-code-bg);
  box-shadow: var(--rh-shadow);
}

.rh-code-head {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
  padding: 10px 14px;
  background: var(--rh-code-head);
  border-bottom: 1px solid rgba(242, 166, 110, 0.22);
}

.rh-code-file {
  font-family: var(--vp-font-family-mono);
  font-size: 12px;
  color: #f2a66e; /* 8.9:1 on the code header */
}

.rh-dots {
  display: inline-flex;
  gap: 6px;
}

.rh-dots i {
  width: 10px;
  height: 10px;
  border-radius: 50%;
  background: rgba(255, 255, 255, 0.16);
}

.rh-code.rh-code-hero pre {
  font-size: 12.5px;
  line-height: 1.55;
}

.rh-code pre {
  margin: 0;
  padding: 16px 18px;
  overflow-x: auto;
  font-family: var(--vp-font-family-mono);
  font-size: 13.5px;
  line-height: 1.7;
  color: var(--rh-code-text);
}

.rh-code code {
  font-family: inherit;
  color: inherit;
  background: none;
  padding: 0;
}

.rh-line {
  display: inline-block;
  min-width: 100%;
  padding: 0 18px;
  margin: 0 -18px;
}

.rh-line.is-highlighted {
  background: rgba(196, 90, 30, 0.16);
  box-shadow: inset 3px 0 0 #f2a66e;
}

.rh-code :deep(.t-k) { color: #f2a66e; }   /* 9.0:1 */
.rh-code :deep(.t-t) { color: #ffd68a; }   /* 13.1:1 */
.rh-code :deep(.t-f) { color: #9ecbff; }   /* 10.7:1 */
.rh-code :deep(.t-a) { color: #9aa7bb; }   /* 7.4:1 */
.rh-code :deep(.t-p) { color: #9aa7bb; }
.rh-code :deep(.t-hl) {
  color: #ffffff;
  font-weight: 700;
  border-bottom: 2px solid #f2a66e;
}

.rh-copy {
  flex: none;
  padding: 4px 10px;
  border-radius: 6px;
  border: 1px solid rgba(242, 166, 110, 0.3);
  background: rgba(196, 90, 30, 0.16);
  color: #fbe3d0;
  font-size: 12px;
  font-weight: 600;
  cursor: pointer;
  transition: background 0.15s ease;
}

.rh-copy:hover {
  background: rgba(196, 90, 30, 0.3);
}

/* Requirements */
.rh-requirements {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 14px 28px;
  margin: 8px 0 0;
  padding: 16px 22px;
  border-radius: 14px;
  border: 1px solid var(--rh-border);
  background: var(--rh-surface-2);
}

.rh-strip-title {
  margin: 0;
  font-size: 13px;
  font-weight: 700;
  letter-spacing: 0.08em;
  text-transform: uppercase;
  color: var(--rh-accent);
}

.rh-requirements ul {
  display: flex;
  flex-wrap: wrap;
  gap: 12px 28px;
  margin: 0;
  padding: 0;
  list-style: none;
}

.rh-requirements li {
  display: flex;
  align-items: center;
  gap: 10px;
  font-size: 15px;
  color: var(--rh-text);
}

.rh-requirements svg {
  width: 20px;
  height: 20px;
  fill: none;
  stroke: var(--rh-accent);
  stroke-width: 1.8;
  stroke-linecap: round;
  stroke-linejoin: round;
}

.rh-requirements a,
.rh-text-link {
  color: var(--rh-accent);
  font-weight: 600;
  text-decoration: underline;
  text-decoration-color: var(--rh-accent-border);
  text-underline-offset: 3px;
}

.rh-requirements a:hover,
.rh-text-link:hover {
  text-decoration-color: currentColor;
}

.rh :not(pre) > code {
  padding: 2px 6px;
  border-radius: 5px;
  font-family: var(--vp-font-family-mono);
  font-size: 0.88em;
  color: var(--rh-text);
  background: var(--rh-accent-soft);
}

/* Sections */
.rh-section {
  margin-top: 88px;
}

.rh-section-head {
  margin-bottom: 28px;
}

.rh-kicker {
  display: inline-block;
  margin-bottom: 8px;
  font-size: 13px;
  font-weight: 700;
  letter-spacing: 0.08em;
  text-transform: uppercase;
  color: var(--rh-accent);
}

.rh-section h2 {
  margin: 0;
  font-size: clamp(26px, 3vw, 34px);
  line-height: 1.2;
  font-weight: 750;
  letter-spacing: -0.02em;
  color: var(--rh-text);
}

/* Quick start */
.rh-steps {
  display: grid;
  gap: 18px;
  margin: 0;
  padding: 0;
  list-style: none;
}

.rh-step {
  display: grid;
  grid-template-columns: minmax(0, 0.75fr) minmax(0, 1.25fr);
  gap: 24px;
  align-items: center;
  min-width: 0;
  padding: 22px;
  border-radius: 16px;
  border: 1px solid var(--rh-border);
  background: var(--rh-surface);
  box-shadow: var(--rh-shadow);
}

.rh-step .rh-code {
  min-width: 0;
  box-shadow: none;
}

.rh-step-head {
  display: flex;
  gap: 14px;
}

.rh-step-num {
  flex: none;
  display: grid;
  place-items: center;
  width: 34px;
  height: 34px;
  border-radius: 10px;
  color: #ffffff;
  background-color: var(--rh-accent-solid-2);
  background-image: linear-gradient(135deg, var(--rh-accent-solid) 0%, var(--rh-accent-solid-2) 100%);
  font-weight: 700;
}

.rh-step h3 {
  margin: 4px 0 6px;
  font-size: 17px;
  font-weight: 700;
  color: var(--rh-text);
}

.rh-step p {
  margin: 0;
  font-size: 14.5px;
  line-height: 1.55;
  color: var(--rh-muted);
}

/* Validation */
.rh-validation {
  display: grid;
  grid-template-columns: minmax(0, 0.9fr) minmax(0, 1.1fr);
  gap: 40px;
  align-items: center;
}

.rh-validation-copy p {
  margin: 16px 0 20px;
  font-size: 16px;
  line-height: 1.65;
  color: var(--rh-muted);
}

.rh-rule {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
  margin-bottom: 20px;
  padding: 12px 14px;
  border-radius: 12px;
  border: 1px solid rgba(242, 166, 110, 0.3);
  background: var(--rh-code-bg);
  box-shadow: inset 3px 0 0 #f2a66e;
}

.rh .rh-rule code {
  min-width: 0;
  padding: 0;
  overflow-wrap: anywhere;
  font-size: 13.5px;
  color: #fbe3d0; /* 14.6:1 on the code background */
  background: none;
}

/* Features */
.rh-features {
  display: grid;
  grid-template-columns: repeat(3, minmax(0, 1fr));
  gap: 18px;
  margin: 0 0 28px;
  padding: 0;
  list-style: none;
}

.rh-feature {
  padding: 22px;
  border-radius: 16px;
  border: 1px solid var(--rh-border);
  background: var(--rh-surface);
  transition: border-color 0.15s ease, transform 0.15s ease;
}

.rh-feature:hover {
  border-color: var(--rh-accent-border);
  transform: translateY(-2px);
}

.rh-feature-icon {
  display: inline-grid;
  place-items: center;
  width: 42px;
  height: 42px;
  margin-bottom: 14px;
  border-radius: 12px;
  background: var(--rh-accent-soft);
  color: var(--rh-accent);
}

.rh-feature-icon svg {
  width: 22px;
  height: 22px;
  fill: none;
  stroke: currentColor;
  stroke-width: 1.8;
  stroke-linecap: round;
  stroke-linejoin: round;
}

.rh-feature h3 {
  margin: 0 0 8px;
  font-size: 17px;
  font-weight: 700;
  color: var(--rh-text);
}

.rh-feature p {
  margin: 0;
  font-size: 14.5px;
  line-height: 1.6;
  color: var(--rh-muted);
}

/* Small screens */
@media (max-width: 960px) {
  .rh-hero-grid,
  .rh-validation {
    grid-template-columns: minmax(0, 1fr);
  }

  .rh-step {
    grid-template-columns: minmax(0, 1fr);
    gap: 16px;
  }

  .rh-features {
    grid-template-columns: repeat(2, minmax(0, 1fr));
  }
}

@media (max-width: 640px) {
  .rh {
    padding: 0 16px 72px;
  }

  .rh-hero {
    padding-top: 40px;
  }

  .rh-features {
    grid-template-columns: minmax(0, 1fr);
  }

  .rh-title {
    font-size: 34px;
    overflow-wrap: anywhere;
  }

  .rh-section {
    margin-top: 64px;
  }
}

@media (prefers-reduced-motion: reduce) {
  .rh-btn,
  .rh-feature {
    transition: none;
  }

  .rh-btn-primary:hover,
  .rh-feature:hover {
    transform: none;
  }
}
</style>
