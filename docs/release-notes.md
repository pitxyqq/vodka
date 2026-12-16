VODKA tuned for 8 GB graphics cards: lower VRAM use, with nearby detail kept first. Based on upstream v0.7.6.

> **This is a test build.** It passes the automated tests but has not been measured in the game yet. Please [report how it runs](https://github.com/pitxyqq/vodka-slim/issues/new/choose), good or bad.

## Download

- **`vodka-slim-setup.exe`**: the installer. It needs no administrator rights and installs beside upstream VODKA, not over it.
- **`vodka-win64.zip`**: the same build without an installer. Extract all of it to a new folder and run `vodka-launcher.exe`, or `play-without-launcher.cmd` if you don't want the launcher.

On first start, choose your game folder and install the recommended files under **Runtimes**. You need your own copy of the game: no game files are included. If upstream VODKA is already set up, vodka-slim copies its settings on first start and uses the same saves and shader cache. Runtimes are installed separately.

## What's new

- **Fewer stalls.** The threads that prepare each frame run above normal priority again, and texture uploads, memory release and the submitting thread wait on each other less.
- **Shorter shader preparation.** Only what **Play** would ask for is prepared. Translated shaders from v0.7.6-slim.4 are kept.
- **VRAM comes back down.** A texture pool raised for a busy scene shrinks again once the card is past its target.
- **Image fixes.** Car windows no longer break into squares while the camera turns, the Focus view no longer shows coloured bands on 8 GB cards, and mirrors no longer get black patches with the lighting split on.
- **Less disk use over time.** Saved pipelines that no recent version lists and no run has read for 14 days are removed in the background. Nothing is removed in the first 14 days, and `LARP_CACHE_MAX_AGE_DAYS=0` keeps everything.
- **Clearer log.** Hitch lines now say what the game was waiting for.

Most of this comes from 29 open upstream pull requests. [The README](https://github.com/pitxyqq/vodka-slim#whats-different) lists each one.

If you once set `LARP_THIN_PRIORITY=normal-unthrottled` in Windows, remove it: it switches the first improvement off.

## Check the download

Windows may warn that the publisher is unknown, because the files are not code-signed. GitHub built them from this repository and signed a record of the exact commit. With the [GitHub CLI](https://cli.github.com) you can check it:

```
gh attestation verify vodka-slim-setup.exe --repo pitxyqq/vodka-slim
```

`SHA256SUMS.txt` lists the hash of each file.
