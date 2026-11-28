<h1 align="center">Crystaldiskmark 9 - Storage Benchmark Utility on Windows 10/11</h1>

<p align="center"><i>CrystalDiskMark 9 is a disk benchmark utility for Windows 10 and 11 that measures sequential and random read/write throughput on NVMe, SATA SSD, HDD, and USB storage. This page documents configuration paths, benchmark modes, CLI flags, shortcuts, and known failure modes for administrators and power users validating storage upgrades.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-4c9a2a?style=flat&labelColor=161b22" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0a65c2?style=flat&logo=windows&logoColor=white&labelColor=161b22" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6366f1?style=flat&labelColor=161b22" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-1668b0?style=flat&labelColor=161b22" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-v1.0-06b6d4?style=flat&labelColor=161b22" alt="Release v1.0"></p>

<p align="center"><img src="./assets/cover.png" alt="Crystaldiskmark 9 on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://rakeshs2001.github.io/crystaldiskmark-9/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## Table of Contents

<p align="center"><a href="#overview">Overview</a> &nbsp;|&nbsp; <a href="#requirements">Requirements</a> &nbsp;|&nbsp; <a href="#key-features">Key Features</a> &nbsp;|&nbsp; <a href="#configuration">Configuration</a> &nbsp;|&nbsp; <a href="#mode-comparison">Mode Comparison</a> &nbsp;|&nbsp; <a href="#keyboard-shortcuts">Keyboard Shortcuts</a> &nbsp;|&nbsp; <a href="#command-line-options">Command-Line Options</a> &nbsp;|&nbsp; <a href="#troubleshooting">Troubleshooting</a> &nbsp;|&nbsp; <a href="#faq">FAQ</a> &nbsp;|&nbsp; <a href="#notes">Notes</a></p>

## Overview

### What It Does

CrystalDiskMark 9 issues asynchronous and synchronous read/write workloads against a selected volume or folder and reports sequential (SEQ1M) and random (RND4K) throughput in MB/s plus IOPS. Results can be written to text or CSV for diffing between drives or firmware revisions.

### Who It Is For

Storage administrators, system builders, and enthusiasts use CrystalDiskMark 9 to confirm that a newly installed NVMe SSD reaches its rated sequential figures, to compare queue depths before and after a firmware update, and to vet USB enclosures that silently throttle under sustained random load.

### What Ships in the Build

The installer provides the benchmark executable, a GUI front end, a bundled command-line runner, and a set of profile files for common test suites. Both a standard edition and an optional portable layout are available from the same release package.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 1809 (x64) | Windows 11 23H2 or later |
| CPU | Dual-core x86-64 | Quad-core x86-64 with AES-NI |
| RAM | 2 GB | 8 GB or more |
| Display | 1024x768 | 1920x1080 |
| Storage | 50 MB free for install | Separate scratch volume, 1 GB free |
| Drive interface | SATA III, USB 3.0 | NVMe PCIe 4.0, USB 3.2 Gen 2 |

## Key Features

* **Sequential and random workloads** , runs SEQ1M, SEQ128K, RND4K, and RND4K Q32T16 suites with adjustable queue depth and thread count.
* **Multi-profile test sets** , switches between Default, Peak, Real World, and NVMe presets from a single dropdown.
* **CSV and text export** , writes benchmark results to a chosen directory for spreadsheet comparison and regression tracking.
* **Drive selection by letter or path** , targets a mounted volume or an arbitrary folder without reformatting.
* **Repeat count control** , sets passes from 1 to 9 to expose thermal throttling on sustained writes.
* **Zero-fill versus random data modes** , selects the test pattern to reveal controllers that compress writes.
* **Portable execution mode** , runs from a removable drive with settings stored alongside the binary.
* **Live MB/s and IOPS readout** , displays both units in the results grid simultaneously.

## Configuration

| Path | Purpose |
|---|---|
| `%APPDATA%\CrystalDiskMark9\CrystalDiskMark9.ini` | Main GUI settings, last target drive, window geometry |
| `%LOCALAPPDATA%\CrystalDiskMark9\logs` | Benchmark run logs and error traces |
| `%LOCALAPPDATA%\CrystalDiskMark9\cache` | Cached drive enumeration and SMART snapshots |
| `%APPDATA%\CrystalDiskMark9\profiles` | Saved benchmark profiles and custom preset files |
| `%PROGRAMDATA%\CrystalDiskMark9\results` | Machine-wide default export directory for CSV output |
| `%APPDATA%\CrystalDiskMark9\KeyMap.ini` | User-defined keyboard shortcut overrides |

| Setting | Default | Notes |
|---|---|---|
| Test size | 1 GiB | Increase to 4 GiB or 16 GiB for larger SSD cache coverage |
| Test count | 5 | Values 1 through 9; higher counts expose throttling |
| Data fill | Random | Switch to Zero fill for controller behavior checks |
| Queue depth (RND4K) | 32 | Applies to Q32T16 test; lower values mimic light desktop load |
| Thread count | 16 | Threads used for queue depth tests |
| Update channel | Stable | Can be set to Beta for pre-release builds |
| Auto-save results | Off | Enables CSV write after each completed run |
| Telemetry | Off | No usage data is transmitted regardless of state |

