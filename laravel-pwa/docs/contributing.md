---
title: "Contributing Guide"
description: "Report bugs and send pull requests to erag/laravel-pwa: clone the repo, run composer lint with Laravel Pint, test in a Laravel app and follow PSR-12."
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
  Are you an LLM? You can read better optimized documentation at https://raw.githubusercontent.com/eramitgupta/erag/main/laravel-pwa/docs/contributing.md
</div>

# Contributing

Contributions to `erag/laravel-pwa` are welcome, from a clear bug report to a pull request. This page explains what to include in an issue, how to work on the code locally, and what the repository checks before a pull request can be merged.

## Reporting Issues

If you find a bug or think a configuration setting is missing, check active issues or open a new one on GitHub:

[github.com/eramitgupta/laravel-pwa/issues](https://github.com/eramitgupta/laravel-pwa/issues)

Please share:
- Steps to reproduce
- What you expected and what happened instead
- Laravel and PHP versions
- Browser details and console log outputs (enable `debug => true` to log PWA activities)
- Your `manifest` array from `config/pwa.php`, and whether the site runs over HTTPS

Many reports turn out to be setup problems, so check these first: the site is on HTTPS or `localhost`, `php artisan erag:update-manifest` was run after changing the config, and both directives are in the layout. [Blade Directives](./directives.html) and [Install Prompt and Offline Support](./install-prompt.html) list the usual causes.

## Development Setup

```bash
git clone https://github.com/eramitgupta/laravel-pwa.git
cd laravel-pwa
composer install
```

The package has no test suite of its own, so try your change in a real Laravel app. A Composer path repository points the app at your local clone:

```json
{
    "repositories": [
        { "type": "path", "url": "../laravel-pwa" }
    ]
}
```

Then run `composer require erag/laravel-pwa:@dev` in the app, publish the files with `php artisan erag:install-pwa`, and test in a browser.

### Coding Standards

- Follow the [PSR-12](https://www.php-fig.org/psr/psr-12/) PHP coding standards.
- Format the code with Laravel Pint before you push:

```bash
composer lint
```

This runs `pint --parallel`. On every push and pull request to `main`, a GitHub Actions job runs `vendor/bin/pint --test` on PHP 8.1. If it finds style issues, the job fails and a comment is added to the pull request asking you to run `composer lint`.

- Write descriptive commit messages.

## Submitting Pull Requests

1. Fork the repository and create a branch.
2. Code your changes.
3. Test your changes locally on a secure (HTTPS) sandbox site, or on `localhost`.
4. Run `composer lint`.
5. Squash your commits into one clean commit and submit a PR with a description.

If you change what a command prints, a config key, or the HTML the directives output, mention it in the PR so the docs can be updated, for example the [Configuration](./configuration.html) page.

## License

MIT License © [eramitgupta](https://github.com/eramitgupta)
