> [!CAUTION]
> ## IMPORTANT: YncorKit is still in development
> **Never trust this app 100%.** It can show a wrong result, miss a problem, or a
> repair may not work as expected.
>
> - Back up your important files before you use it.
> - Read what a repair will do before you start it. Do not approve anything you do not understand.
> - Do not use it at work or on a computer that must not fail.
>
> The software is provided as is, without any warranty.

<p align="center"><img src="assets/icons/logo.svg" width="96" alt=""></p>
<h1 align="center">YncorKit</h1>
<p align="center">Your tools open at your pointer. Windows problems are explained in plain language.<br>One small app, and nothing leaves your computer by itself.</p>
<p align="center"><a href="https://apps.microsoft.com/detail/9n724qmzvxpf"><b>Get it from Microsoft Store</b></a> · <a href="../../releases"><b>Download the zip</b></a></p>
<p align="center"><b>English</b> · <a href="README.tr.md">Türkçe</a></p>

<p align="center"><img src="docs/wheel-open-en.webp" width="440" alt="The tool wheel opening around the pointer"></p>

![YncorKit home page with sample data](docs/gallery/home.webp)

<sub>The pictures were taken in a virtual machine with made-up problems and sample files. The numbers in them are not measurements of YncorKit.</sub>

## What makes it different

