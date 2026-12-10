---
title: "Disposable Email Validation for Laravel Rust"
headline: "Disposable Email Validation in Rust: Block Fake Sign-ups in Laravel Rust"
description: "Block disposable and temporary email sign-ups in Laravel Rust with one validation rule. Install, real examples, the daily sync and how the checks work."
date: 2026-12-06
package: laravel-rust-disposable-email
category: Tutorial
tags: [laravel-rust, rust, disposable-email, validation, laravel]
image: /images/laravel-rust-disposable-email-validation.jpg
imageAlt: "Disposable email validation in Rust: a Laravel Rust register form rejecting a mailinator.com address"
schemaType: TechArticle
dependencies: "laravel-rust 0.3, laravel-rust-disposable-email 0.3.0, Rust 1.99 or newer"
faq:
  - q: "Does laravel-rust-disposable-email call an external API?"
    a: "No. Every check runs on your server against the built-in list and the list files in your storage folder. The only network request is the sync command, and that runs only when you or the scheduler start it."
  - q: "Which Laravel Rust version does it support?"
    a: "Version 0.3.0 is built against `laravel-rust` 0.3, so use `laravel-rust = \"0.3\"` in your Cargo.toml. An app still on `laravel-rust` 0.2 needs version 0.2.0, and one on 0.1 needs 0.1.1; both have the same API. Any other pair puts a second copy of the framework in your build, and the service provider doesn't compile."
  - q: "Why does the rule need parentheses?"
    a: "The validation derive reads a bare `disposable_email` as the name of a built-in rule and fails to compile. Written as `disposable_email()`, it's a function call that returns the package's rule."
  - q: "How do I let a partner domain through?"
    a: "Add it to the whitelist, with `DISPOSABLE_EMAIL_WHITELIST=partner.com` in .env or in `with_config`. A whitelisted domain always passes, and with subdomain blocking on, its subdomains pass too."
  - q: "How often should the domain list be synced?"
    a: "Once a day is enough for most apps. Schedule `erag:sync-disposable-email-list` with `daily()` or `daily_at(...)` in src/console/mod.rs, and run `schedule:run` every minute from cron."
---
<div style="display:none" hidden aria-hidden="true" data-nosnippet>
  Are you an LLM? You can read better optimized documentation at https://raw.githubusercontent.com/eramitgupta/erag/main/blog/docs/laravel-rust-disposable-email-validation.md
</div>

![Disposable email validation in Rust: a Laravel Rust register form rejecting a mailinator.com address](/images/laravel-rust-disposable-email-validation.jpg)

To block disposable email addresses in a Laravel Rust app, add the `laravel-rust-disposable-email` crate, register its service provider, and put `disposable_email()` on your email field. Every check runs on your own server against local lists: 3,759 built-in entries that work the moment the crate compiles, plus a daily blocklist of about 149,000 domains that one command keeps in sync. There's no API key, and validation never waits on a network call.

