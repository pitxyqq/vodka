VODKA tuned for 8 GB graphics cards: lower VRAM use, with nearby detail kept first. Based on upstream v0.7.6.

> **This is a test build.** It passes the automated tests but has not been measured in the game yet. Please [report how it runs](https://github.com/pitxyqq/vodka-slim/issues/new/choose), good or bad.

## Download

- **`vodka-slim-setup.exe`**: the installer. It needs no administrator rights and installs beside upstream VODKA, not over it.
- **`vodka-win64.zip`**: the same build without an installer. Extract all of it to a new folder and run `vodka-launcher.exe`, or `play-without-launcher.cmd` if you don't want the launcher.

On first start, choose your game folder and install the recommended files under **Runtimes**. You need your own copy of the game: no game files are included. If upstream VODKA is already set up, vodka-slim copies its settings on first start and uses the same saves and shader cache. Runtimes are installed separately.

## What's new

- `play-without-launcher.cmd` starts the game without the launcher. It shares the launcher's saves and game folder.
- The launcher's update check no longer fails when the newest full release has no ZIP. If you run a test build, it offers newer test builds too.
- Mods that add a `dxgi.dll` beside `vodka.exe`, such as Menyoo and ReShade, no longer load into the launcher itself.
- Empty video memory is released when the card gets near its limit, not only once it is past it.
- Geometry no longer keeps mostly empty 64 MB blocks of video memory alive.
- Middle-distance textures keep their detail longer. Far textures are reduced first.
- 33 open upstream pull requests for memory, CPU work and bug fixes. The README lists each one.
- The launcher now gets its updates from vodka-slim, so an update no longer replaces it with upstream VODKA.

## Check the download

Windows may warn that the publisher is unknown, because the files are not code-signed. GitHub built them from this repository and signed a record of the exact commit. With the [GitHub CLI](https://cli.github.com) you can check it:

```
gh attestation verify vodka-slim-setup.exe --repo pitxyqq/vodka-slim
```

`SHA256SUMS.txt` lists the hash of each file.
