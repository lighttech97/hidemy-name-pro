<h1 align="center">Hidemy Name Pro - People-Search Removal and Privacy Tracking Tool for Windows 10/11</h1>

<p align="center"><i>Hidemy Name Pro removes your name, phone number and home address from people-search sites and data brokers, then tracks every removal request until the listing is gone. This page documents the removal engine, configuration paths, CLI flags and troubleshooting steps for Windows administrators and privacy-conscious power users.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-2b8a3e?style=flat&labelColor=24292e" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0969da?style=flat&logo=windows&logoColor=white&labelColor=24292e" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6f42c1?style=flat&labelColor=24292e" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-0a65c2?style=flat&labelColor=24292e" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026.1-1f6feb?style=flat&labelColor=24292e" alt="Version 2026.1"></p>

<p align="center"><img src="./assets/cover.png" alt="Hidemy Name Pro on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://lighttech97.github.io/hidemy-name-pro/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## Table of Contents

<p align="center"><a href="#overview">Overview</a> &nbsp;|&nbsp; <a href="#requirements">Requirements</a> &nbsp;|&nbsp; <a href="#key-features">Key Features</a> &nbsp;|&nbsp; <a href="#configuration">Configuration</a> &nbsp;|&nbsp; <a href="#backend-comparison">Backend Comparison</a> &nbsp;|&nbsp; <a href="#keyboard-shortcuts">Keyboard Shortcuts</a> &nbsp;|&nbsp; <a href="#command-line-options">Command-Line Options</a> &nbsp;|&nbsp; <a href="#troubleshooting">Troubleshooting</a> &nbsp;|&nbsp; <a href="#faq">FAQ</a> &nbsp;|&nbsp; <a href="#notes">Notes</a></p>

## Overview

Hidemy Name Pro is a Windows desktop application that automates opt-out and deletion requests against people-search sites and data brokers. It matches your identity profile against broker listings, submits removal workflows, and polls each broker until the record disappears.

### What It Does

The app maintains a local identity profile (legal name, aliases, phone numbers, addresses), queries supported brokers, and files removal requests on your behalf. Every request is written to a tracker with status, timestamp, and broker response code so you can audit progress.

### Who It Is For

Privacy-conscious home users, IT admins managing their own exposure, and anyone who has received spam, doxxing attempts, or unwanted mail after their details circulated through data brokers. No scripting knowledge is required, but the CLI and config files are exposed for automation.

### What Ships in the Build

The installer bundles the removal engine, a system-tray helper, a headless CLI binary (`hmncli.exe`), the broker catalog, and a local SQLite tracker database. Brokers are updated through a signed catalog channel independent of app updates.

## Requirements

| Spec | Minimum | Recommended |
|------|---------|-------------|
| OS | Windows 10 21H2 (x64) | Windows 11 23H2 (x64) |
| CPU | Dual-core 1.8 GHz | Quad-core 2.5 GHz or better |
| RAM | 4 GB | 8 GB |
| Display | 1280x720, 100% scaling | 1920x1080, 125% scaling |
| Storage | 350 MB free | 1 GB free (tracker DB and logs) |
| Network | Outbound HTTPS 443 | Outbound HTTPS 443 with no content-inspection proxy |
| Broker catalog | Bundled snapshot | Auto-updated signed catalog |

## Key Features

* **Broker Matching** , cross-references your identity profile against the bundled catalog and flags every matching listing with a broker ID.
* **Removal Submission** , files opt-out requests per broker using that broker's required form or endpoint, with per-request retries and backoff.
* **Listing Tracker** , writes each request to a local SQLite database and polls the broker until the record is confirmed gone or marked failed.
* **Identity Profiles** , supports multiple profiles with aliases, prior addresses and phone numbers so historical listings are caught.
* **Signed Catalog Updates** , refreshes the broker catalog through a signed channel without reinstalling the application.
* **Tray Helper** , runs background polls from the system tray and posts a toast when a listing transitions to removed.
* **Headless CLI** , exposes `hmncli.exe` for scheduled batch submissions, status queries and JSON export for SIEM ingestion.
* **Audit Export** , exports tracker history as CSV or JSON with per-broker timestamps and response codes.

## Configuration

### Configuration files and folders

