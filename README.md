<h1 align="center">Plugin Alliance Maag Eq 4m - Four-Band Equalizer Plugin for Windows 10/11</h1>

<p align="center"><i>A four-band equalizer with AIR band for sculpting vocals, drums, and full mixes inside a DAW. This page covers requirements, configuration paths, plugin mode comparison, shortcuts, CLI helpers, and Windows troubleshooting for mixing engineers and power users running Maag Eq 4m on Windows 10/11.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-44cc11?style=flat" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-2563eb?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-8957e5?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-3178c6?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-2026-ea580c?style=flat" alt="Release 2026"></p>

<p align="center"><img src="./assets/cover.png" alt="Plugin Alliance Maag Eq 4m on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://cacpet02.github.io/plugin-alliance-maag-eq-4m/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

<p align="center"><a href="#overview">Overview</a> &nbsp;|&nbsp; <a href="#requirements">Requirements</a> &nbsp;|&nbsp; <a href="#key-features">Key Features</a> &nbsp;|&nbsp; <a href="#configuration">Configuration</a> &nbsp;|&nbsp; <a href="#engine-comparison">Engine Comparison</a> &nbsp;|&nbsp; <a href="#keyboard-shortcuts">Keyboard Shortcuts</a> &nbsp;|&nbsp; <a href="#command-line-options">Command-Line Options</a> &nbsp;|&nbsp; <a href="#troubleshooting">Troubleshooting</a> &nbsp;|&nbsp; <a href="#faq">FAQ</a> &nbsp;|&nbsp; <a href="#notes">Notes</a></p>

## Overview

Maag Eq 4m is a four-band equalizer with a dedicated AIR band, modeled after the classic Maag Audio EQ4 hardware. It runs as a VST3, VST2, and AAX plugin inside any Windows DAW that supports one of those formats, and its low CPU cost makes it usable across full sessions rather than only on buses.

### What It Does

The plugin provides four overlapping EQ bands plus an AIR band that lifts high-end presence without harshness. Each band has a fixed set of selectable frequencies, and the AIR band adds a fixed high shelf tuned for vocals and cymbals.

### Who It Is For

Mixing and mastering engineers, producers, and sound designers who need fast tonal shaping on vocals, drum buses, and master chains. It is equally useful as a channel insert or a mix-bus sweetener.

### What Ships in the Build

The installer places VST3, VST2, and AAX binaries plus factory presets and the Plugin Alliance Installation Manager. Presets, license activation, and update checks are handled through Plugin Alliance account tooling.

## Requirements

| Spec | Minimum | Recommended |
|------|---------|-------------|
| OS | Windows 10 64-bit (build 1903) | Windows 11 64-bit (23H2 or later) |
| CPU | Dual-core x86-64, SSE2 | Quad-core x86-64, AVX2 |
| RAM | 4 GB | 8 GB or more |
| Display | 1280x720, 100% scaling | 1920x1080, 125% scaling or lower |
| Storage | 250 MB free on system drive | 1 GB free on SSD |
| DAW Host | VST3, VST2, or AAX 64-bit host | VST3 host with sidechain and preset support |

## Key Features

* **Four Overlapping Bands** , shape low, low-mid, mid, and high-mid content with selectable fixed frequencies per band.
* **AIR Band** , add a fixed high shelf that lifts presence on vocals and cymbals without brittle peaks.
* **Low-CPU Processing** , run dozens of instances on a session without exhausting DSP headroom.
* **Preset Browser** , load, save, and step through Plugin Alliance factory and user presets from the plugin header.
* **A/B Compare** , toggle two parameter states to audition a tweak against the previous setting.
* **Undo and Redo History** , step backward and forward through EQ moves inside a single plugin instance.
* **Host Automation** , expose every band gain, frequency, and AIR control to DAW automation lanes.
* **Oversampling Toggle** , double the internal sample rate to reduce aliasing on aggressive high-band boosts.

## Configuration

