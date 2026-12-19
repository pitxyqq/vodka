Upstream VODKA v0.7.7 with fixes for 8 GB and smaller cards: less VRAM held idle, and steadier texture detail. Everything else in the game is upstream's.

> **Played on one PC so far** (RTX 5060 8 GB, Series S profile). In the first two hours of one session, slim.5 kept texture detail at full 61% of the time (45% on slim.3, 10% on main VODKA v0.7.7) and the card held about 6.4 GB on average. In equally busy scenes FPS was about the same as slim.3. The sessions covered different scenes, so treat these as a guide. If it crashes for you, [report it](https://github.com/pitxyqq/vodka-slim/issues/new/choose) and use **Try main VODKA** in the launcher.

## Download

- **`vodka-slim-setup.exe`**: the installer. It needs no administrator rights and installs beside upstream VODKA, not over it.
- **`vodka-win64.zip`**: the same build without an installer. Extract all of it to a new folder and run `vodka-launcher.exe`, or `play-without-launcher.cmd` if you don't want the launcher.

On first start, choose your game folder and install the recommended files under **Runtimes**. You need your own copy of the game: no game files are included. If upstream VODKA is already set up, vodka-slim copies its settings on first start and uses the same saves and shader cache. Runtimes are installed separately.

## What's new in slim.7

- **Whiter sunlight, done in the game's own light:** it takes the yellow out of sunlit roads, walls, water and sky. It is **off by default**: turn it on in the game under **F10 → HDR & FX → Whiter sunlight**, or in the launcher, at 25%, 50%, 75% or 100%. It fades in within a few seconds and needs no new shaders.
- **It replaces slim.6's Colour filter**, which recoloured the finished picture. If you used that, set the new option once: the old value is not carried over.
- **Where it comes from:** [VISE](https://github.com/letilav0/VISE) by letilav0 and [No Filter](https://github.com/keiranross/nofilter) by keiranross showed where the game keeps these values. It is also open for main VODKA as [#4304](https://github.com/skuza-oss/vodka/pull/4304).
- **Tested:** short sessions around midday on one PC. Not tested at sunrise, sunset or night, with HDR, or together with the VISE mod. It works with game build 1.0.2.1 only.

Apart from that, the game is the same as slim.5 and slim.6.

## From slim.5

- **vodka.exe or larp.exe beside Play:** a switch next to the Play button picks which name the game starts under. `larp.exe` lets clip recorders such as Medal recognize the game. It is the same option as **Run as larp.exe for Clip Recorders** in Settings → Game, and it locks while the game runs.
- **The choice belongs to this PC:** changing it no longer creates a new settings profile, and switching or sharing profiles leaves it as it is.

The game itself is the same as slim.4.

## From slim.4


In an hour of slim.3 on an RTX 5060 8 GB, the card held about 6.4 GB. About 3.6 GB of that is the driver, DLSS and frame generation, and what the game loads whole, which VODKA can't lower. slim.4 cuts what it can:

- **Buffer copies packed tighter:** upstream's open [#3758](https://github.com/skuza-oss/vodka/pull/3758) by SlickAmogus places them on 4 KB instead of 64 KB where the driver allows it, 728 → 396 MB on their 8 GB card. `LARP_TIGHT_ALIGNMENT=0` turns it off.
- **Less empty space in the texture heaps on cards under 10 GB:** a thirty-second of the budget instead of a sixteenth. In the slim.3 session 378 MB sat free on average; about 220 MB of it now goes to textures instead.
- **Small cards stream less:** with a budget under 6 GB, the game's own streaming target is a quarter of it instead of a third, so the game drops its least important textures before VODKA blurs all of them.
- **Try how a smaller card runs:** set **Video memory limit** in the launcher to 4400 (like a 5 GB card) or 5200 (6 GB). Streaming and texture detail now follow that limit on a card of any size.
- **Two more upstream fixes:** [#4020](https://github.com/skuza-oss/vodka/pull/4020) by Htaie restores mip levels missing from a texture read, and [#4159](https://github.com/skuza-oss/vodka/pull/4159) by akaydesu reserves a submission list's full size.

A 5 GB card will still need lower game settings than ultra.

## From slim.3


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