## Mode Comparison

| Mode | Test size | Queue depth | Typical NVMe result | When to pick |
|---|---|---|---|---|
| Default | 1 GiB | 32 | 5,000 to 7,000 MB/s SEQ1M | Routine drive verification |
| Peak | 16 GiB | 32 | 5,500 to 7,000 MB/s SEQ1M | Stress test and thermal check |
| Real World | 4 GiB | 1 | 400 to 900 MB/s SEQ1M | Estimating desktop or boot-drive feel |
| NVMe | 1 GiB | 128 | 6,000 to 7,400 MB/s SEQ1M | Validating Gen4 or Gen5 rated throughput |
| USB Preset | 256 MiB | 8 | 200 to 1,000 MB/s SEQ1M | Enclosure testing without cache flush |

## Keyboard Shortcuts

| Action | Shortcut |
|---|---|
| Start benchmark | `F5` |
| Stop running benchmark | `Esc` |
| Copy results grid to clipboard | `Ctrl+C` |
| Save current results to file | `Ctrl+S` |
| Cycle target drive | `Ctrl+D` |
| Open settings dialog | `F2` |
| Toggle queue depth field | `Ctrl+Q` |
| Export as CSV | `Ctrl+Shift+S` |
| Open log directory | `Ctrl+L` |
| Exit application | `Alt+F4` |

## Command-Line Options

| Flag | Argument | Purpose |
|---|---|---|
| `-t` | `1` to `9` | Number of test passes |
| `-s` | `1G`, `4G`, `16G` | Test file size |
| `-q` | `1` to `128` | Queue depth for random tests |
| `-th` | `1` to `32` | Thread count |
| `-d` | drive letter | Target drive for benchmarking |
| `-o` | path | Output CSV file path |
| `-zero` | none | Use zero-fill data instead of random |
| `-exit` | none | Close after completion, useful for scripted runs |

```bash
CrystalDiskMark9CLI.exe -d C -t 5 -s 4G -q 32 -th 16 -o "%PROGRAMDATA%\CrystalDiskMark9\results\c-drive.csv" -exit
```

| Exit Code | Meaning |
|---|---|
| `0` | Benchmark completed and results written |
| `1` | Target drive not found or not writable |
| `2` | Invalid argument or unsupported preset |
| `3` | Test aborted by user or by disk error |
| `4` | Output path not writable |

## Troubleshooting

### Sequential results far below drive rating
Sequential throughput sits at half or less of the drive's rated figure despite an NVMe interface.
1. Confirm the drive is linked at the expected PCIe generation using the system firmware or vendor utility.
2. Set test size to 16 GiB and count to 5, then rerun to rule out cache-only results.
3. Close background backup or indexing services that steal queue slots during the run.
4. Update the chipset driver and test again; older packages can drop the link to Gen3.

### Benchmark stalls at 0 MB/s during random tests
Random 4K passes begin but progress halts shortly after starting.
1. Verify the target folder has at least 1 GB free and is not on a network share.
2. Disable antivirus real-time scanning for the test directory during the run.
3. Reduce queue depth from 32 to 8 and rerun to check controller headroom.
4. Reproduce on a second drive to isolate a failing enclosure or cable.

### Settings and profiles do not persist
Custom profiles or window state revert to defaults after restart.
1. Confirm `%APPDATA%\CrystalDiskMark9` exists and is writable by the current account.
2. Check that roaming profiles or folder redirection are not resyncing that path from another machine.
3. Launch once with the portable flag to regenerate the INI, then reapply settings.
4. Ensure the process is not running elevated while settings were saved unelevated.

### App will not launch after a Windows update
Executable exits silently or throws a missing DLL error after servicing.
1. Install the current Microsoft Visual C++ Redistributable x64 package.
2. Right-click the executable, open Properties, and clear the "blocked" attribute if set.
3. Review Windows Defender Application Control logs for a blocked binary.
4. Reinstall into the default program directory rather than a redirected path.

## FAQ

### Does CrystalDiskMark 9 write test data to the drive being benchmarked?
Yes. A temporary test file of the selected size is created in the target directory and removed when the run finishes. The size can be as large as 16 GiB, so free space must exist before starting.

### How do I compare two drives without overwriting the old result?
Each run writes to the output path you specify. Use `-o` with a distinct filename per drive and the compare view in a spreadsheet, or keep exported CSV files side by side in `%PROGRAMDATA%\CrystalDiskMark9\results`.

### Does it report drive health or SMART attributes?
CrystalDiskMark 9 focuses on throughput, not health telemetry. Use CrystalDiskInfo or a vendor tool for SMART attributes, temperature, and wear indicators alongside these benchmark numbers.

## Notes

CrystalDiskMark is a trademark of Crystal Dew World. Windows, NVMe, and USB are trademarks of their respective owners. Version 9 behavior and default values may change between releases; consult the vendor's release notes for authoritative figures.