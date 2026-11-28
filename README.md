<h1 align="center">Drake Tax 2026 - Professional Tax Preparation Suite on Windows 10/11</h1>

<p align="center"><i>Drake Tax 2026 is the Windows desktop environment for preparing, calculating, and e-filing individual and business returns from a single workflow. This page documents the system requirements, configuration paths, shortcuts, CLI flags, and troubleshooting steps that preparers and IT admins need before and after deployment.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-166534?style=flat" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1668b0?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-8957e5?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-4c9a2a?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-v1.0-44cc11?style=flat" alt="Release v1.0"></p>

<p align="center"><img src="./assets/cover.png" alt="Drake Tax 2026 on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://robertomoore.github.io/drake-tax-2026/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## Table of Contents

<p align="center"><a href="#overview">Overview</a> &nbsp;|&nbsp; <a href="#requirements">Requirements</a> &nbsp;|&nbsp; <a href="#key-features">Key Features</a> &nbsp;|&nbsp; <a href="#configuration">Configuration</a> &nbsp;|&nbsp; <a href="#return-type-comparison">Return Type Comparison</a> &nbsp;|&nbsp; <a href="#keyboard-shortcuts">Keyboard Shortcuts</a> &nbsp;|&nbsp; <a href="#command-line-options">Command-Line Options</a> &nbsp;|&nbsp; <a href="#troubleshooting">Troubleshooting</a> &nbsp;|&nbsp; <a href="#faq">FAQ</a> &nbsp;|&nbsp; <a href="#notes">Notes</a></p>

## Overview

Drake Tax 2026 installs as a Windows desktop application with a local return database, a shared preparer data store, and background communication agents for e-file transmission and update retrieval. The sections below cover deployment prerequisites and operational details.

### What It Does

Drake Tax 2026 accepts client demographic and financial data, applies current-year federal and state calculations for credits and deductions, and generates e-fileable returns. The same workspace carries a return from data entry through calculation, review, and electronic transmission.

### Who It Is For

Licensed tax preparers, CPA firms, enrolled agents, and seasonal storefront offices running multiple workstations against a shared data directory. IT administrators manage installation, user accounts, backup paths, and e-file transmission settings, so those topics are documented here rather than in the client-facing UI.

### What Ships in the Build

The installer places the main return preparation executable, the e-file transmission agent, the update retriever, a data conversion/import helper, and a set of diagnostic utilities for rebuilding local indexes. No separate runtime or database engine install is required.

## Requirements

| Spec | Minimum | Recommended |
| --- | --- | --- |
| OS | Windows 10 version 21H2 (64-bit) | Windows 11 22H2 or later |
| CPU | 2.0 GHz dual-core | 3.0 GHz quad-core or better |
| RAM | 8 GB | 16 GB (multi-user return access) |
| Display | 1366 x 768, 100% scaling | 1920 x 1080, 125% scaling |
| Storage | 8 GB free, SSD | 20 GB free on SSD, separate data drive |
| Network | Wired or Wi-Fi for e-file and updates | Wired LAN to a shared data folder |

## Key Features

* **Multi-form Return Processing** , loads federal and state forms for 1040, 1065, 1120, 1120S, and 1041 within one client file.
* **Client Data Import** , pulls prior-year data and structured client files into the current return without manual re-entry.
* **Credit and Deduction Calculation** , recalculates dependent credits, education credits, and itemized deductions as line items change.
* **Federal and State E-File** , submits electronically and tracks acknowledgment status per return and per state.
* **Shared Data Directory** , lets multiple preparers open and work on returns from a common server path.
* **Print and PDF Output** , exports client copies and filing copies with preparer and firm headers.
* **Bank and Payment Integration** , configures refund direct deposit and balance-due payment instructions.
* **Diagnostic and Rebuild Utilities** , repairs local indexes and re-indexes the client database when search or open operations slow down.

## Configuration

| Path | Purpose |
| --- | --- |
| `%LOCALAPPDATA%\DrakeTax\2026\Config` | Per-user UI preferences, window layout, and last-opened client state |
| `%APPDATA%\DrakeTax\2026\Settings` | Per-user calculation defaults, print layouts, and e-file contact profile |
| `%PROGRAMDATA%\DrakeTax\2026\Data` | Shared return database and client data store for multi-user offices |
| `%PROGRAMDATA%\DrakeTax\2026\EFile` | Outbound e-file queue, transmission logs, and acknowledgment receipts |
| `%PROGRAMDATA%\DrakeTax\2026\Updates` | Downloaded update packages and rollback snapshots |
| `%PROGRAMDATA%\DrakeTax\2026\Logs` | Application, transmission, and retriever diagnostic logs |

| Setting | Default | Notes |
| --- | --- | --- |
| Update channel | Production | Switch to Early for pre-release builds; takes effect on next launch |
| Auto-check updates | Enabled | Checks at startup and every 4 hours; disable only for locked-down offices |
| Data directory path | `%PROGRAMDATA%\DrakeTax\2026\Data` | Change only during off-hours; all clients must be closed first |
| E-file transmission mode | Automatic | Manual queues returns until the preparer presses Send |
| Log level | Info | Raise to Verbose for transmission failures; logs grow quickly |
| Backup retention | 30 days | Increase to 90 for seasonal firms; backups write to the Updates folder sibling |
| Telemetry | On (anonymous) | Disable for strict privacy policies; has no effect on calculations |

## Return Type Comparison

