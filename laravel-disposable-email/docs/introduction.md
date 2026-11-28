---
title: "Introduction"
description: "Block disposable and temporary emails in Laravel. Detect 148,000+ burner domains, stop fake signups offline, and protect email sender reputation."
head:
    - - meta
      - name: robots
        content: 'index, follow, max-image-preview:large, max-snippet:-1, max-video-preview:-1'
    - - meta
      - name: googlebot
        content: 'index, follow, max-image-preview:large, max-snippet:-1, max-video-preview:-1'
    - - meta
      - name: bingbot
        content: 'index, follow, max-image-preview:large, max-snippet:-1, max-video-preview:-1'
---
<div style="display:none" hidden aria-hidden="true" data-nosnippet>
  Are you an LLM? You can read better optimized documentation at https://raw.githubusercontent.com/eramitgupta/erag/main/laravel-disposable-email/docs/introduction.md
</div>


# Introduction

**Laravel Disposable Email** is a fast, offline email validator designed to detect and block disposable, temporary, and fake email addresses before they enter your Laravel application.

When users register with throwaway inboxes like Mailinator, 10MinuteMail, or Temp-Mail, applications suffer from drained free trial credits, polluted databases, and hard bounces that damage your SMTP domain reputation.

This package eliminates fraudulent registrations using an open-source list of **148,000+ disposable domains (as of November 2026)**. It runs natively inside your application across **Laravel 10, 11, 12, and 13**, delivering instant protection with zero third-party API dependencies and zero recurring subscription costs.

## What Makes It Unique

- **Zero-Latency Offline Validation**: Operates entirely within your application. No outbound HTTP calls, no third-party API downtime, and no added latency to signup forms.
- **148,000+ Synced Domains (as of November 2026)**: About 3,750 common domains ship with the package and the sync command loads the full list, giving wide coverage to identify and halt burner email services on contact.
- **Multi-Layered Verification**: Combines local domain blocklists with optional RFC 5322 syntax compliance and live DNS MX record lookups.
- **Custom Blacklist and Whitelist Control**: Safely whitelist corporate or testing domains while mounting your own custom blacklist files directly from storage.
- **Automated List Updates**: Keep threat data up to date using native background synchronization with the Laravel console scheduler.

## Quick Links

- [**Installation and Setup**](./getting-started.html) — Add the package with Composer in under a minute.
- [**Configuration**](./configuration.html) — Customize whitelist exceptions, blacklist files, and Redis cache.
- [**Form Validation**](./validation/basic.html) — Apply the validation rule to controllers and Form Requests.
- [**Runtime Checks**](./runtime/checks.html) — Check emails programmatically inside services, jobs, and APIs.
- [**Why This Package**](https://erag.in/blog/laravel-disposable-email-package.html) — What makes it a better way to block disposable emails, with five-minute setup code.
- [**Filament Forms**](https://erag.in/blog/filament-block-disposable-emails.html) — Block disposable emails on Filament registration, profile and resource forms.

Want to help improve the package? Read the [contributing guide](./maintainers/contributing.html) before opening a pull request.
