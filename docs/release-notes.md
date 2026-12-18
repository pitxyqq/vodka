Upstream VODKA v0.7.7 with a few small fixes for long sessions on 8 GB cards. Everything else in the game is upstream's.

> **This is a test build.** It passes the automated tests. Its fixes come from a 3 h 46 min play test of slim.2, but slim.3 itself has not been played yet. If something goes wrong, [report it](https://github.com/pitxyqq/vodka-slim/issues/new/choose) and use **Try main VODKA** in the launcher.

## Download

- **`vodka-slim-setup.exe`**: the installer. It needs no administrator rights and installs beside upstream VODKA, not over it.
- **`vodka-win64.zip`**: the same build without an installer. Extract all of it to a new folder and run `vodka-launcher.exe`, or `play-without-launcher.cmd` if you don't want the launcher.

On first start, choose your game folder and install the recommended files under **Runtimes**. You need your own copy of the game: no game files are included. If upstream VODKA is already set up, vodka-slim copies its settings on first start and uses the same saves and shader cache. Runtimes are installed separately.

## What's new in slim.3

- **Texture detail settles:** in a 3 h 46 min slim.2 session on an RTX 5060 8 GB, the pressure on streamed textures changed 387 times (30-60 times in upstream sessions), because the game refilled VRAM 10-60 seconds after each lowering. A lowering undone within 40 seconds now makes the next one wait longer. In a simulation that cuts the changes from 144 to 32 per half hour, and full recovery still takes about 4 minutes (8 on upstream).
- **Fewer dropped draws when descriptor slots run short:** in the same session a jump from 2,000 to 10,000 draws a frame once found about 4,000 free slots but no 42 in a row. Upstream's open fix [#4007](https://github.com/skuza-oss/vodka/pull/4007) by Htaie stops a draw list from stranding its unused slots.

## From slim.2

- **Near textures come back sooner:** after VRAM runs short on an 8 GB card, near textures could stay blurred for minutes once the memory was free again. They now recover in about half the time. Offered to upstream as [#3040](https://github.com/skuza-oss/vodka/pull/3040).
- **No running out of descriptor slots in long sessions:** v0.7.7 could use them up in busy scenes, which drops draws and flashes the screen ([#3971](https://github.com/skuza-oss/vodka/issues/3971)). This is upstream's open fix [#3999](https://github.com/skuza-oss/vodka/pull/3999), included early.
- **Removed:** the earlier versions' own memory changes. That includes the card-room check (`LARP_CARD_ROOM`), the streaming budget steps and the tighter margins. Upstream v0.7.7 covers the same ground.

**If you set environment variables for earlier vodka-slim versions,** you can remove them. `LARP_LIGHTING_SPLIT=0` and `LARP_P11_SPLIT=0` are already the default.

## Check the download

Windows may warn that the publisher is unknown, because the files are not code-signed. GitHub built them from this repository and signed a record of the exact commit. With the [GitHub CLI](https://cli.github.com) you can check it:

```
gh attestation verify vodka-slim-setup.exe --repo pitxyqq/vodka-slim
```

`SHA256SUMS.txt` lists the hash of each file.
