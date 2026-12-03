# Laravel PWA for Rust Docs

This repository contains the documentation site for **Laravel PWA for Rust**.

## About

Laravel PWA for Rust is a Laravel for Rust package that makes an application an installable Progressive Web App.

It includes:

- a web app manifest at `/manifest.json`, with icons, screenshots and shortcuts
- the head tags: `theme-color`, the Apple web app tags, favicons and the manifest link
- a service worker at `/sw.js` with versioned caches and an update prompt
- an offline page that you can override
- an install button, and an Add to Home Screen hint on iPhone and iPad
- the `erag:update-manifest` command

## Documentation

Docs link: [Laravel PWA for Rust Documentation](https://erag.in/laravel-rust-pwa/)

## Main package repository

Package link: [eramitgupta/laravel-rust-pwa](https://github.com/eramitgupta/laravel-rust-pwa)

Crate: [laravel-rust-pwa on crates.io](https://crates.io/crates/laravel-rust-pwa)

## Local development

```bash
npm install
npm run dev
```

## Build

```bash
npm run build
```
