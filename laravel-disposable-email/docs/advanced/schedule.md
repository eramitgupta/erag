---
title: "Schedule Blacklist Syncing"
description: "Automate daily disposable email domain list syncing using Laravel Task Scheduler and artisan commands to keep spam defenses always updated."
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
  Are you an LLM? You can read better optimized documentation at https://raw.githubusercontent.com/eramitgupta/erag/main/laravel-disposable-email/docs/advanced/schedule.md
</div>

# Schedule Sync

Schedule the sync command so your local copy of the remote list stays current without anyone running it by hand. The maintained list is updated daily, so a daily schedule is usually enough.

## Laravel 11 and newer

Add the command to `routes/console.php`:

```php
use Illuminate\Support\Facades\Schedule;

Schedule::command('erag:sync-disposable-email-list')
    ->daily()
    ->withoutOverlapping()
    ->appendOutputTo(storage_path('logs/disposable-sync.log'));
```

## Laravel 10

Add it to the `schedule()` method in `app/Console/Kernel.php`:

```php
use Illuminate\Console\Scheduling\Schedule;

protected function schedule(Schedule $schedule): void
{
    $schedule->command('erag:sync-disposable-email-list')
        ->daily()
        ->withoutOverlapping();
}
```

Laravel also supports `hourly()`, `weekly()`, `dailyAt('03:00')`, and other frequencies.

## Make sure the scheduler runs

The schedule only runs if your server calls Laravel's scheduler every minute. Add this cron entry for the user that owns the app:

```text
* * * * * cd /path-to-your-project && php artisan schedule:run >> /dev/null 2>&1
```

Locally, run `php artisan schedule:work` instead.

## What you get back

`php artisan schedule:list` shows the command and its next run time. After a run, the log file from the example contains the normal sync output, for example:

```text
Fetching: https://raw.githubusercontent.com/eramitgupta/disposable-email/main/disposable_email.txt
No new domains found in [...]. ... is already up to date.

Sync complete. Synced: 1. Failed: 0.
```

The command exits with code 1 when no source synced, so you can react to failures:

```php
Schedule::command('erag:sync-disposable-email-list')
    ->daily()
    ->onFailure(function () {
        logger()->error('Disposable email list sync failed.');
    });
```

The sync updates the [blacklist files](../domains/blacklist.html) in your application storage and clears the package cache when it finishes.

## Common mistakes

- **Using `onOneServer()` with local storage.** Each server reads its own `blacklist_file` directory. With `onOneServer()`, only one server gets the new list. Run the task on every server, or keep the files on shared storage.
- **Running the sync as a different user.** If cron runs as `root` and the app runs as `www-data`, later runs may not be able to write to the folder. Run the scheduler as the app user.
- **No cron entry.** Nothing in `routes/console.php` runs without `schedule:run`. Check with `php artisan schedule:list` and your cron logs.
- **Hourly sync for a daily list.** Running more often does no harm, since unchanged runs leave the file alone, but it sends more requests than needed.

## Related pages

- [Remote Sync](../domains/sync.html)
- [Caching](./cache.html)
- [Sync and Cache Help](../help/sync-cache.html)
