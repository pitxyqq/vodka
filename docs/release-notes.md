VODKA tuned for 8 GB graphics cards: lower VRAM use, with nearby detail kept first. Based on upstream v0.7.6.

> **This is a test build.** It passes the automated tests, but has not been played yet, and its effect on speed has not been measured. If something goes wrong, [report it](https://github.com/pitxyqq/vodka-slim/issues/new/choose) and go back to [v0.7.6-slim.8](https://github.com/pitxyqq/vodka-slim/releases/tag/v0.7.6-slim.8).

## Download

- **`vodka-slim-setup.exe`**: the installer. It needs no administrator rights and installs beside upstream VODKA, not over it.
- **`vodka-win64.zip`**: the same build without an installer. Extract all of it to a new folder and run `vodka-launcher.exe`, or `play-without-launcher.cmd` if you don't want the launcher.

On first start, choose your game folder and install the recommended files under **Runtimes**. You need your own copy of the game: no game files are included. If upstream VODKA is already set up, vodka-slim copies its settings on first start and uses the same saves and shader cache. Runtimes are installed separately.

## What's new

**Graphics data no longer gets stuck in the PC's memory on 8 GB cards.**

- vodka-slim moved buffer copies that were idle for two seconds from the graphics card to the PC's memory whenever the card was past its memory target. In a 45-minute session on an RTX 5060 8 GB, that was all the time.
- They could return only below about 3.7 GB of use, and that session used 5.9 to 7.0 GB. So they stayed, and the card read them over the slower PCIe bus from then on.
- Copies now stay on the card until it is close to its budget, and return while there is room. A small memory leak in the same code is fixed too.
- The log's `card memory summary` line says how much moved each way (`copies_to_pc_mb`, `copies_to_card_mb`).

**Newer versions of fixes that were already here:**

- Frame generation counts its short pause after switching off correctly ([#2725](https://github.com/skuza-oss/vodka/pull/2725)).
- Less waiting when the game's memory is read while it changes ([#3431](https://github.com/skuza-oss/vodka/pull/3431)), and fewer reads while looking for shaders ([#2905](https://github.com/skuza-oss/vodka/pull/2905)).
- Mods load in a fixed order, and a second copy of a mod host is skipped ([#3692](https://github.com/skuza-oss/vodka/pull/3692)).
- Small corrections to the audio look-ahead ([#3195](https://github.com/skuza-oss/vodka/pull/3195)), the lighting split ([#3543](https://github.com/skuza-oss/vodka/pull/3543)) and a log counter ([#3265](https://github.com/skuza-oss/vodka/pull/3265)).

The launcher is the same as in [v0.7.6-slim.8](https://github.com/pitxyqq/vodka-slim/releases/tag/v0.7.6-slim.8), with the switch to main VODKA and back.

## Check the download

Windows may warn that the publisher is unknown, because the files are not code-signed. GitHub built them from this repository and signed a record of the exact commit. With the [GitHub CLI](https://cli.github.com) you can check it:

```
gh attestation verify vodka-slim-setup.exe --repo pitxyqq/vodka-slim
```

`SHA256SUMS.txt` lists the hash of each file.
