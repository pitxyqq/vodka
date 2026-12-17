VODKA tuned for 8 GB graphics cards: lower VRAM use, with nearby detail kept first. Based on upstream v0.7.6.

> **This is a test build.** It passes the automated tests, but has not been played yet, and its effect on speed in the game has not been measured. If something goes wrong, [report it](https://github.com/pitxyqq/vodka-slim/issues/new/choose) and go back to [v0.7.6-slim.8](https://github.com/pitxyqq/vodka-slim/releases/tag/v0.7.6-slim.8).

## Download

- **`vodka-slim-setup.exe`**: the installer. It needs no administrator rights and installs beside upstream VODKA, not over it.
- **`vodka-win64.zip`**: the same build without an installer. Extract all of it to a new folder and run `vodka-launcher.exe`, or `play-without-launcher.cmd` if you don't want the launcher.

On first start, choose your game folder and install the recommended files under **Runtimes**. You need your own copy of the game: no game files are included. If upstream VODKA is already set up, vodka-slim copies its settings on first start and uses the same saves and shader cache. Runtimes are installed separately.

## What's new

**VODKA now goes by what your graphics card really holds.**

- On small cards, Windows can report more free video memory than there is. What doesn't fit goes to the PC's memory without being reported, and the card reads it far more slowly. On an RTX 5060 8 GB this started at about 6 GB, while Windows gave a limit of about 6.7 GB. Data there was read at 13 GB/s instead of 340.
- vodka-slim now checks once a second how much is really on the card, and lowers its limit to match when the card is full. This applies to cards under 10 GB. `LARP_CARD_ROOM=0` turns it off.
- The streaming budgets could step down to 60% and then never come back. They now return once there is room. They can also go down to 50%, so distant textures may look softer when the card is full.
- The log's `card memory summary` line shows how much is off the card (`off_card_mb`).

The limit was measured with a small test program, not in the game. This build aims at the frame rate drop after about 15 minutes of play, but whether it cures it is not known yet. The copy change in v0.7.6-slim.9 did not: in a 26-minute session it moved nothing, and the drop was still there.

**Tip:** other programs use the same memory. Wallpaper Engine alone held about 415 MB on the test PC, so pause or close it while you play.

The launcher works the same as in [v0.7.6-slim.8](https://github.com/pitxyqq/vodka-slim/releases/tag/v0.7.6-slim.8). This build also has the changes from [v0.7.6-slim.9](https://github.com/pitxyqq/vodka-slim/releases/tag/v0.7.6-slim.9).

## Check the download

Windows may warn that the publisher is unknown, because the files are not code-signed. GitHub built them from this repository and signed a record of the exact commit. With the [GitHub CLI](https://cli.github.com) you can check it:

```
gh attestation verify vodka-slim-setup.exe --repo pitxyqq/vodka-slim
```

`SHA256SUMS.txt` lists the hash of each file.