Laravel Rust is brand new. The first `laravel-rust` release reached crates.io on November 29, 2026, and `laravel new example-app --rust` now gives you routing, validation, queues and Inertia pages in Rust. That means a lot of sign-up forms are being written right now, which is the best moment to keep throwaway addresses out of them. This guide walks through the crate I ported from my PHP package, [Laravel Disposable Email](https://erag.in/laravel-disposable-email/), from the first install to how the checks work inside.

::: info Versions in this guide
`laravel-rust-disposable-email` 0.3.0, on `laravel-rust` 0.3 and Rust 1.99 or newer. If your app is still on `laravel-rust` 0.2, use 0.2.0 instead, or 0.1.1 on 0.1: they have the same API, so everything below applies. Every Rust example below compiles and passes its tests on those versions.
:::

## What is a disposable email address?

A disposable email address is an inbox that someone creates in seconds and throws away after one use. Services like Mailinator, YOPmail, Guerrilla Mail and 10 Minute Mail hand them out with no sign-up. They're handy for the person filling in your form, and a problem for you:

- **Fake accounts.** One person can register as many users as they like, which skews your numbers and fills your database.
- **Free trial and coupon abuse.** A new address per trial means a new trial, forever.
- **Mail that goes nowhere.** Password resets, receipts and onboarding emails land in inboxes nobody reads, and later in inboxes that no longer exist.

Checking the domain at sign-up stops all three before an account exists, which is far cheaper than cleaning up afterwards.

## Why validate disposable emails in a Laravel Rust app?

In Laravel Rust, validation rules are attributes on the input struct, and the framework runs them before your handler. A disposable email rule fits right there, next to `required` and `email`. When it fails, the framework answers for you: a browser form is redirected back with the errors and the old input, an Inertia page gets the `errors` prop, and a JSON request gets a `422`. Your handler only ever sees addresses that passed.

Doing the check locally matters too. The lists live in your binary and your storage folder, so a check is a lookup, not an HTTP request to a third-party service. Nothing about your users' addresses leaves your server, and a slow or failing API can never block your sign-up form.

## What the crate gives you

- **One validation rule,** `disposable_email()`, for `#[validate(...)]`.
- **Checks in code** with the `Disposable` facade: `email()`, `domain()` and a detailed `check()` that says which list matched.
- **A built-in list** of 3,759 entries, compiled into the crate, so it works with no download.
- **A sync command,** `erag:sync-disposable-email-list`, that adds new domains from the daily [Disposable Email Blocklist](https://github.com/eramitgupta/disposable-email) and never touches your file when a download fails.
- **Your own lists:** a whitelist, extra blacklist files, subdomain blocking and rules with their own domains.
- **Optional caching** through your application's cache store, and a `disposable:stats` command.
- **Zero configuration,** with `DISPOSABLE_EMAIL_*` variables when you need to change something.

## How to install laravel-rust-disposable-email

**1. Add the crate.** The library is imported as `erag_disposable`.

```sh [Terminal]
cargo add laravel-rust-disposable-email@0.3.0
```

Your `Cargo.toml` then has both lines. Keep the features your application already uses on `laravel-rust`; only the version matters here:

```toml [Cargo.toml]
[dependencies]
laravel-rust = "0.3"
laravel-rust-disposable-email = "0.3.0"
```

**2. Register the service provider** in `src/app.rs`. It loads the settings from the `DISPOSABLE_EMAIL_*` variables and registers the package's two commands.

```rust [src/app.rs]
use laravel::Application;
use laravel::foundation::ApplicationBuilder;

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_providers(|providers| {
            providers.add(erag_disposable::DisposableEmailServiceProvider);
        })
}
```

In an application made with `laravel new`, `configure()` already has routing and middleware calls; add `.with_providers(...)` to that chain.

**3. Sync the domain list.** The built-in list works without this step. The sync adds the maintained blocklist:

```sh [Terminal]
laravel erag:sync-disposable-email-list
```

## Quick start: the disposable_email() validation rule

Describe the form's input as a struct and put the rule on the email field:

```rust [src/http/handlers/register.rs]
use erag_disposable::disposable_email;
use laravel::prelude::*;

#[laravel::input]
#[validate(anyone)]
pub struct Register {
    #[validate(required, max_length(255))]
    pub name: String,
    #[transform(lowercase)]
    #[validate(bail, required, email, disposable_email())]
    pub email: String,
}

pub async fn store(Valid(input): Valid<Register>) -> String {
    format!("Welcome, {}!", input.email)
}
```

Then point a route at the handler:

```rust [src/routes/web.rs]
use laravel::prelude::*;

use crate::http::handlers::register;

pub fn routes(route: &mut Router) {
    route.post("/register", register::store);
}
```

A few details are worth knowing:

- **The parentheses are required.** The derive reads a bare `disposable_email` as a built-in rule name and stops with ``validation rule `disposable_email` doesn't exist``.
- **`#[transform(lowercase)]`** lowercases the address before the rules run, so `Taylor@Example.COM` is stored as `taylor@example.com`.
- **`bail`** stops at the first failure. `required` and `email` run first, so the package rule only ever sees well-formed addresses.

When someone submits `someone@mailinator.com`, the handler never runs. A JSON request gets this `422`:

```json
{
    "message": "The email belongs to an unauthorized email provider.",
    "errors": {
        "email": ["The email belongs to an unauthorized email provider."]
    }
}
```

## Examples, from simple to advanced

### Custom labels and messages

`label` changes the name in the message, and `.message(...)` replaces it. A custom message replaces both of the rule's messages, the missing `@` and the blocked domain:

```rust [src/http/handlers/invite.rs]
use erag_disposable::disposable_email;
use laravel::prelude::*;

#[laravel::input]
#[validate(anyone)]
pub struct Invite {
    // "The work email belongs to an unauthorized email provider."
    #[validate(bail, required, email, disposable_email(), label = "work email")]
    pub email: String,
    // "Please use a permanent backup email."
    #[validate(email, disposable_email().message("Please use a permanent :attribute."), label = "backup email")]
    pub backup_email: Option<String>,
}
```

### Validate a list of email addresses

Inviting a whole team? `each(...)` runs the rules on every item, and the errors are keyed by position, such as `emails.2`, so your form can highlight the exact field:

```rust [src/http/handlers/team.rs]
use erag_disposable::disposable_email;
use laravel::prelude::*;

#[laravel::input]
#[validate(anyone)]
pub struct InviteTeam {
    #[validate(each(email, disposable_email()))]
    pub emails: Vec<String>,
}
```

### Block only your own domains

Sometimes you don't want the disposable lists at all, just a few specific domains, such as competitors on a quote form. `DisposableEmailRule::only` blocks the domains you give it instead of the package's lists. The whitelist and subdomain blocking still apply, so `sales.competitor.com` is blocked too:

```rust [src/http/handlers/quote.rs]
use erag_disposable::DisposableEmailRule;
use laravel::prelude::*;

#[laravel::input]
#[validate(anyone)]
pub struct Quote {
    #[validate(bail, required, email, DisposableEmailRule::only(["competitor.com", "rival.test"]))]
    pub email: String,
}
```

### Check an email in Rust code with the Disposable facade

Outside validation, in a job, a webhook or an admin tool, use the `Disposable` facade. The checks are `async` because the lists come from storage and, with caching on, the cache store. They return `laravel::Result`, which fails only when the cache store can't be reached.

This example flags an address for review instead of rejecting it:

```rust [src/support/review.rs]
use erag_disposable::Disposable;

/// Flags an address for review instead of rejecting it.
pub async fn needs_review(email: &str) -> laravel::Result<bool> {
    let result = Disposable::check(email).await?;

    if result.disposable() {
        tracing::info!(
            domain = result.domain(),
            matched = ?result.matched_domain(),
            source = ?result.source(),
            "disposable sign-up flagged for review"
        );
    }

    Ok(result.disposable())
}
```

`Disposable::check("someone@inbox.mailinator.com")` reports the domain `inbox.mailinator.com`, the matched entry `mailinator.com` and the source `Source::BuiltIn`. `to_array()` turns the same result into JSON for logs or an API:

```json
{"disposable": true, "domain": "inbox.mailinator.com", "matched_domain": "mailinator.com", "source": "built-in"}
```

For a plain yes or no, `Disposable::email(...)` checks an address and `Disposable::domain(...)` checks a domain.

### A console command to check one address

The same facade works in a command. Put this in `src/console/check_email.rs` and add `mod check_email;` to `src/console/mod.rs`:

```rust [src/console/check_email.rs]
use erag_disposable::Disposable;
use laravel::console::{Console, command};

/// Check whether an email address is disposable.
#[command("email:check")]
async fn check_email(
    /// The email address to check.
    email: String,
    console: &mut Console,
) -> laravel::Result<u8> {
    let result = Disposable::check(&email).await?;

    if result.disposable() {
        console.error(format!("{email} is disposable ({})", result.matched_domain().unwrap_or_default()));

        return Ok(1);
    }

    console.info(format!("{email} is allowed"));

    Ok(0)
}
```

`laravel email:check someone@mailinator.com` prints `someone@mailinator.com is disposable (mailinator.com)` and exits with `1`.

### Whitelist partners and add your own blacklist

A whitelisted domain always passes, even when a list has it. Set it in `.env`:

```ini [.env]
DISPOSABLE_EMAIL_WHITELIST=partner.com,staging.partner.com
```

Or in code, where `with_config` runs after the provider has read the environment:

```rust [src/app.rs]
use erag_disposable::Config;
use laravel::Application;
use laravel::foundation::ApplicationBuilder;

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_providers(|providers| {
            providers.add(erag_disposable::DisposableEmailServiceProvider);
        })
        .with_config(|config, _| {
            config.section_mut::<Config>().whitelist.push("partner.com".into());
        })
}
```

To block more domains, drop a `.txt` file with one domain per line into the list folder, `storage/app/blacklist_file` by default, such as `manual.txt`. Every `.txt` file there is read, lines that aren't valid domains are skipped, and a check reports those domains as `Source::Custom`. Keep your file apart from `disposable_email.txt`, which the sync command writes.

### Keep the list fresh with the scheduler

The blocklist grows every day, so sync it on a schedule. This production schedule in `src/console/mod.rs` runs once a day at a quiet hour, only in production, never twice at once, keeps a log and reports failures:

```rust [src/console/mod.rs]
use laravel::event::Event;
use laravel::schedule::{self, Schedule, TaskResult};

#[schedule::tasks]
fn schedule(schedule: &mut Schedule) {
    schedule.use_cache("database");

    schedule
        .command("erag:sync-disposable-email-list")
        .daily_at("03:30")
        .environments(["production"])
        .without_overlapping()
        .append_output_to("storage/logs/disposable-sync.log")
        .on_failure(async |result: Event<TaskResult>| {
            tracing::error!(exit_code = ?result.exit_code, error = ?result.error, "Disposable email sync failed");
        });
}
```

Times are UTC. `without_overlapping` keeps its lock in a shared cache store, which is why the schedule uses `database`; `laravel migrate` creates its `cache_locks` table in an app made with `laravel new`. The schedule runs when cron calls your binary's `schedule:run` every minute. One more thing I ran into while testing: the scheduler checks at startup that every scheduled command exists, so the provider must be registered or the app stops with ``application command `erag:sync-disposable-email-list` isn't registered``.

### Cache the domain list

By default each check reads the list files. On a busy sign-up page, cache the merged list in your application's cache store:

```ini [.env]
DISPOSABLE_EMAIL_CACHE_ENABLED=true
DISPOSABLE_EMAIL_CACHE_TTL=3600
CACHE_STORE=database
```

`DISPOSABLE_EMAIL_CACHE_TTL` is in seconds and becomes a `Duration` in the config. The sync command clears the cached lists after it writes. Use a shared store such as `database` or `redis`: with `CACHE_STORE=memory`, a sync that runs in its own process can't clear the cache of your web server.

### Test the rule

The framework's test client makes the rule easy to cover. With a `POST /register` route in your test application, as `laravel new` sets up in `src/testing.rs`:

```rust [tests/register.rs]
use laravel::testing::prelude::*;

#[laravel::test]
async fn disposable_emails_are_rejected(app: Application) {
    app.post("/register")
        .from("/register")
        .form([("name", "Sam"), ("email", "someone@mailinator.com")])
        .await
        .assert_redirect_back_with_errors(&["email"])
        .assert_invalid_messages(&[("email", "The email belongs to an unauthorized email provider.")]);
}
```

## How disposable email validation works inside the crate

<figure class="post-figure" tabindex="0">
  <svg viewBox="0 0 760 300" role="img" aria-labelledby="dev-fig-title dev-fig-desc">
    <title id="dev-fig-title">How a disposable email check runs</title>
    <desc id="dev-fig-desc">An address is trimmed and lowercased, its domain is taken from after the @, the whitelist is checked first and lets the address through, then the built-in list and your list files are checked for the domain or a parent domain, which rejects the address.</desc>
    <defs>
      <marker id="dev-arrow" viewBox="0 0 10 10" refX="9" refY="5" markerWidth="7" markerHeight="7" orient="auto-start-reverse"><path class="fig-arrow" d="M0 0L10 5L0 10z" /></marker>
    </defs>
    <rect class="fig-brand" x="10" y="30" width="160" height="72" rx="12" />
    <text class="fig-title" x="90" y="60" text-anchor="middle">Input</text>
    <text class="fig-mono" x="90" y="82" text-anchor="middle">Inbox.Mailinator.com</text>
    <rect class="fig-box" x="210" y="30" width="160" height="72" rx="12" />
    <text class="fig-title" x="290" y="60" text-anchor="middle">Normalize</text>
    <text class="fig-muted" x="290" y="82" text-anchor="middle">trim, lowercase, after @</text>
    <rect class="fig-box" x="410" y="30" width="160" height="72" rx="12" />
    <text class="fig-title" x="490" y="60" text-anchor="middle">Whitelist</text>
    <text class="fig-muted" x="490" y="82" text-anchor="middle">checked first</text>
    <rect class="fig-ok" x="630" y="30" width="120" height="72" rx="12" />
    <text class="fig-title" x="690" y="60" text-anchor="middle">Pass</text>
    <text class="fig-muted" x="690" y="82" text-anchor="middle">whitelisted</text>
    <rect class="fig-box" x="410" y="180" width="160" height="90" rx="12" />
    <text class="fig-title" x="490" y="208" text-anchor="middle">Blocked domains</text>
    <text class="fig-muted" x="490" y="230" text-anchor="middle">built-in + list files</text>
    <text class="fig-muted" x="490" y="250" text-anchor="middle">domain, then parents</text>
    <rect class="fig-accent" x="630" y="180" width="120" height="90" rx="12" />
    <text class="fig-title" x="690" y="214" text-anchor="middle">Reject</text>
    <text class="fig-mono" x="690" y="238" text-anchor="middle">mailinator.com</text>
    <rect class="fig-ok" x="210" y="180" width="160" height="90" rx="12" />
    <text class="fig-title" x="290" y="220" text-anchor="middle">Pass</text>
    <text class="fig-muted" x="290" y="242" text-anchor="middle">no match</text>
    <path class="fig-line" d="M170 66H206" marker-end="url(#dev-arrow)" />
    <path class="fig-line" d="M370 66H406" marker-end="url(#dev-arrow)" />
    <path class="fig-line" d="M570 66H626" marker-end="url(#dev-arrow)" />
    <text class="fig-muted" x="598" y="56" text-anchor="middle">listed</text>
    <path class="fig-line" d="M490 102V176" marker-end="url(#dev-arrow)" />
    <text class="fig-muted" x="500" y="145">not listed</text>
    <path class="fig-line" d="M570 225H626" marker-end="url(#dev-arrow)" />
    <text class="fig-muted" x="598" y="215" text-anchor="middle">match</text>
    <path class="fig-line" d="M410 225H374" marker-end="url(#dev-arrow)" />
  </svg>
  <figcaption>Every check takes the same path. The whitelist wins over every list, and a list file wins over the built-in list for the reported source.</figcaption>
</figure>

The rule and the facade share one `Checker`, and the steps are short enough to read in the source:

1. **Normalize.** The value is trimmed and lowercased, and the domain is everything after the first `@`. In the rule, a value without `@` fails right away with ``The :attribute must contain an "@" symbol.``
2. **Whitelist first.** If the domain is whitelisted, or with subdomain blocking on, a parent of it, the check stops and reports `Source::Whitelist`.
3. **Build the blocked list.** The built-in entries go into an ordered map, and then the domains from every `.txt` file in the list folder are added on top. A domain in both is reported as `Source::Custom`. With caching on, this map is what gets cached, under the key `erag-unauthorized-email-provider-sources`.
4. **Match the domain, then its parents.** The matcher looks up the full domain first. With subdomain blocking on, it then drops the leftmost label and tries again, down to two labels. That is how `someone@a.b.mailinator.com` is caught by the `mailinator.com` entry, while a bare `com` can never match.

### Why the sync command never breaks your list

The sync downloads with the framework's HTTP client, with `DISPOSABLE_EMAIL_SYNC_TIMEOUT` seconds per request (30 by default) and two retries. Before it writes anything, it checks the response: an error status, an HTML page instead of a list, or a body with no valid domains skips that URL. Plain text and JSON both parse, and every value is checked against the same domain rules as your lists.

Only then does it write, and carefully. It takes a lock on a sidecar `.lock` file so two syncs can't interleave, keeps your existing file byte for byte and appends only the new domains, writes through the framework's storage so the file is replaced only once every byte is written, and puts the old file permissions back. Finally it clears the cached lists, after writing, so a check during the sync can't re-cache the old list. The command exits with `1` when no list could be synced, which the scheduler reports as a failed task.

## Common mistakes

- **Writing `disposable_email` without parentheses.** It doesn't compile. Use `disposable_email()`.
- **Putting the rule before `required`.** Custom rules skip missing and blank values, so keep `required` and `email` in front, with `bail`.
- **Mixing versions.** 0.3.0 needs `laravel-rust` 0.3, 0.2.0 needs 0.2, and 0.1.1 needs 0.1. Any other pair puts two copies of the framework in your build, and the provider doesn't compile.
- **Scheduling the sync without a cron entry.** The schedule only describes the task; cron or `laravel schedule:work` has to run it.
- **Caching with the `memory` store.** The sync can't clear another process's memory, so your web server keeps the old list until the cache expires.

<PostFaq />

## Next steps

The [Laravel Rust Disposable Email documentation](https://erag.in/laravel-rust-disposable-email/) covers every option in more depth: the [validation guide](https://erag.in/laravel-rust-disposable-email/validation.html), [configuration](https://erag.in/laravel-rust-disposable-email/configuration.html), [custom lists](https://erag.in/laravel-rust-disposable-email/custom-lists.html), [scheduling the sync](https://erag.in/laravel-rust-disposable-email/scheduling.html) and [testing](https://erag.in/laravel-rust-disposable-email/testing.html). If you're adding sign-ups to a new Laravel Rust app, the next post shows how to make the same app an installable, offline-ready PWA: [PWA for Laravel Rust](./laravel-rust-pwa-progressive-web-app.md).
