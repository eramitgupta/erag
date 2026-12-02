# Laravel Disposable Email for Rust Docs

This repository contains the documentation site for **Laravel Disposable Email for Rust**.

## About

Laravel Disposable Email for Rust is a Laravel for Rust package that detects and blocks temporary, disposable and throwaway email addresses.

It includes:

- a built-in list of disposable domains
- the `disposable_email()` validation rule
- the `Disposable` facade for checks in code
- the `erag:sync-disposable-email-list` and `disposable:stats` commands
- custom blacklists, a whitelist and subdomain blocking
- optional caching

## Documentation

Docs link: [Laravel Disposable Email for Rust Documentation](https://erag.in/laravel-rust-disposable-email/)

## Main package repository

Package link: [eramitgupta/laravel-rust-disposable-email](https://github.com/eramitgupta/laravel-rust-disposable-email)

Crate: [laravel-rust-disposable-email on crates.io](https://crates.io/crates/laravel-rust-disposable-email)

## Local development

```bash
npm install
npm run dev
```

## Build

```bash
npm run build
```