| Return Type | Forms Supported | Typical Processing Time | E-File Supported | Best For |
| --- | --- | --- | --- | --- |
| 1040 Individual | 1040, schedules, state add-ons | 8 to 20 min per return | Federal and state | Retail storefront preparers |
| 1065 Partnership | 1065, K-1 generation | 15 to 40 min per return | Federal and state | Small partnership practices |
| 1120 C-Corp | 1120, schedules, M-1 | 20 to 45 min per return | Federal and state | Corporate tax departments |
| 1120S S-Corp | 1120S, K-1 generation | 18 to 40 min per return | Federal and state | S-corp focused firms |
| 1041 Estate and Trust | 1041, beneficiary K-1s | 25 to 60 min per return | Federal and state | Estate and trust practices |

## Keyboard Shortcuts

| Action | Shortcut |
| --- | --- |
| Open client lookup | `Ctrl+L` |
| Save current return | `Ctrl+S` |
| Calculate return | `F9` |
| Print current form | `Ctrl+P` |
| Open e-file transmission queue | `Ctrl+E` |
| Switch between federal and state view | `Ctrl+Tab` |
| Open diagnostics and log viewer | `Ctrl+Shift+D` |
| Search within a form | `Ctrl+F` |
| Copy selected cell to clipboard | `Ctrl+C` |
| Insert prior-year value into field | `Ctrl+Shift+Y` |

## Command-Line Options

| Flag | Argument | Purpose |
| --- | --- | --- |
| `--import` | path | Loads a structured client data file into the current return |
| `--calculate` | client id | Runs calculation on a specified return without opening the UI |
| `--efile` | batch id | Queues a prepared batch of returns for transmission |
| `--rebuild-index` | none | Rebuilds the local client database index |
| `--export-pdf` | output path | Exports a return or batch to PDF |
| `--update` | none | Forces an update check and applies downloaded packages |
| `--diagnose` | output path | Writes a diagnostic bundle to the given folder |
| `--silent` | none | Suppresses UI prompts for scripted runs |

```bash
drake2026.exe --import "C:\Clients\JohnSmith.dat" --calculate 1040-JS-2026 --efile batch-17
```

| Exit Code | Meaning |
| --- | --- |
| 0 | Operation completed successfully |
| 1 | General failure; see log in `%PROGRAMDATA%\DrakeTax\2026\Logs` |
| 2 | Invalid flag or missing argument |
| 3 | Client record not found or index damaged |
| 4 | E-file transmission rejected or queued offline |

## Troubleshooting

### E-File Transmission Stalls in Pending State

Returns remain in the outbound queue with no acknowledgment receipt generated. The transmission agent cannot reach the e-file gateway.

1. Verify outbound HTTPS (port 443) from the workstation to the e-file gateway; test with a browser.
2. Confirm the transmission mode is set to Automatic or that the batch was manually released.
3. Check `%PROGRAMDATA%\DrakeTax\2026\Logs` for the latest transmission log entry.
4. Restart the e-file agent from the system tray menu, then re-queue the batch.
5. If the office uses a proxy, set the proxy under `%APPDATA%\DrakeTax\2026\Settings` and restart the app.

### Client Lookup Returns No Results

The client search dialog opens but no clients appear, or recently added clients are missing.

1. Close all Drake Tax 2026 windows on the workstation.
2. Run the helper with `--rebuild-index` to regenerate the local client index.
3. Confirm the data directory path matches the shared office path in settings.
4. Verify the workstation account has read and write access to `%PROGRAMDATA%\DrakeTax\2026\Data`.
5. Reopen the app and search again; if clients still do not appear, restore from the latest backup.

### Update Fails With Rollback Snapshot Error

An update download completes but installation rolls back before launch. Disk space or a locked file is usually the cause.

1. Confirm at least 5 GB free on the drive holding `%PROGRAMDATA%\DrakeTax\2026\Updates`.
2. Close all instances of Drake Tax 2026, including tray agents.
3. Delete stale files in the `Updates` folder, keeping only the latest snapshot.
4. Re-launch and allow the retriever to fetch the update again.
5. If the error persists, switch the update channel to Production and retry.

### Calculation Slow on Large Returns

Calculation on returns with many dependents or schedules takes noticeably longer than usual.

1. Close other Drake Tax 2026 windows open to the same client.
2. Run `--calculate` from a command prompt with `--silent` to isolate UI overhead.
3. Check log level; set to Info during normal use since Verbose writes heavily during calculation.
4. Confirm the data directory resides on an SSD rather than a network share for the primary workstation.
5. If slowness continues, rebuild the local index and retest on a fresh copy of the return.

## FAQ

### How does Drake Tax 2026 handle prior-year data migration?

The installer includes a data conversion helper that reads prior-year client files from the previous Drake Tax directory and maps them into the current schema. Migration runs per client on first open, and the converted file is written beside the original rather than overwriting it.

### Can multiple preparers work in the same data directory at once?

Yes, provided the office points all workstations at the same `%PROGRAMDATA%\DrakeTax\2026\Data` path on a shared server drive. Concurrent edits to the same return are blocked by a per-client lock, so only one preparer can hold a return open at a time.

### What happens to e-file submissions if the workstation loses power mid-batch?

The e-file queue persists in `%PROGRAMDATA%\DrakeTax\2026\EFile` and the agent resumes an interrupted batch on next launch. Any return whose submission could not be confirmed is flagged for re-queue rather than marked as filed, so preparers review the batch before resubmitting.

## Notes

Drake Tax 2026 is a product of Drake Software. Windows, Windows 10, and Windows 11 are trademarks of Microsoft Corporation. Screens reported here reflect the shipped build; confirm current figures against your installed version before relying on them for filing decisions.