| | |
| --- | --- |
| **Tools come to you** | One shortcut opens a wheel around your pointer: notes, calculator, color picker, ruler, screenshots, recording and more. You choose what is on it. |
| **Plain words instead of error codes** | YncorKit reads the records Windows already keeps and explains them in 10 languages. If it does not know a fix, it says so. |
| **You see the risk first** | Before it changes something, it shows a score from 0 to 100, the reasons, the worst that can happen and whether it can be undone. |
| **Every app's sound in its own file** | Record the screen and keep the game, the chat and your voice apart, so you can still change each one afterwards. |
| **Your own automations, no code** | Join ready pieces, see the risk score change as you build, and try the result without touching a single file. |
| **It plans for its own mistakes** | After a crash it opens with its sensitive features turned off, tells you which ones, and can go back to the last settings that worked. |
| **Small and native** | One 13.8 MB program written in [Rust](https://www.rust-lang.org) with [GPUI](https://www.gpui.rs). It does not carry a web browser inside. No account, no ads, no telemetry. |

## Contents

[Download](#download) · [Tool wheel](#tool-wheel) · [Windows problems](#windows-problems) · [Risk score](#risk-score) · [Video](#video) · [Developer mode](#developer-mode) · [Performance and startup](#performance-and-startup) · [Cleanup and tools](#cleanup-and-other-tools) · [Safety net](#when-something-goes-wrong) · [Measurements](#measurements) · [Privacy](#privacy) · [License](#license)

## Download

| | Microsoft Store | Zip from GitHub |
| --- | --- | --- |
| Where | [Store page](https://apps.microsoft.com/detail/9n724qmzvxpf) | [Releases](../../releases) |
| Windows | 64-bit Windows 11 | 64-bit Windows 10 or 11 (Windows 10 has not been tested) |
| Install | From the Store, updated by the Store | Nothing to install: extract it and run `YncorKit.exe` |
| Signature | Signed by Microsoft | Not signed, Windows may show a SmartScreen warning |
| Difference | Does not start stopped Windows services and does not turn off a proxy. It shows the steps instead. | Has every repair |

A new version can reach the Store later than GitHub, because Microsoft reviews it first.

## Why YncorKit?

I kept connecting to my girlfriend's computer to fix its problems. I enjoyed it, but
she felt a little embarrassed every time. I had been through the same things
myself, so I understood her well.

I did not want anyone to feel shy about asking for help when their computer breaks.
I was also looking for tools that stay close at hand while I work quickly on my own
computer. That is how YncorKit came about.

## Tool wheel

YncorKit waits next to the clock. **Alt + Mouse 5** or **Alt + Shift + Space** opens the
wheel around the pointer. Choose its slices, their order and colors, the shortcut and the
opening animation, and set its size from 60% to 200%. The wheel never starts a repair by
itself, and it stays closed while a real full-screen game is running.

[![The wheel](docs/gallery/wheel.webp)](docs/gallery/wheel.webp)

| Tool | What exactly it does |
| --- | --- |
| **Quick note** | Saves what you type under today's date. Enter saves, Shift + Enter starts a new line. |
| **Calculator** | Works out what you write, for example `1250 x 3 + 20%`. Shift + Enter opens a large panel with scientific functions, units, currencies and recent calculations. It can also read a sum you drag over on the screen. Very small or unusual text may not be readable. |
| **Unit converter** | Length, weight, temperature, area, volume, speed, file size and time. |
| **Color picker** | Copies the color under the pointer as HEX, RGB or HSL. A thin strip keeps the last colors and opens shades, matching colors, a palette maker and a check of how readable text is on that color. |
| **Screenshot** | Saves the area you select, copies it, or both. Enter takes the whole screen. |
| **Screen recorder** | Starts and stops a video without opening the main window. |
| **Screen ruler** | Five ways to measure: the size of what you point at, a line, an area, the space between things, and an angle. Arrow keys move by one pixel. |
| **Clipboard history** | Keeps the last 20 texts you copied. It is off until you turn it on, is never written to disk and is erased when YncorKit closes. Copied passwords can appear in it. |
| **Stopwatch** | Counts laps and keeps running after the wheel closes. |
| **Media control** | Play, pause and skip in the players that are open. It can be pinned anywhere on the screen. |
| **Sound control** | Volume of Windows and of each program that is using sound. |
| **Brightness** | Brightness of the built-in screen and of monitors that allow it. |
| **System status** | Processor, memory, disk, battery, internet use and the temperatures Windows shares. YncorKit installs no driver to read more. |

Quick scan, speed test, disk cleanup, warnings, history, internet tools and your own mods can
be put on the wheel too. Each tool has its own settings on the Wheel Editor page.

| Wheel Editor | Large calculator |
| --- | --- |
| [![Wheel Editor](docs/gallery/wheel-editor.webp)](docs/gallery/wheel-editor.webp) | [![Large calculator](docs/gallery/calculator-panel.webp)](docs/gallery/calculator-panel.webp) |

## Windows problems

Windows writes its errors into Event Viewer, where few people look and fewer understand
them. YncorKit reads those records, picks out the ones that matter and explains them.

- **What it reads:** system, program and printing records of the last 7 days, 30 days or all of them.
- **What it checks now:** internet connection, important services, devices, security, print queue, free disk space and the Windows version.
- **What you get:** every finding is marked *Fix available*, *Needs your action* or *No known fix*, with steps you can follow and Windows' own description.
- **What it leaves out:** records known to be unimportant are hidden. You can still open them.

The problem list has 191 entries, each written in 10 languages. Most of them explain what
**you** can do. *Fix available* appears only where YncorKit has a working repair:

| Repair | What it does | What it does not touch |
| --- | --- | --- |
| **Start stopped services** | Starts printing, network or update services that stopped with an error. Windows' own `net start` does it and asks for administrator permission. | Service settings |
| **Clear stuck print jobs** | Removes your own jobs that have waited for more than 10 minutes. This cannot be undone. | Your documents |
| **Find internet addresses again** | Clears the address cache of Windows and looks up an address again. | Other network settings |

Scanning only reads. Every repair says what it will do, waits for your approval and checks the
result afterwards.

| Windows warnings | Asking before a repair |
| --- | --- |
| [![Windows warnings](docs/gallery/warnings.webp)](docs/gallery/warnings.webp) | [![Asking before a repair](docs/gallery/repair-approval.webp)](docs/gallery/repair-approval.webp) |

## Risk score

Repairs, tools that change something, cleanup and your own mods all go through the same
scale. The riskiest step sets the score and other things add to it: no way to undo it,
administrator permission, your own files, or a disk problem found in the scan.

![Points of each kind of action, from 0 for reading to 100 for changing Windows' own files](docs/charts/risk-en.png)

- **Low and medium:** runs after you press the button. Repairs and cleanup ask once more first.
- **High:** you also have to tick that you have read it.
- **100, changing Windows' own files:** YncorKit refuses, whoever asks.

The score is our own estimate of what can go wrong. A low score is not a promise.

[![Risk assessment window](docs/gallery/risk.webp)](docs/gallery/risk.webp)

## Video

**Record**

- The whole screen, one window or an area. When you record one window, other windows in front of it stay out of the picture.
- 480p, 720p, 1080p or 2K (2560 × 1440), at up to 120 frames per second depending on your graphics card. Nothing is blown up: if the screen or window is smaller than you chose, it is recorded in its real size and the page says so.
- AV1, H.265 or H.264. YncorKit picks the one that takes the least space on your graphics card, or you choose.
- **Sound your way:** everything together, only the app in front, or app by app. App by app gives every program that makes a sound its own file and its own level. Your microphone is always a separate file too.
- Camera in a corner, a ring around clicks, countdown, pause, and shortcuts that work in any program: Ctrl + Alt + R starts and finishes, Ctrl + Alt + P pauses.
- **Instant replay:** once you turn it on, Ctrl + Alt + S saves the last 15, 30, 60 or 120 seconds. Older moments are deleted.
- If the disk is almost full, the recording stops and is kept.

![Space taken by one minute of video. 1080p at 60 frames in the same quality: 60 MB in AV1, 83 MB in H.264. 2K in AV1: 80 MB at 60 frames, 128 MB at 120 frames](docs/charts/video-en.png)

Nothing is recorded until you start it. The microphone and camera are off until you turn them on.

**Edit**

- Go through a video frame by frame, split it, trim it, reorder clips and join several videos.
- Set the speed from 25% to 400%, crop the picture and set the volume of each clip.
- Save any frame as a picture.
- Your original is never changed. The result is saved as a new video.

| Record Video | Video Editor |
| --- | --- |
| [![Record Video](docs/gallery/recorder.webp)](docs/gallery/recorder.webp) | [![Video Editor](docs/gallery/editor.webp)](docs/gallery/editor.webp) |

## Developer mode

Turn it on in Settings and a page appears where you build small automations ("mods") by
joining pieces. There is no code to write.

**Example:** *when a file arrives in Downloads* → *if it is a picture* → *move it to Pictures* → *show a notification*.

- **21 pieces.** Start from the wheel, a shortcut, a time, a new file or a low battery. Decide with If, Repeat, Wait and Ask me. Then show something, change the sound, open a program, or move, copy, rename and recycle files.
- **Live risk score.** It changes with every piece you add.
- **Try first.** Shows what would happen without touching any file.
- **Put files back.** Files moved or renamed in the last run can be returned to their place.
- **High risk always asks.** Such a mod needs your approval before every run, even when it is on.
- Three ready examples: tidy Downloads, focus time and battery guard.

Mods run only while YncorKit is open and only on your computer.

[![Building a mod](docs/gallery/developer.webp)](docs/gallery/developer.webp)

## Performance and startup

**Performance analysis** measures the computer for a few seconds and says what may be slowing
it down right now: processor, memory, how busy the disk is, free space, disk type, power
saving, time since the last restart and programs that open with Windows. It also names the
three programs that use the most. It changes no setting.

**Startup apps** lists the programs that open with Windows, what each one uses now and an
estimated impact. You turn them off in Windows' own settings, one button away.

[![Performance analysis](docs/gallery/performance.webp)](docs/gallery/performance.webp)

## Cleanup and other tools

**Disk cleanup** shows what can be deleted, file by file, with sizes and a running total.

- Only temporary files and browser cache are selected at first. You choose the rest.
- Downloads and large files go to the Recycle Bin. If one does not fit there, it stays where it is.
- Files in use, files that changed after the scan and links to other folders are skipped.
- Windows Update cache, system logs and old Windows installations are listed but never cleaned.
- At the end you see what was deleted and what was skipped.

| Tool | What exactly it does |
| --- | --- |
| **Internet speed** | Opens Cloudflare's speed test in your browser and looks for causes of a slow connection: weak Wi-Fi, a slow band or cable, VPN, proxy, slow address lookup or router. |
| **DNS cache** | Clears old address records. Windows creates them again. |
| **Proxy** | Turns off a proxy setting that a program left behind, with an undo button. Not in the Store version. |
| **Microsoft Store** | Opens its downloads page or clears its cache with Microsoft's own `WSReset`. |
| **File Explorer** | Restarts it when the taskbar or folders are stuck. |
| **Display driver** | Refreshes it when the picture is stuck. |

None of these need administrator rights. On strict settings Windows may still ask before `WSReset`.

**Saved** keeps your notes, screenshots and videos in one library. **Theme & Look**
has five ready themes and your own colors, glass, transparency, corners, glow, font, text size
and animation.

| Tools | Theme & Look |
| --- | --- |
| [![Tools](docs/gallery/tools.webp)](docs/gallery/tools.webp) | [![Theme & Look](docs/gallery/theme.webp)](docs/gallery/theme.webp) |

## When something goes wrong

- **Crash guard.** If YncorKit closes unexpectedly, it opens again with its sensitive features turned off (mods, the pinned media panel and, if it was the cause, the wheel). It lists them, so you can turn them back on.
- **Safe mode.** Hold Shift while opening. Repairs, cleanup, video and mods stay off, your settings are kept.
- **Settings backups.** YncorKit backs up its own settings before a new version, before a sensitive feature is turned on and after it has run without trouble.
- **Error report you can read.** A few lines with the error code, the feature and the versions. No file names, no user name. It is never sent: you copy it and decide whether to paste it in an [issue](../../issues).

## Measurements

Measured with version 0.2.0 on one computer: AMD Ryzen 5 5600X, NVIDIA GeForce RTX 4060,
16 GB memory, Windows 11 Pro. The window was opened on a separate desktop that is not shown, so
numbers on a real screen may differ a little. Other computers will give other numbers.

| | Result |
| --- | --- |
| From start until the window is visible | 96 ms (median of 16 starts, slowest 104 ms) |
| Processor time in the first 3 seconds | 1.1 s, spread over the cores |
| Memory with the window open and idle | 25 MB in use, 80 MB reserved |
| Memory with the window closed, next to the clock | 3.4 MB in use, 80 MB reserved |
| Processor with the window closed | at most 0.1% of one core |
| Program size | 13.8 MB |

![Opening time and memory of YncorKit 0.2.0, the numbers are in the table above](docs/charts/speed-en.png)

**Compared with 0.1.0:** the window opens in practically the same time (92.5 ms then, 95.8 ms now).
With more features, 0.2.0 uses more processor time while it opens (1.1 s instead of 0.7 s)
and reserves more memory (80 MB instead of 51 MB). Both versions were measured in the same
session with the same method.

"In use" is the memory Task Manager shows. "Reserved" is everything Windows has set aside for
YncorKit in case it is needed. The wheel, scanning and video recording are not part of this measurement.

You can check it on your own computer: Settings > General > YncorKit usage shows its memory and
processor use live.

## Not tested yet

Windows 10, more than one screen, the wheel over games, and translations other than Turkish and
English. In video, recording a real game and recording on a real 2K screen have not been tested,
and the microphone was not tried again after the last changes. Recording the whole screen was
tried only in a virtual machine, with a picture that hardly moves and without audible sound. Deleting with disk
cleanup and the real repairs were not tested again in this version. If you try one of these, an [issue](../../issues) about how it went helps a lot.

## Privacy

- **Your data stays on your computer.** YncorKit has no account, no telemetry and no ads. It stores your settings and their backups, notes, screenshots, videos, recent colors, exchange rates, the backup for the undo button, a small log of its own errors, and the mods and plugins you add. Nothing is sent by itself.
- **When it uses the internet:** the connection check asks Windows whether it is online and looks up one address. The check for a slow connection looks up three well-known addresses. Exchange rates come from the European Central Bank only when you open the Currency tab, for information only. The speed test is Cloudflare's own site and follows Cloudflare's privacy policy. Cloudflare is not affiliated with this project.
- **Streaming mode.** One button hides program names, network details and Windows records on every screen. Even without it, connection details and the original Windows records stay hidden until you confirm that nobody else sees your screen.
- **A clean result** means that no known problem was found. It does not mean that the computer is free of problems, and YncorKit is not an antivirus.

[![Streaming mode](docs/gallery/streaming.webp)](docs/gallery/streaming.webp)

## Languages

YncorKit opens in the display language of Windows: English, Turkish, German, French,
Spanish, Brazilian Portuguese, Russian, Japanese, Simplified Chinese or Korean. Any
other language opens in English, and Settings can change it.

Except for Turkish and English, the translations have not been checked by native
speakers yet. If you see a mistake, report it in an [issue](../../issues) or propose a
correction. The texts are in `locales`, one file for each language.

## Plugins

Disk cleanup is the first plugin. A plugin is one signed `.ynkit` file that holds
texts and rules, never program code. For now a plugin can only be a cleanup list, and
the places it may clean are fixed in YncorKit itself.

YncorKit accepts only plugins signed by YNCOR. This version has no signing key yet, so
for now it opens only the plugins that come with it.

## Planned

These are plans without a date. They are not in the app yet.

- More problems and more repairs
- Turning off Microsoft features you do not want
- More cleanup lists as `.ynkit` plugins, updated one by one

## Questions

**How do you solve the problems?**

I research errors that many people have had and that have become common problems. I
study the same or different solutions people have found, compare them and work out
general solutions that can help most people. Every computer is different, so a solution
may not work on yours. If that happens, please report it.

## Report a problem

Open an [issue](../../issues) and write what you did, what you expected and what
happened. Add your YncorKit and Windows versions. Records and screenshots can contain
personal information, so check them before you share them.

## About the pictures

Select a picture to see it larger. They were taken with sample
data and a test Windows. The problems, notes and files in them are not real.

## Build

You need the stable Rust toolchain and the Visual Studio C++ build tools.

```powershell
cargo run --release
cargo test --workspace
```

`scripts/release.ps1` creates the zip.

| Folder | Content |
| --- | --- |
| `crates/actions` | Tools that change something |
| `crates/cleanup` | Finding and deleting files safely |
| `crates/connection` | Causes of a slow connection |
| `crates/database` | Reads and writes the `.yncorkit` problem database |
| `crates/editor` | Video editor |
| `crates/mods` | Automations made from pieces |
| `crates/packer` | Creates signed `.ynkit` files |
| `crates/performance` | What may be slowing the computer down |
| `crates/platform` | Access to Windows |
| `crates/plugins` | Reads, checks and installs plugins |
| `crates/recorder` | Screen, sound and camera recording |
| `crates/risk` | Risk score |
| `crates/scan` | Checks and rule matching |
| `crates/startup` | Programs that open with Windows |
| `crates/ui` | Window, pages and languages |
| `plugins` | Plugins that come with YncorKit |
| `problems` | One file for each known problem and its solution, in every language |
| `locales` | One file for each language |

## License

© 2026 YNCOR. The full text is in [LICENSE](LICENSE).

- You may download and use YncorKit and its code free of charge, and change it for your own use.
- You may not publish, distribute or sell it, in its original form or changed, without written permission.
- A plugin you write yourself from scratch is yours. You may share it as you like.
- Forking this repository on GitHub and sharing a change or a plugin to propose it here are allowed. By proposing it you allow YNCOR to use, change and distribute it as part of YncorKit.
- The parts made by others keep their own licenses: [third-party licenses](THIRD-PARTY-LICENSES.txt).
