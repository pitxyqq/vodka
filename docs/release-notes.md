VODKA tuned for 8 GB graphics cards: lower VRAM use, with nearby detail kept first. Based on upstream v0.7.7.

> **This version is new.** It passes the automated tests, but at release it had not been played yet, and its effect on speed in the game had not been measured. If something goes wrong, [report it](https://github.com/pitxyqq/vodka-slim/issues/new/choose) and go back to [v0.7.6-slim.8](https://github.com/pitxyqq/vodka-slim/releases/tag/v0.7.6-slim.8).

## Download

- **`vodka-slim-setup.exe`**: the installer. It needs no administrator rights and installs beside upstream VODKA, not over it.
- **`vodka-win64.zip`**: the same build without an installer. Extract all of it to a new folder and run `vodka-launcher.exe`, or `play-without-launcher.cmd` if you don't want the launcher.

On first start, choose your game folder and install the recommended files under **Runtimes**. You need your own copy of the game: no game files are included. If upstream VODKA is already set up, vodka-slim copies its settings on first start and uses the same saves and shader cache. Runtimes are installed separately.

## What's new

**Everything in upstream's [v0.7.7](https://github.com/skuza-oss/vodka/releases/tag/v0.7.7), together with this fork's changes for 8 GB cards.**

- **Less VRAM:** freed space for buffer copies is reused, ray tracing data is compacted, and unused memory goes back after half a second once the card is over its budget. On an RTX 3070 8 GB, upstream measured 917 MB less in use, 6 to 13% more FPS and far fewer hitches while driving fast, compared with v0.7.6. Those are upstream's numbers for upstream's build. This one has not been measured.
- **The real card limit stays:** Windows can report more free video memory than there is. vodka-slim still checks what is really on the card and lowers its limit to match (cards under 10 GB, new in the v0.7.6-slim.10 test build).
- **Where both had a fix for the same thing, only one was kept,** so they don't work against each other. The README lists which.
- **Launcher:** settings profiles you can save, share and switch, and a retry when a download is cut off. **Try main VODKA** still works.

**The first start takes longer:** shaders are translated again once. Don't delete the shader cache.

**Tip:** other programs use the same memory. Wallpaper Engine alone held about 415 MB on the test PC, so pause or close it while you play.

## Check the download

Windows may warn that the publisher is unknown, because the files are not code-signed. GitHub built them from this repository and signed a record of the exact commit. With the [GitHub CLI](https://cli.github.com) you can check it:

```
gh attestation verify vodka-slim-setup.exe --repo pitxyqq/vodka-slim
```

`SHA256SUMS.txt` lists the hash of each file.