| Path | Purpose |
|------|---------|
| `%LOCALAPPDATA%\Plugin Alliance\Maag EQ 4m\` | Per-user plugin cache, UI state, and recent preset list |
| `%APPDATA%\Plugin Alliance\Maag EQ 4m\` | User presets, A/B snapshots, and shortcut overrides |
| `%PROGRAMDATA%\Plugin Alliance\Maag EQ 4m\` | Shared factory presets and machine-wide defaults |
| `%PROGRAMDATA%\Plugin Alliance\License\` | Activation tokens and offline license blobs |
| `%LOCALAPPDATA%\Plugin Alliance\Installation Manager\logs\` | Installer, updater, and activation logs |
| `C:\Program Files\Common Files\VST3\Plugin Alliance\` | Default VST3 install location scanned by most DAWs |

| Setting | Default | Notes |
|---------|---------|-------|
| Oversampling | Off | Enable for mastering or heavy high-band boosts; doubles CPU per instance |
| UI Scale | Auto | Follows Windows DPI; override per plugin if controls look cramped |
| Auto-Update Channel | Stable | Switch to Beta under Installation Manager to receive pre-release builds |
| Telemetry | Off | Opt-in usage statistics; disabling does not affect activation |
| Log Level | Info | Raise to Debug before filing a support ticket in the Plugin Alliance portal |
| A/B Snapshot on Close | Off | Enable to restore last A/B state when the project is reopened |
| Preset Sync | Off | Enables user preset upload to Plugin Alliance cloud when signed in |

## Engine Comparison

| Processing Mode | Oversampling | Relative CPU | Added Latency | Best For |
|-----------------|--------------|--------------|---------------|----------|
| Standard | 1x | 1.0x | 0 samples | Tracking, busy sessions, low-latency monitoring |
| High | 2x | 1.8x | 1 to 2 samples | Mixing vocals and drum buses |
| Ultra | 4x | 3.2x | 2 to 4 samples | Mastering chains and aggressive AIR boosts |
| Offline Render | 1x to 4x | Host-defined | Not reported | Bounce with oversampling without live latency cost |

## Keyboard Shortcuts

| Action | Shortcut |
|--------|----------|
| Toggle A/B compare | `A` |
| Copy current state to other A/B slot | `Shift+A` |
| Undo last parameter change | `Ctrl+Z` |
| Redo last parameter change | `Ctrl+Shift+Z` |
| Reset focused control to default | `Alt+Click` on control |
| Bypass plugin | `Ctrl+B` (host-dependent) |
| Open preset browser | `Ctrl+P` |
| Step to next preset | `Right Arrow` in preset field |
| Step to previous preset | `Left Arrow` in preset field |
| Cycle UI scale (75/100/125/150%) | `Ctrl+Shift+S` |

## Command-Line Options

| Flag | Argument | Purpose |
|------|----------|---------|
| `--install` | `vst3` , `vst2` , `aax` , or `all` | Install selected plugin formats only |
| `--path` | Absolute folder | Override default install location for scanned plugin folders |
| `--activate` | License key string | Activate the plugin against a Plugin Alliance account |
| `--offline` | Path to `.paoffline` file | Apply an offline activation blob on air-gapped machines |
| `--preset-import` | Path to folder | Import a batch of `.tfx` presets into the user preset library |
| `--reset-settings` | none | Clear per-user config and restore factory defaults |
| `--log-level` | `info` , `debug` , `trace` | Set verbosity for the installer and plugin host logging |
| `--uninstall` | none | Remove installed binaries and shortcuts, keeping user presets |

```bash
"C:\Program Files\Plugin Alliance\Installation Manager\PAIM.exe" --install vst3 --path "C:\VST3\Plugin Alliance" --log-level debug
```

| Exit Code | Meaning |
|-----------|---------|
| `0` | Operation completed successfully |
| `1` | Invalid argument or missing required flag |
| `2` | Activation failed (network, license, or account error) |
| `3` | Install path not writable or plugin folder locked by a DAW |
| `4` | Offline activation blob expired or checksum mismatch |

## Troubleshooting

### Plugin not listed in DAW after install

The DAW plugin scanner has not picked up the new binaries, usually because the install path is outside the scanned folder list.

1. Confirm the VST3 file exists under `C:\Program Files\Common Files\VST3\Plugin Alliance\`.
2. In your DAW, open the plugin manager and add that folder if it is missing from the scan list.
3. Force a full rescan (not an incremental scan) in the plugin manager.
4. Restart the DAW completely, including any background helper process shown in Task Manager.
5. If the plugin still does not appear, rerun the installer with `--install vst3` to confirm the format you actually need was selected.

### Activation fails with error 2

License activation cannot reach the Plugin Alliance account service or the machine clock is far out of sync.

1. Verify the system date and time are correct and Windows time sync is enabled.
2. Sign out and back into the Installation Manager with your Plugin Alliance credentials.
3. Allow `paim-service.exe` through Windows Defender Firewall on both private and public profiles.
4. If you are behind a proxy, set `HTTPS_PROXY` in the user environment variables and relaunch the manager.
5. For machines without internet access, request an offline activation file and apply it with `--offline`.

### UI clipped or oversized on high-DPI displays

The plugin is rendering at Windows display scaling larger than the host expects, which cuts off labels or pushes controls offscreen.

1. Right-click the plugin executable and open Properties, Compatibility tab.
2. Tick "Override high DPI scaling behavior" and set the mode to "Application".
3. In the plugin, press `Ctrl+Shift+S` to cycle UI scale to 100% or 125%.
4. Restart the DAW so the host re-reads plugin DPI preferences.
5. If clipping persists on a second monitor, match both monitors to the same scaling value in Windows Display settings.

### Crackling or dropouts when many instances are loaded

DSP load exceeds the host buffer at the current oversampling and sample rate configuration.

1. Disable Oversampling on the least critical instances first.
2. Raise the host audio buffer from 128 to 256 or 512 samples.
3. Freeze or bounce tracks where the plugin is only used for a static tonal shape.
4. Confirm the Windows power plan is set to High Performance so the CPU does not downclock during playback.
5. If dropouts continue, render the mix offline with oversampling enabled rather than running it live.

## FAQ

### Does Maag Eq 4m run natively on ARM64 Windows?

No. The plugin ships as x86-64 binaries for VST3, VST2, and AAX. On ARM64 Windows 11 it runs under x64 emulation inside your DAW, and Plugin Alliance does not publish a native ARM64 build.

### Can I move presets between machines without the cloud sync?

Yes. Copy the `.tfx` files from `%APPDATA%\Plugin Alliance\Maag EQ 4m\` on the source machine and place them in the same path on the target machine, or import them in bulk with `--preset-import`.

### Does the AIR band interact with the four EQ bands?

The AIR band is a fixed high shelf that is processed in the same chain as the four parametric bands. Boosting AIR after a high-mid band cut will partially mask that cut, so set AIR first when shaping presence and then trim the high-mid band.

## Notes

Maag Eq 4m is a trademark of Plugin Alliance and its licensors. Windows 10 and Windows 11 are trademarks of Microsoft Corporation. Feature availability and installation paths can change between releases; consult the bundled Installation Manager changelog for version-specific details.