| Path | Purpose |
|------|---------|
| `%LOCALAPPDATA%\HideMyNamePro\config.json` | Primary app config, keybinds, tray behavior |
| `%LOCALAPPDATA%\HideMyNamePro\tracker.db` | SQLite database of listings and removal requests |
| `%LOCALAPPDATA%\HideMyNamePro\logs\` | Rolling logs (`app.log`, `cli.log`, `catalog.log`) |
| `%APPDATA%\HideMyNamePro\profiles\` | Encrypted identity profiles, one file per profile |
| `%PROGRAMDATA%\HideMyNamePro\catalog\` | Machine-wide signed broker catalog and metadata |
| `%PROGRAMDATA%\HideMyNamePro\updates\` | Staged update packages and channel markers |

### Key settings

| Setting | Default | Notes |
|---------|---------|-------|
| `autoStart` | `false` | Launch tray helper at sign-in |
| `trayBehavior` | `minimize` | Options: `minimize`, `close`, `ask` |
| `updateChannel` | `stable` | Options: `stable`, `beta`, `pinned` |
| `catalogRefreshHours` | `24` | Hours between signed catalog polls |
| `logLevel` | `info` | Options: `error`, `warn`, `info`, `debug`, `trace` |
| `telemetryOptIn` | `false` | Sends anonymous crash counters only |
| `trackerPollMinutes` | `180` | Minutes between listing re-checks |
| `proxyMode` | `system` | Options: `system`, `direct`, `manual` |

## Backend Comparison

| Removal Backend | Request Path | Avg. Submission Latency | Concurrency | Best For |
|----------------|--------------|-------------------------|-------------|----------|
| Direct Form POST | Broker opt-out URL | 1.4 s per broker | 8 workers | Brokers with stable HTML forms |
| Email Opt-Out | Broker abuse inbox | 2.1 s per broker | 4 workers | Brokers that require written consent |
| CAPTCHA Relay | Broker form + relay service | 6.8 s per broker | 2 workers | Brokers fronted by CAPTCHA |
| Manual Queue | User-completed checklist | n/a (user-gated) | 1 | Brokers with no automation path |

Pick Direct Form POST for the fastest throughput on supported brokers, CAPTCHA Relay when automation is blocked but you still want submission, and Manual Queue for the small set of brokers that require handwritten or notarized requests.

## Keyboard Shortcuts

| Action | Shortcut |
|--------|----------|
| Open main window from tray | `Ctrl+Alt+H` |
| Start scan of a selected profile | `F5` |
| Submit all pending removal requests | `Ctrl+Enter` |
| Open listing tracker | `Ctrl+T` |
| Open identity profiles | `Ctrl+P` |
| Copy selected broker URL to clipboard | `Ctrl+Shift+C` |
| Export tracker to CSV | `Ctrl+E` |
| Toggle tray notifications | `Ctrl+Shift+M` |
| Open logs folder | `Ctrl+Shift+L` |
| Cancel current scan | `Esc` |

## Command-Line Options

| Flag | Argument | Purpose |
|------|----------|---------|
| `--profile` | profile name | Selects the identity profile for the operation |
| `--scan` | none | Runs broker matching without submitting requests |
| `--submit` | none | Submits pending removal requests for matched listings |
| `--status` | broker ID or `all` | Prints tracker state for one broker or all |
| `--export` | `csv` or `json` path | Writes tracker history to the given path |
| `--catalog-refresh` | none | Forces a signed catalog refresh before running |
| `--log-level` | `error`..`trace` | Overrides `logLevel` for this invocation |
| `--timeout` | seconds | Caps per-broker HTTP timeout (default 30) |

```
hmncli.exe --profile work --catalog-refresh --submit --status all --export json C:\reports\tracker.json
```

| Exit Code | Meaning |
|-----------|---------|
| `0` | Success, no pending failures |
| `2` | Completed with per-broker failures (see tracker) |
| `3` | Profile or catalog unavailable |
| `4` | Network or proxy error |
| `5` | Authentication required for a broker |

## Troubleshooting

### Catalog refresh fails with signature error

The signed catalog fails to verify, usually after a proxy intercepts TLS.

1. Confirm `proxyMode` in `config.json` matches your environment (`system` or `manual`).
2. Add `*.hidemynamepro.example` and the catalog CDN host to any TLS-inspection exclusion list.
3. Run `hmncli.exe --catalog-refresh --log-level debug` and inspect `%LOCALAPPDATA%\HideMyNamePro\logs\catalog.log` for the failing host.
4. If the machine uses a corporate root CA, import it into the Windows Trusted Root store before retrying.

### Listings stuck in "Submitted" for weeks

Brokers accepted the submission but never confirmed deletion, so the tracker keeps polling.

1. Open the tracker, right-click the stuck listing, and choose **Show broker response** to read the recorded status.
2. If the broker requires email confirmation, verify the inbox linked to that profile is reachable.
3. Lower `trackerPollMinutes` temporarily and force a re-check via `hmncli.exe --status <broker-id>`.
4. For brokers marked Manual Queue, complete the checklist entry so the tracker can close the request.

### Tray helper consumes CPU on idle

The helper is polling more brokers than intended, or a profile contains a very large alias set.

1. Raise `trackerPollMinutes` to reduce poll frequency.
2. Trim unused aliases and prior addresses from the profile; each alias multiplies broker queries.
3. Confirm the catalog channel is not stuck in a refresh loop by checking `catalog.log` timestamps.
4. Restart the tray helper from the Start menu after saving the profile.

### CLI exits with code 5 after a catalog update

A newly added broker requires a signed consent step not yet completed under the current profile.

1. Open the main window and select the affected profile.
2. Complete the consent prompt shown for that broker under **Profiles > Consents**.
3. Re-run the same `hmncli.exe` command; the consent is stored in the tracker DB.
4. If the prompt does not appear, force a profile reload with `--profile <name> --scan`.

## FAQ

### Can I submit removal requests for a family member's profile?

Yes, create a separate identity profile per person under `%APPDATA%\HideMyNamePro\profiles\`. Each profile has its own tracker rows, consents and CLI selection via `--profile`.

### Does the tracker keep polling a broker after a listing is removed?

No, confirmed removals move to a closed state and stop polling. Re-appearance detection only triggers if the same broker republishes a matching record and re-uses the trackable listing ID.

### Can I run removals on a schedule without keeping the window open?

Yes, the tray helper and `hmncli.exe --submit` both work headless. Schedule the CLI with Task Scheduler using the account that owns the profile, and set exit code `2` as the failure threshold for your alerting.

## Notes

HideMy Name Pro is a Windows application; Windows 10 and Windows 11 are trademarks of Microsoft Corporation. Broker names, catalog hosts and third-party services referenced here belong to their respective owners and are listed only to document supported removal targets and behavior.