VODKA tuned for 8 GB graphics cards: lower VRAM use, with nearby detail kept first. Based on upstream v0.7.6.

> **This is a test build.** It passes the automated tests but has not been measured in the game yet. Please [report how it runs](https://github.com/pitxyqq/vodka-slim/issues/new/choose), good or bad.

## Download

- **`vodka-slim-setup.exe`**: the installer. It needs no administrator rights and installs beside upstream VODKA, not over it.
- **`vodka-win64.zip`**: the same build without an installer. Extract all of it to a new folder and run `vodka-launcher.exe`, or `play-without-launcher.cmd` if you don't want the launcher.

On first start, choose your game folder and install the recommended files under **Runtimes**. You need your own copy of the game: no game files are included. If upstream VODKA is already set up, vodka-slim copies its settings on first start and uses the same saves and shader cache. Runtimes are installed separately.

## What's new

This update is about **long sessions that slow down**. In two sessions on an RTX 5060 8 GB, the game ran at about 29 fps while the card was under its memory budget, and at 19 to 23 fps once it was more than 200 MB past it. The graphics driver's own memory keeps growing while you play, and nothing made room for it.

- **Streaming follows your card.** On cards under 10 GB, the streaming budgets step down while the card stays past its memory budget, and come back when there is room. The game gives up what it ranks lowest first, so distant textures may look softer when memory is tight. `LARP_STREAM_FIT=0` turns this off.
- **Less empty video memory.** Memory is reserved in smaller blocks, and idle geometry and ray tracing memory goes back sooner.
- **Steadier frame pacing** and less waiting between threads.
- **Small fixes** for mod loading, the mouse wheel, frame generation and the log.
- **Launcher:** updates now renew `larp.exe` for clip recorders such as Medal, and Windows' list of apps shows the right version.

The first start prepares pipelines again and can take a few minutes. Translated shaders are kept.

14 changes come from open upstream pull requests. [The README](https://github.com/pitxyqq/vodka-slim#whats-different) lists each one with its author's pull request.

## Check the download

Windows may warn that the publisher is unknown, because the files are not code-signed. GitHub built them from this repository and signed a record of the exact commit. With the [GitHub CLI](https://cli.github.com) you can check it:

```
gh attestation verify vodka-slim-setup.exe --repo pitxyqq/vodka-slim
```

`SHA256SUMS.txt` lists the hash of each file.
