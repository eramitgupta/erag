---
title: "Custom Domain Blacklist"
description: "Block extra domains in Laravel by adding one-domain-per-line .txt files to the blacklist_file directory that the disposable email checks read."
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
  Are you an LLM? You can read better optimized documentation at https://raw.githubusercontent.com/eramitgupta/erag/main/laravel-disposable-email/docs/domains/blacklist.md
</div>

# Custom Blacklist

Add your own blacklist file when you see signups from a throwaway domain that is not on the bundled or synced lists yet, or when you want to block domains for your own reasons, such as a reseller or an old brand. No code change is needed: drop a text file in a folder and the package picks it up on the next check.

## Where the files go

The `blacklist_file` config key is a directory, despite its name:

```php
// config/disposable-email.php
'blacklist_file' => storage_path('app/blacklist_file'),
```

The package reads every file ending in `.txt` directly inside that directory. Subfolders are not read. The [sync command](./sync.html) writes its files to the same place, so manual and synced files sit side by side.

## Full example

Create `storage/app/blacklist_file/custom.txt`:

```text
abakiss.com
user@fakemail.org
TrashBox.io
# old entries below
*.wildcard.test
```

Each line is trimmed and lowercased. If a line contains `@`, only the part after it is used. A line is kept only when it looks like a plain domain: letters, digits, dots, and dashes, ending in a dot and at least two letters. Everything else is skipped without an error.

From the file above, three domains are loaded: `abakiss.com`, `fakemail.org`, and `trashbox.io`. The comment line and the wildcard line are skipped.

## What you get back

```php
use EragLaravelDisposableEmail\Facades\Disposable;

Disposable::check('person@abakiss.com')->toArray();
// ['disposable' => true, 'domain' => 'abakiss.com', 'matched_domain' => 'abakiss.com', 'source' => 'custom']
```

Validation with `disposable_email` now fails for these domains with "The email belongs to an unauthorized email provider." Run `php artisan disposable:stats` and check the **Custom blacklist domains** row to confirm the count.

## Common mistakes

- **Wrong file extension.** Only `.txt` files are read. `custom.csv` or `custom.text` is ignored.
- **Wildcards and comments.** `*.example.com` is not a pattern. It is skipped. List the parent domain instead and keep `block_subdomains` on. Lines with text after the domain, such as `example.com # spam`, are skipped too. Put comments on their own line.
- **Unicode domains.** Only ASCII names match the format check. Write internationalized domains in their `xn--` form.
- **The file is missing after deploy.** Laravel's default `storage/app/.gitignore` ignores everything in that folder, so a file you created locally is not in your repository. Create it as part of your deploy, or point `blacklist_file` to a folder you track in Git.
- **Changes do not apply.** With `cache_enabled` on, the old list is served until the cache expires. Clear it as shown on the [Caching](../advanced/cache.html) page. If you ran `php artisan config:cache`, run it again after changing `blacklist_file`.
- **A listed domain still passes.** The whitelist is checked first. Remove the domain from `whitelist` if it should be blocked.

## Related pages

- [Remote Sync](./sync.html)
- [Whitelist](./whitelist.html)
- [Package Stats](./stats.html)
