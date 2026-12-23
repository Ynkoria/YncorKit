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
<p align="center">A tool wheel at your pointer and a plain-language check of Windows problems, in one small app.</p>
<p align="center">Written in <a href="https://www.rust-lang.org"><b>Rust</b></a>, interface built with <a href="https://www.gpui.rs"><b>GPUI</b></a></p>
<p align="center"><b>English</b> · <a href="README.tr.md">Türkçe</a></p>

<p align="center"><img src="docs/wheel-open-en.webp" width="440" alt="The tool wheel opening around the pointer"></p>

![YncorKit home page with sample data](docs/home-en.png)

| Wheel editor | Theme & Look |
| --- | --- |
| ![Wheel editor](docs/wheel-en.png) | ![Theme page](docs/theme-en.png) |

## Download

Get the zip from the [Releases](../../releases) page, extract it and run
`YncorKit.exe`. There is nothing to install.

It needs 64-bit Windows 10 or 11. The file is not code-signed yet, so Windows
may show a SmartScreen warning.

## Why YncorKit?

I kept connecting to my girlfriend's computer to fix its problems. I enjoyed it, but
she felt a little embarrassed every time. I had been through the same things
myself, so I understood her well.

I did not want anyone to feel shy about asking for help when their computer breaks.
I was also looking for tools that stay close at hand while I work quickly on my own
computer. That is how YncorKit came about.

## What it does

### Tool wheel

YncorKit waits next to the clock. **Alt + Mouse 5** or **Alt + Shift + Space** opens a
wheel around the pointer. You can change its slices and shortcuts, and set its
size from 60% to 200%.

- **Quick note** saves what you type under today's date. The Notes page searches and deletes notes, with undo until you close the app.
- **Calculator**: Shift + Enter opens a larger panel at the right side of the screen, with scientific functions, units and currencies. Drag over a sum on the screen and it is calculated. Very small or unusual text may not be readable.
- **Screenshot** saves and copies the area you select. Deleting one moves it to the Recycle Bin.
- **Color picker** keeps the picked color in a thin strip at the top right. The strip opens recent colors, shades, color theory and a palette maker.
- **Screen ruler** measures in pixels.
- **Theme & Look** changes the colors, glass, corners, glow, font and animation of the whole app and the wheel. The font list shows fonts that are already installed.
- **Sound control** sets the volume of Windows and of each program that is using sound.
- **System status** shows the processor, memory, disk and battery while it is open.
- Every tool has its own settings on the wheel page.

The wheel never starts a repair by itself.

### Finding problems

YncorKit reads the critical errors and warnings Windows keeps in Event Viewer,
picks out the ones that matter and explains them in plain language.

- Reads system, application and printing records of the last 7 days, 30 days or all of them.
- Checks the internet connection, important services, the print queue and free disk space.
- Tags every finding: *Fix available*, *Needs your action* or *No known fix*.
- Shows what you can do, together with Windows' own description.
- Hides records that are known to be unimportant. You can still open them.

### Repairs

*Fix available* appears only where YncorKit has a working repair. Each one first says
what it will do, waits for your approval and then checks the result.

- **Windows services that stopped with an error** (printing, network and updates) are started again. Windows' own `net start` does it and asks for administrator permission. Settings are not changed.
- **Stuck print jobs** of your own that have waited for more than 10 minutes are removed from the queue. This cannot be undone. Your documents stay.
- **Internet addresses that cannot be found**: clears Windows' address cache and looks up an address again.

For every other problem YncorKit explains what you can do.

### More tools

None of them needs administrator rights. The Store cache is cleared by Microsoft's own
`WSReset`, which may show the Windows permission prompt on strict settings.

- **Internet speed**: opens Cloudflare's speed test site in your browser and finds known causes of a slow connection.
- **Clear the DNS cache** and **turn off a leftover proxy**, with an undo button for the proxy.
- **Microsoft Store**: open the downloads page or clear the Store cache.
- **Restart File Explorer** or **refresh the display driver** when the screen is stuck.
- **Disk cleanup** shows what can be deleted, file by file, with sizes and a running total.

### Disk cleanup

- Only temporary files and browser cache are selected at first. You choose the rest.
- Downloads and large files go to the Recycle Bin. If one does not fit there, it stays where it is.
- Files in use, files that changed after the scan and links to other folders are skipped.
- Windows Update cache, system logs and old Windows installations are listed but not cleaned, because that needs administrator rights.
- At the end you see what was deleted and what was skipped.

### Themes

Five ready themes, your own colors, glass, transparency, corners, glow, font, text
size and animation. Changes show at once in the app and the wheel.

## Screenshots

The pictures are 1920x1080, select one to see it in full size. They were taken with
sample data and a test Windows, the problems, notes and pictures in them are not real.

