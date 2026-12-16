VODKA tuned for 8 GB graphics cards: lower VRAM use, with nearby detail kept first. Based on upstream v0.7.6.

> **New in this release:** the switch to main VODKA and back. It was tested with the real release files, but not yet by playing after a switch. If something goes wrong, [report it](https://github.com/pitxyqq/vodka-slim/issues/new/choose) and go back to [v0.7.6-slim.6](https://github.com/pitxyqq/vodka-slim/releases/tag/v0.7.6-slim.6).

## Download

- **`vodka-slim-setup.exe`**: the installer. It needs no administrator rights and installs beside upstream VODKA, not over it.
- **`vodka-win64.zip`**: the same build without an installer. Extract all of it to a new folder and run `vodka-launcher.exe`, or `play-without-launcher.cmd` if you don't want the launcher.

On first start, choose your game folder and install the recommended files under **Runtimes**. You need your own copy of the game: no game files are included. If upstream VODKA is already set up, vodka-slim copies its settings on first start and uses the same saves and shader cache. Runtimes are installed separately.

## What's new

**You can try main VODKA from this launcher, and come back.** Click the version number, or open **Settings → Game & Paths**, and choose **Try main VODKA**.

- It installs the latest full release from [skuza-oss/vodka](https://github.com/skuza-oss/vodka), checked against its published checksum. If the install fails, your previous build is put back.
- The vodka-slim launcher stays, and the button becomes **Back to vodka-slim**.
- While main VODKA is installed, the launcher offers its updates. vodka-slim's come back when you switch back.
- The update check looks at both. The switch button names the version you would get, and the launcher tells you once when the other build has a newer release. It never switches by itself.
- Settings, saves, mods and the shader cache are not deleted. The first start after a switch can take a few minutes to prepare shaders.
- Main VODKA does not have vodka-slim's fixes for 8 GB cards.

vodka-slim stays the default. The game code is the same as in [v0.7.6-slim.6](https://github.com/pitxyqq/vodka-slim/releases/tag/v0.7.6-slim.6), which is about long sessions that slow down. That fix has not been measured in a play session yet.

## Check the download

Windows may warn that the publisher is unknown, because the files are not code-signed. GitHub built them from this repository and signed a record of the exact commit. With the [GitHub CLI](https://cli.github.com) you can check it:

```
gh attestation verify vodka-slim-setup.exe --repo pitxyqq/vodka-slim
```

`SHA256SUMS.txt` lists the hash of each file.
