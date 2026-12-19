Main VODKA v0.8.1 with a few small changes for 8 GB and smaller cards.

> **Not played yet.** It passed the automated tests, but nobody has played this build. If it crashes or looks wrong, choose **Other versions** under the version number in the launcher to go back to v0.7.7-slim.7, and [report it](https://github.com/pitxyqq/vodka-slim/issues/new/choose).

## Download

- **`vodka-slim-setup.exe`**: the installer. It needs no administrator rights and installs beside upstream VODKA, not over it.
- **`vodka-win64.zip`**: the same build without an installer. Extract all of it to a new folder and run `vodka-launcher.exe`, or `play-without-launcher.cmd` if you don't want the launcher.

On first start, choose your game folder and install the recommended files under **Runtimes**. You need your own copy of the game: no game files are included. If upstream VODKA is already set up, vodka-slim copies its settings on first start and uses the same saves and shader cache. Runtimes are installed separately.

## What's new

- **Everything in main VODKA [v0.8.0](https://github.com/skuza-oss/vodka/releases/tag/v0.8.0) and [v0.8.1](https://github.com/skuza-oss/vodka/releases/tag/v0.8.1):** much lower CPU and VRAM use, native frame generation on RTX 50 cards, AMD crash fixes, and a redesigned launcher, F9 and F10.
- **Keep your shader cache.** The first start may prepare the shaders that changed.
- **One thing main VODKA's own build has and this one does not:** it is compiled with a recording of real play (PGO), which lowers CPU load a little. That recording is not public, so if your processor is the limit, main VODKA may run slightly faster.

## Fixed for RTX 50 cards on NVIDIA drivers 616 to 620

- **The shadow shader now matches main VODKA's.** v0.7.7-slim.7, and probably earlier vodka-slim versions, were built with a newer shader compiler than main uses. VODKA didn't recognise the result and kept its slower workaround for shadows there. Driver 621 and later are not affected. This release ships main's own compiled shaders. How much FPS that gives has not been measured.

## What vodka-slim adds

- **Steadier texture detail in long sessions:** when the game refills freed VRAM within about a minute, the next try to sharpen textures waits longer, so detail swings up and down less. In a simulated half hour with refills after 20 seconds, detail changed about 50 times instead of 284 in main VODKA. The finding comes from a session of almost 4 hours on slim.2; this version still has to be played.
- **About 220 MB more VRAM for textures on an 8 GB card**, from keeping less empty space in the texture heaps.
- **Fewer dropped draws in busy scenes:** each buffer range keeps one descriptor slot per list, so they don't run out ([#3971](https://github.com/skuza-oss/vodka/issues/3971)).
- **Cards under 8 GB stream less:** with a VRAM budget under 5.5 GB, the game streams a quarter of it instead of half. Setting **VRAM limit** in the launcher makes a bigger card behave the same way.
- **Whiter sunlight**, off by default. It moved to **F10 → Graphics → Effects** and is in the launcher too. Game build 1.0.2.1 only.
- **The larp.exe switch beside Play**, **Try main VODKA**, and updates from this repository, all as before.

## What vodka-slim no longer adds

Main VODKA now has its own version of these, so ours were dropped: the 4 KB packing of buffer copies (`LARP_TIGHT_ALIGNMENT` no longer does anything) and the early descriptor and texture fixes.