| | |
| --- | --- |
| [![Home](docs/gallery/home.webp)](docs/gallery/home.webp)<br>Home | [![Windows warnings](docs/gallery/warnings.webp)](docs/gallery/warnings.webp)<br>Windows warnings |
| [![Asking before a repair](docs/gallery/repair-approval.webp)](docs/gallery/repair-approval.webp)<br>Asking before a repair | [![Tools](docs/gallery/tools.webp)](docs/gallery/tools.webp)<br>Tools |
| [![The wheel](docs/gallery/wheel.webp)](docs/gallery/wheel.webp)<br>The wheel | [![Wheel Editor](docs/gallery/wheel-editor.webp)](docs/gallery/wheel-editor.webp)<br>Wheel Editor |
| [![Quick calculator](docs/gallery/calculator.webp)](docs/gallery/calculator.webp)<br>Quick calculator | [![Large calculator](docs/gallery/calculator-panel.webp)](docs/gallery/calculator-panel.webp)<br>Large calculator |
| [![Currency](docs/gallery/currency.webp)](docs/gallery/currency.webp)<br>Currency | [![System status](docs/gallery/system-status.webp)](docs/gallery/system-status.webp)<br>System status |
| [![Color picker](docs/gallery/color-picker.webp)](docs/gallery/color-picker.webp)<br>Color picker | [![Color panel](docs/gallery/color-panel.webp)](docs/gallery/color-panel.webp)<br>Color panel |
| [![Notes](docs/gallery/notes.webp)](docs/gallery/notes.webp)<br>Notes | [![Screenshots](docs/gallery/screenshots.webp)](docs/gallery/screenshots.webp)<br>Screenshots |
| [![Theme & Look: Rose Gold & Graphite](docs/gallery/theme.webp)](docs/gallery/theme.webp)<br>Theme & Look: Rose Gold & Graphite | [![Theme & Look: Cyber Neon](docs/gallery/theme-neon.webp)](docs/gallery/theme-neon.webp)<br>Theme & Look: Cyber Neon |
| [![Luxury Gold & Onyx](docs/gallery/theme-gold.webp)](docs/gallery/theme-gold.webp)<br>Luxury Gold & Onyx | [![Ice (Light Glass)](docs/gallery/theme-ice.webp)](docs/gallery/theme-ice.webp)<br>Ice (Light Glass) |

## Performance

Measured with version 0.1.0 on one computer: AMD Ryzen 5 5600X, NVIDIA GeForce
RTX 4060, 16 GB memory, NVMe drive, Windows 11 Pro, 1920 × 1080 at 165 Hz. Other
computers will give other numbers.

| | Result |
| --- | --- |
| From start to the first picture of the window | 67 ms (median of 10 starts, slowest 330 ms) |
| Scan of the last 7 days | 160 ms (median of 10 scans, slowest 188 ms) |
| Shortcut to the start of the wheel's opening animation | 1 to 3 ms (10 openings) |
| Processor time for one wheel opening and closing | about 0.6 s, spread over the cores |
| Waiting next to the clock | 0 ms processor time in 40 s, 2 MB in RAM, 52 MB reserved |
| Waiting next to the clock after the wheel was used | 34 MB in RAM, 64 MB reserved |
| Main window open | 83 MB in RAM, 55 MB reserved |
| Download and program size | 5.8 MB zip, 12.9 MB program |

"Reserved" is the memory Windows keeps for YncorKit alone. RAM also counts parts
shared with other programs. Time to open a tool panel has not been measured.

## What you should know

- **Your data stays on your computer.** Records are read on your computer and stay there. YncorKit has no account, no
telemetry and no ads. It stores only your settings, notes, screenshots, recent
colors, exchange rates, the backup for the undo button and the plugins you add,
all on your computer. The connection check asks Windows whether it is online and
looks up one internet address.
- **Scanning only reads.** Tools and repairs start only after you press their button, and every repair waits for your approval.
- **A clean result** means that no known problem was found. It does not mean that the computer is free of problems, and YncorKit is not an antivirus.
- **Streaming mode**: One button hides program names, network details and Windows records on every
screen. Even without it, connection details and the original Windows records stay
hidden until you confirm that nobody else sees your screen.

The speed test is a link to Cloudflare's own site and follows Cloudflare's
privacy policy. Cloudflare is not affiliated with this project. The check for
causes of a slow connection looks up three well-known internet addresses.

Exchange rates are downloaded from the European Central Bank only when you open
the Currency tab. They are for information only.

## Languages

YncorKit opens in the display language of Windows: English, Turkish, German, French,
Spanish, Brazilian Portuguese, Russian, Japanese, Simplified Chinese or Korean. Any
other language opens in English, and Settings can change it.

Except for Turkish and English, the translations have not been checked by native
speakers yet. If you see a mistake,
report it in an [issue](../../issues) or propose a correction. The texts are in
`locales`, one file for each language.

## Plugins

Disk cleanup is the first plugin. A plugin is one signed `.ynkit` file that holds
texts and rules, never program code. For now a plugin can only be a cleanup list, and
the places it may clean are fixed in YncorKit itself.

YncorKit accepts only plugins signed by YNCOR. This version has no signing key yet, so
for now it opens only the plugins that come with it.

## Planned

These are plans without a date. They are not in the app yet.

- A decision system that weighs the risk of each action and shows its warning to match
- More problems and more repairs
- Turning off Microsoft features you do not want
- Seeing how startup apps affect the time Windows takes to start
- Performance analysis of the computer
- An easy way to make plugins: a Developer page inside the app and the special `.ynkit` plugin format, which is still being developed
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
| `crates/packer` | Creates signed `.ynkit` files |
| `crates/platform` | Access to Windows |
| `crates/plugins` | Reads, checks and installs plugins |
| `crates/scan` | Checks and rule matching |
| `crates/ui` | Window, pages and languages |
| `plugins` | Plugins that come with YncorKit |
| `rules` | One file for each known Windows record |
| `locales` | One file for each language |

## License

© 2026 YNCOR. The full text is in [LICENSE](LICENSE).

- You may download and use YncorKit and its code free of charge, and change it for your own use.
- You may not publish, distribute or sell it, in its original form or changed, without written permission.
- A plugin you write yourself from scratch is yours. You may share it as you like.
- Forking this repository on GitHub and sharing a change or a plugin to propose it here are allowed. By proposing it you allow YNCOR to use, change and distribute it as part of YncorKit.
- The parts made by others keep their own licenses: [third-party licenses](THIRD-PARTY-LICENSES.txt).
