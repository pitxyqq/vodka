# vodka-slim

> **Current version: [v0.8.1-slim.3](https://github.com/pitxyqq/vodka-slim/releases/tag/v0.8.1-slim.3).** It is main VODKA v0.8.1 with a few small changes. It passed the automated tests, but has not been played yet.

**[VODKA](https://github.com/skuza-oss/vodka) for 8 GB graphics cards: main VODKA with a few small additions.**

[Install](#install) · [What's different](#whats-different) · [Report a result or a bug](https://github.com/pitxyqq/vodka-slim/issues/new/choose) · [Upstream VODKA](https://github.com/skuza-oss/vodka)

It is an unofficial fork of VODKA by **skuza**: upstream's release with only a few small changes. VODKA v0.8.0 cut its CPU and VRAM use a lot and now does itself much of what this fork used to add for 8 GB cards, so only what still helps is kept. You need your own copy of the game: no game files are included.

**Is it for you?**
- **Yes:** an NVIDIA RTX card with 8 GB. It is developed on an RTX 5060 8 GB with the Series S profile.
- **Probably not:** 16 GB or more. Use [upstream VODKA](https://github.com/skuza-oss/vodka) instead.
- **AMD:** the VRAM limits apply there too, but this fork has not been tested on AMD cards.

## Install

You need Windows 10 or 11 and your own copy of the game.

1. Download [`vodka-slim-setup.exe`](https://github.com/pitxyqq/vodka-slim/releases/latest/download/vodka-slim-setup.exe). Prefer no installer? Extract [`vodka-win64.zip`](https://github.com/pitxyqq/vodka-slim/releases/latest/download/vodka-win64.zip) to a new folder instead. Older versions are under [Releases](https://github.com/pitxyqq/vodka-slim/releases).
2. Start vodka-slim and choose your game folder.
3. Install the recommended files under **Runtimes**, then play.

It needs no administrator rights and installs beside upstream VODKA, not over it. If upstream is already set up, vodka-slim copies its settings on first start and uses the same saves and shader cache. Updates come from this repository: the launcher offers each full release. If you installed a test build (a pre-release), it offers newer test builds too.

**Try main VODKA** (from v0.7.6-slim.7 on), under the version number or in **Settings → Launcher → Version**, installs upstream's latest full game build instead, and then follows upstream's updates. The vodka-slim launcher stays, so **Back to vodka-slim** in the same place undoes it. Settings, saves and the shader cache are kept. From v0.7.6-slim.8 on, the update check looks at both, so the launcher tells you when the other one has a newer release.

<details>
<summary>Play without the launcher</summary>

`play-without-launcher.cmd` is included beside `vodka.exe` from v0.7.6-slim.3 on. Extract `vodka-win64.zip` to a new folder and run it: the first time, it offers to download the runtimes and asks for your game folder. After that it starts the game. Press F10 in the game for graphics options.

You can switch between it and the launcher. If the launcher is set up, the `.cmd` uses the same game, save, cache, key binding and mod folders. Other launcher options, such as resolution and **Run as larp.exe**, apply only in the launcher. To update, run `play-without-launcher.cmd update`: it opens the download page, and you extract the new ZIP over the old folder. To choose another game folder, run `play-without-launcher.cmd folder`.

</details>

<details>
<summary>Can I trust the download?</summary>

Windows may warn that the publisher is unknown, because the files are not code-signed. You don't have to take our word for what is in them: [GitHub builds them](https://github.com/pitxyqq/vodka-slim/blob/main/.github/workflows/release.yml) from this public source and signs a record of the exact commit. With the [GitHub CLI](https://cli.github.com) you can check it:

```
gh attestation verify vodka-slim-setup.exe --repo pitxyqq/vodka-slim
```

</details>

<details>
<summary>Build it yourself</summary>

Install [Git](https://git-scm.com), [Rust](https://rustup.rs) and the Visual Studio C++ build tools, close the game and run [`build-from-source.cmd`](https://github.com/pitxyqq/vodka-slim/blob/main/build-from-source.cmd). It builds the latest `main` in Americas Launcher's `sources\vodka` folder and **discards local source changes there**. Run it again to update.

By hand: run `cargo build --release --locked -p larp` with `RUSTFLAGS=-C target-cpu=x86-64-v3`. The result is `target\release\vodka.exe`. Keep `shader-replace` beside it.

</details>

## What's different

Everything else is upstream's [v0.8.1](https://github.com/skuza-oss/vodka/releases/tag/v0.8.1), unchanged.

1. **Steadier texture detail in long sessions.** When VRAM runs short, VODKA blurs textures and sharpens them again once there is room. On an 8 GB card the game often fills that room within a minute, so detail swings up and down. Here the next try waits longer whenever that happens. In a simulated half hour with refills after 20 seconds, detail changed about 50 times instead of 284.
2. **More VRAM for textures.** Cards under 10 GB keep half as much empty space in the texture heaps, about 220 MB less on an 8 GB card.
3. **Fewer dropped draws in busy scenes.** A busy list could take new descriptor slots until none were left, which drops draws and flashes the screen ([#3971](https://github.com/skuza-oss/vodka/issues/3971)). Here each range keeps one slot per list.
4. **Cards under 8 GB stream less.** With a VRAM budget under 5.5 GB, the game is asked to stream a quarter of it instead of half, so it drops its least important textures first. Setting **VRAM limit** in the launcher makes a bigger card behave the same way.
5. **The launcher** updates from this repository, and can switch to main VODKA and back. A switch beside **Play** starts the game as `vodka.exe` or as `larp.exe`, which clip recorders such as Medal recognize.
6. **Whiter sunlight, if you want it.** **F10 → Graphics → Effects → Whiter sunlight** takes the yellow out of the game's light, in the game itself instead of with a filter on top. It is off (0%) by default.

<details>
<summary>Changed in v0.8.1-slim.3</summary>

- Moved from main VODKA v0.7.7 to v0.8.1, with its CPU and VRAM work, native frame generation on RTX 50 cards, and the new launcher, F9 and F10.
- The replacement shaders are main's own compiled files, checked against their fingerprint. Built with another compiler, as in v0.7.7-slim.7, VODKA kept a slower shadow workaround on RTX 50 cards with NVIDIA drivers 616 to 620.
- Dropped, because v0.8.1 has its own version: the 4 KB packing of buffer copies and the early descriptor and texture fixes.

</details>

<details>
<summary>Earlier versions (based on v0.7.7, no longer all included)</summary>

<details>
<summary>Added in v0.7.7-slim.7</summary>

- **Whiter sunlight** replaces slim.6's Colour filter. The filter recoloured the finished picture; this changes the game's own colour temperature and sun colour, so greys, water and sky lose the yellow and there is no extra pass over the picture. Set it under **F10 → HDR & FX** or in the launcher: 0% (default, unchanged), 25%, 50%, 75% or 100%. It fades in within a few seconds.
- It works with game build 1.0.2.1 only. If you used the Colour filter, set the new option once: the old value is not carried over.
- Sent to main VODKA as [#4304](https://github.com/skuza-oss/vodka/pull/4304). The places in the game come from [VISE](https://github.com/letilav0/VISE) and [No Filter](https://github.com/keiranross/nofilter).
- Tried for short sessions around midday on one PC. Not tested at sunrise, sunset or night, with HDR, or together with VISE.

</details>

<details>
<summary>Added in v0.7.7-slim.6</summary>

- **Colour filter:** makes the yellow sunlight whiter. Set it in the game under **F10 → HDR & FX**, or in the launcher: 0% (default, unchanged), 25%, 50%, 75% or 100%. It changes at once and needs no new shaders. Menus and the HUD keep their colours.
- It is upstream's open [#3069](https://github.com/skuza-oss/vodka/pull/3069) by somacoder, inspired by [No Filter](https://github.com/keiranross/nofilter). The original was hard to see even at 100%, so here it removes more yellow: 50% is about as strong as the original's 100%. Skin is corrected less, so it doesn't turn pink.
- Played for about 75 minutes at 100% on one PC, without a crash. Not tested with HDR.
- With the filter at 0%, the game is the same as slim.5.

</details>

<details>
<summary>Added in v0.7.7-slim.5</summary>

- **vodka.exe or larp.exe beside Play:** a switch next to the Play button picks which name the game starts under. `larp.exe` lets clip recorders such as Medal recognize the game. It is the same option as **Run as larp.exe for Clip Recorders** in Settings → Game, now one click away, and it locks while the game runs.
- The choice now belongs to this PC: changing it no longer creates a new settings profile, and switching or sharing profiles leaves it as it is.
- The game itself is the same as slim.4.

</details>

<details>
<summary>Added in v0.7.7-slim.4</summary>

From an hour of slim.3 on an RTX 5060 8 GB: the card held about 6.4 GB in play. About 3.6 GB of that can't be lowered from inside VODKA: the driver, DLSS and frame generation, textures the game loads whole, and its render targets. slim.4 goes after the rest:

- **Upstream's [#3758](https://github.com/skuza-oss/vodka/pull/3758):** buffer copies packed on 4 KB, about 330 MB less on an 8 GB card. `LARP_TIGHT_ALIGNMENT=0` turns it off.
- **Less empty heap space on cards under 10 GB:** a thirty-second of the budget instead of a sixteenth, about 220 MB less on an 8 GB card.
- **Small cards stream less:** under 6 GB of budget, the game's streaming target is a quarter of it instead of a third, so the game drops its least important textures first.
- **Try a smaller card on yours:** set **Video memory limit** in the launcher to 4400 (a 5 GB card) or 5200 (6 GB). Streaming and texture detail now follow that limit on a card of any size.
- Two more of upstream's open fixes: [#4020](https://github.com/skuza-oss/vodka/pull/4020) by Htaie (restores missing mip levels of a texture) and [#4159](https://github.com/skuza-oss/vodka/pull/4159) by akaydesu.

On 8 GB that is about half a GB more room for textures, so near textures should stay sharp more of the time. A 5 GB card will need lower game settings than ultra: VODKA can't shrink what the driver and the game itself hold.

</details>

<details>
<summary>Added in v0.7.7-slim.3</summary>

From a 3 h 46 min play test of slim.2 on an RTX 5060 8 GB: FPS and stutters were the same as upstream with the same settings, and near textures stayed sharp more of the time. Two things are fixed. The pressure on textures changed 387 times in that session (30-60 on upstream), and it now settles. Once, a jump from 2,000 to 10,000 draws a frame found no run of free descriptor slots; upstream's [#4007](https://github.com/skuza-oss/vodka/pull/4007) wastes fewer of them.

</details>

<details>
<summary>Added in v0.7.7-slim.2</summary>

A fresh start on upstream's v0.7.7 with the two fixes above, replacing everything earlier versions changed in the game itself. It passes upstream's tests and the launcher's, but has not been played yet.

</details>

<details>
<summary>Earlier versions (before v0.7.7-slim.2)</summary>

These notes describe changes that are no longer included.

<details>
<summary>Added in v0.7.7-slim.1</summary>

All of upstream's [v0.7.7](https://github.com/skuza-oss/vodka/releases/tag/v0.7.7), merged with this fork's changes by hand. The combination has not been measured in a play session yet.

- **Less VRAM, from upstream:** freed space for buffer copies is reused instead of growing, ray tracing data is compacted, and unused memory goes back after half a second once the card is over its budget. On their RTX 3070 8 GB, upstream measured 917 MB less in use and 6 to 13% more FPS than v0.7.6. Those numbers are for upstream's build, not this one.
- **Where both had a fix, one was kept:** upstream's for copy memory, draw preparation, sparse memory and ray tracing tables, because it covered this fork's. This fork's for the real card limit (`LARP_CARD_ROOM`), the streaming budgets, the texture margins on small cards and closing command lists on worker threads (`LARP_DEFER_CLOSE=1` goes back to upstream's way).
- **From upstream's launcher:** settings profiles you can save and share, and a retry when a download is cut off.

**The first start takes longer:** shaders are translated again once. Keep the shader cache.

It passes the `larp-gpu` (1646), `larp-hle` (552), `larp` (164) and launcher tests. Three older cache version checks fail, as they did before this change.

</details>

<details>
<summary>Added in v0.7.6-slim.10 (test build)</summary>

- **The budget is what the card really holds:** on an RTX 5060 8 GB, memory past about 6 GB went to the PC's memory while Windows gave a limit of about 6.7 GB and still counted it as on the card. vodka-slim now reads Windows' GPU memory counters once a second and lowers its budget to match when the card is full. `LARP_CARD_ROOM=0` turns this off. `off_card_mb` in the log's `card memory summary` line shows how much is off the card.
- **Streaming budgets come back:** they could stay at their lowest step for the rest of a session. They now return once a step fits, and can go down to 50%.

The limit was measured with a small test program. The effect in the game has not been measured yet. The slim.9 copy change below moved nothing in a 26-minute session, and the frame rate still fell after about 15 minutes.

It passes the `larp-gpu` (1382), `larp-hle` (514) and `larp` (131) unit tests. Three older cache version checks fail, as they did before this change.

</details>

<details>
<summary>Added in v0.7.6-slim.9 (test build), with every pull request</summary>

This comes from reviewing the fork's own changes against the log of a 45-minute session on an RTX 5060 8 GB. It has not been measured in a play session yet.

- **Buffer copies no longer get stuck in the PC's memory:** they were moved there after two idle seconds whenever the card was past its target, which was the whole session, and could return only below about 3.7 GB of use. They now stay until the card is close to its budget, and return while there is room. `LARP_PLACE_MOVE=0` turns all moving off. The `card memory summary` line in the log says how much moved each way.
- **Newer versions of pull requests already here:** [#2725](https://github.com/skuza-oss/vodka/pull/2725), [#2905](https://github.com/skuza-oss/vodka/pull/2905), [#3195](https://github.com/skuza-oss/vodka/pull/3195), [#3265](https://github.com/skuza-oss/vodka/pull/3265), [#3431](https://github.com/skuza-oss/vodka/pull/3431), [#3543](https://github.com/skuza-oss/vodka/pull/3543), [#3692](https://github.com/skuza-oss/vodka/pull/3692).

It passes the `larp-gpu` (1378), `larp-hle` (514), `larp` (131) and launcher tests. Translated shaders are kept. The first start of a new version prepares its pipelines again, which can take a few minutes.

</details>

<details>
<summary>Added in v0.7.6-slim.7 and slim.8</summary>

- **Launcher: try main VODKA and come back.** **Try main VODKA** installs upstream's latest full game build, and **Back to vodka-slim** undoes it. The game code is the same as in v0.7.6-slim.6.
- **Launcher: news from both builds** (slim.8). The update check also looks at the build you are not using, and says so once when it has a newer release.

</details>

<details>
<summary>Added in v0.7.6-slim.6, with every pull request</summary>

This update is about long sessions. In two sessions on an RTX 5060 8 GB, the game ran at about 29 fps while the card was under its memory budget, and at 19 to 23 fps once it was more than 200 MB past it, with a similar number of draws. The driver's own memory grew from 0.9 to 1.65 GB in 90 minutes, and nothing made room for it. These changes have not been measured in a play session yet.

- **Streaming follows the card:** on cards under 10 GB, the streaming budgets step down while the card stays past its budget, to 50% at the lowest, and come back once there has been room for 20 seconds. The budget is what the card really holds: Windows can report several hundred MB more than fits, and moves the rest to slow PC memory without saying so. `LARP_CARD_ROOM=0` goes by the Windows figure alone. The game then gives up what it ranks lowest. `LARP_STREAM_FIT=0` turns this off.
- **Less empty space held:** video memory for buffers is reserved in 32 MB blocks instead of 64 MB on these cards (`LARP_CARD_HEAP_MB=64` restores that). No more blocks are made for buffer copies once the card is past its target ([#3600](https://github.com/skuza-oss/vodka/pull/3600)). Idle geometry goes back sooner when the card is well past its budget ([#3686](https://github.com/skuza-oss/vodka/pull/3686), used here from pressure level 3 instead of 4), and so does ray tracing's instance memory ([#3687](https://github.com/skuza-oss/vodka/pull/3687)). Texture conversion packs its scratch memory tighter ([#3680](https://github.com/skuza-oss/vodka/pull/3680)).
- **Steadier frames:** the frame clock keeps its rhythm when the game repeats its frame rate request ([#3584](https://github.com/skuza-oss/vodka/pull/3584)). Trials of which threads build command lists no longer count the frames right after a switch ([#3579](https://github.com/skuza-oss/vodka/pull/3579)). Fewer global locks and less sorting: [#3592](https://github.com/skuza-oss/vodka/pull/3592), [#3572](https://github.com/skuza-oss/vodka/pull/3572), [#3618](https://github.com/skuza-oss/vodka/pull/3618).
- **Small fixes:** a mod host that fails to load is tried again from a later folder ([#3692](https://github.com/skuza-oss/vodka/pull/3692)), reversing the mouse wheel drops the steps still waiting ([#3589](https://github.com/skuza-oss/vodka/pull/3589)), frame generation falls back if its pacing thread cannot start ([#3542](https://github.com/skuza-oss/vodka/pull/3542)), and log lines behind an error are written in order ([#3656](https://github.com/skuza-oss/vodka/pull/3656)).
- **Launcher:** updates now renew `larp.exe` for clip recorders, and Windows' list of apps shows the right version.
- **Clearer memory figures in the log:** [#3630](https://github.com/skuza-oss/vodka/pull/3630), the streaming budget in use and the empty space in texture memory.

It passes the `larp-gpu` (1374), `larp-hle` (512), `larp` (125), `larp-formats` (101), `larp-core` (31), `larp-pipeline` (22) and launcher tests. Translated shaders are kept. The first start of a new version prepares its pipelines again, which can take a few minutes.

</details>

<details>
<summary>Added in v0.7.6-slim.5, with every pull request</summary>

Figures here are the pull request authors' own. This update as a whole has not been measured in the game yet.

- **VRAM:** a texture pool that was raised for a busy scene comes back down once the card is past its target ([#3521](https://github.com/skuza-oss/vodka/pull/3521)). Screen-sized 8-bit targets no longer share memory with others on cards under 10 GB, which fixes the coloured bands in the Focus view ([#2434](https://github.com/skuza-oss/vodka/pull/2434)). A budget reported as zero while the game starts is ignored ([#3546](https://github.com/skuza-oss/vodka/pull/3546)).
- **Fewer stalls:** the threads that build command lists always run above normal priority again ([#2352](https://github.com/skuza-oss/vodka/pull/2352)), which matters most on CPUs without many spare cores. `LARP_THIN_PRIORITY=normal-unthrottled` still turns that off. Texture uploads and memory release no longer queue up behind one lock ([#2796](https://github.com/skuza-oss/vodka/pull/2796)), and the submitting thread waits less in other places ([#1294](https://github.com/skuza-oss/vodka/pull/1294), [#1119](https://github.com/skuza-oss/vodka/pull/1119), [#2858](https://github.com/skuza-oss/vodka/pull/2858), [#1210](https://github.com/skuza-oss/vodka/pull/1210)).
- **Shorter shader preparation:** it makes only the pipelines that **Play** would ask for, and reads the history as a stream (the preparation part of [#3549](https://github.com/skuza-oss/vodka/pull/3549), and [#2048](https://github.com/skuza-oss/vodka/pull/2048)). With the whole pull request, its author measured 350 s down to about 190 s, and peak memory from 18.3 GB down to 10.6 GB, on an RTX 3070.
- **Image fixes:** car windows no longer break into squares while the camera turns ([#3449](https://github.com/skuza-oss/vodka/pull/3449), which builds on [#2259](https://github.com/skuza-oss/vodka/pull/2259); tested by its author on an RTX 5060 8 GB). Mirrors no longer get black patches with the lighting split on ([#3543](https://github.com/skuza-oss/vodka/pull/3543)). Idle memory copies are refreshed before they are used again ([#2757](https://github.com/skuza-oss/vodka/pull/2757)), and [#3547](https://github.com/skuza-oss/vodka/pull/3547).
- **Less CPU work and memory:** [#2932](https://github.com/skuza-oss/vodka/pull/2932), [#2143](https://github.com/skuza-oss/vodka/pull/2143), [#1693](https://github.com/skuza-oss/vodka/pull/1693), [#1248](https://github.com/skuza-oss/vodka/pull/1248), [#1465](https://github.com/skuza-oss/vodka/pull/1465), [#2069](https://github.com/skuza-oss/vodka/pull/2069), [#1090](https://github.com/skuza-oss/vodka/pull/1090).
- **Less disk use over time:** saved pipelines that no recent version lists and no run has read for 14 days are removed. Adapted from [#2607](https://github.com/skuza-oss/vodka/pull/2607). Nothing is removed in the first 14 days. `LARP_CACHE_MAX_AGE_DAYS=0` keeps everything.
- **Clearer diagnostics:** the hitch line in the log now says whether the game waited for a pipeline ([#3555](https://github.com/skuza-oss/vodka/pull/3555)) or for command lists, and which kind of wait it was. The Perf Advisor gives fewer false memory warnings ([#3508](https://github.com/skuza-oss/vodka/pull/3508)).
- **Small fixes:** [#2137](https://github.com/skuza-oss/vodka/pull/2137), [#2509](https://github.com/skuza-oss/vodka/pull/2509), [#2075](https://github.com/skuza-oss/vodka/pull/2075), [#2074](https://github.com/skuza-oss/vodka/pull/2074).

It passes the `larp-gpu` (1360), `larp-hle` (511), `larp` (124) and launcher tests, except the three `v072_cache_compat` pins that already differed. Translated shaders from v0.7.6-slim.4 are kept, apart from the one behind the car-window fix.

</details>

<details>
<summary>Added in v0.7.6-slim.1 to slim.4, with every pull request</summary>

- **Empty video memory goes back sooner:** geometry tiles get their own 4 MiB heaps ([#2457](https://github.com/skuza-oss/vodka/pull/2457)), so one tile no longer keeps a whole 64 MiB heap alive. Idle buffer, geometry and texture heaps are released while the card is *near* its budget, not only once it is past it (texture heaps adapted from [#3277](https://github.com/skuza-oss/vodka/pull/3277)).
- **Middle-distance textures come back first:** just past its target an 8 GB card now thins only the far texture bands. The middle band gives way in the half of the margin next to the budget.
- **What is on screen is paged out last:** render targets and card buffers get a higher Windows residency priority than streamed textures; staging memory gets a lower one ([#3342](https://github.com/skuza-oss/vodka/pull/3342)). `LARP_RESIDENCY_PRIORITY=0` turns it off.
- **Less system memory held:** [#2892](https://github.com/skuza-oss/vodka/pull/2892), [#2967](https://github.com/skuza-oss/vodka/pull/2967), [#3427](https://github.com/skuza-oss/vodka/pull/3427), [#3089](https://github.com/skuza-oss/vodka/pull/3089).
- **Less CPU work per frame:** [#3348](https://github.com/skuza-oss/vodka/pull/3348), [#3332](https://github.com/skuza-oss/vodka/pull/3332), [#3405](https://github.com/skuza-oss/vodka/pull/3405), [#3484](https://github.com/skuza-oss/vodka/pull/3484), [#3450](https://github.com/skuza-oss/vodka/pull/3450), [#3419](https://github.com/skuza-oss/vodka/pull/3419), [#3396](https://github.com/skuza-oss/vodka/pull/3396), [#3391](https://github.com/skuza-oss/vodka/pull/3391), [#3331](https://github.com/skuza-oss/vodka/pull/3331), [#3411](https://github.com/skuza-oss/vodka/pull/3411), [#3299](https://github.com/skuza-oss/vodka/pull/3299), [#3432](https://github.com/skuza-oss/vodka/pull/3432), [#3434](https://github.com/skuza-oss/vodka/pull/3434), [#3443](https://github.com/skuza-oss/vodka/pull/3443), [#3456](https://github.com/skuza-oss/vodka/pull/3456), [#3457](https://github.com/skuza-oss/vodka/pull/3457), [#3461](https://github.com/skuza-oss/vodka/pull/3461), [#3477](https://github.com/skuza-oss/vodka/pull/3477), [#2954](https://github.com/skuza-oss/vodka/pull/2954). Command lists now close on the worker threads; `LARP_DEFER_CLOSE=1` restores the old order.
- **Correctness:** [#3295](https://github.com/skuza-oss/vodka/pull/3295), [#3327](https://github.com/skuza-oss/vodka/pull/3327), [#3341](https://github.com/skuza-oss/vodka/pull/3341), [#3431](https://github.com/skuza-oss/vodka/pull/3431). **Clearer memory figures in the log and F9:** [#3308](https://github.com/skuza-oss/vodka/pull/3308), [#3423](https://github.com/skuza-oss/vodka/pull/3423), [#3426](https://github.com/skuza-oss/vodka/pull/3426).

This update passes `cargo check` and the `larp-gpu` (1317), `larp-hle` (510) and `larp` (124) tests, except the three `v072_cache_compat` pins that already differed before it, with the same hashes. A new version can still prepare the shaders again, which took about 20 minutes on an i5-14400F.

</details>

<details>
<summary>Carried over from the v0.7.5 version</summary>

- **VRAM budget enforcement on tight cards** ([#3040](https://github.com/skuza-oss/vodka/pull/3040), adapted from #547/#975): wider target margin, copy-placement cap with upscaler reserve, shadow demotion to system RAM under pressure, idle heap/copy trimming — the card stays under its DXGI budget instead of paging into a device removal.
- **Interior texture quality** ([#3040](https://github.com/skuza-oss/vodka/pull/3040), adapted from #2807/#2669/#516): card-only streaming pressure is capped so near textures stay sharp, card-raised thinning unwinds even with a full pool, and a kept-mip floor stops reload thrash.
- **Lighting-split colour striping fix** ([#2784](https://github.com/skuza-oss/vodka/pull/2784) sync-race root fix, plus the NVIDIA-scoped split defaults from #3040).
- **Launcher “Run as larp.exe” alias for clip recorders** ([#1822](https://github.com/skuza-oss/vodka/pull/1822)): opt-in hard-link alias so Medal labels clips correctly; launcher updates renew it (from v0.7.6-slim.6 on), never deletes a foreign `larp.exe`, and mirrors the GPU preference and shader-heap profile to the alias path.
- **Checked small fixes:** #2600 (texture-reader test), #2327 (zero-budget pressure samples), #2306 (F9 over-budget readout), #2770 (compaction allocations), #2886 (descriptor snapshot leak), #2329 (allocator leases), #2557 (launcher budget floor), #2311 (pending-copy heap-growth accounting), #2976 (pending pipeline records).
- **Enhanced low-VRAM tier:** earlier target stop, tighter placement/categories, and faster copy/heap unloading in the over-budget zone.

</details>

</details>

</details>

## Feedback

[Open an issue](https://github.com/pitxyqq/vodka-slim/issues/new/choose) with your card, settings and log. Please report problems with this fork here rather than to upstream. If it helps you, a star makes it easier for other 8 GB players to find.

**This repository and its release ZIP contain no original game files, game code, game assets, saves, caches, or proprietary SDK binaries.** Supply your own copy of the Xbox Series title. The project is independent of the game's developer and publisher. The layer uses replacement HLSL written by hand or adapted from the layer's own shader translation output. See `shaders/replace/README.md` in the source tree.

---

# Upstream VODKA documentation

Everything below is VODKA's own documentation. Its downloads, such as `VODKA-Setup.exe`, are on the [upstream releases page](https://github.com/skuza-oss/vodka/releases) and do not include this fork's changes.

**[💬 Join VODKA on Fluxer](https://fluxer.gg/KWtkSeP9)** · **[☕ Support on Ko-fi](https://ko-fi.com/skuza)**

VODKA (by **skuza**) is a high-performance standalone Windows x64 fork of `larp`, an Xbox Series compatibility layer. It runs the title from a copy you supply and focuses on pushing rendered frame rates, VRAM stability, and effortless PC setup.

## Community & support

- Chat, help and news: [VODKA on Fluxer](https://fluxer.gg/KWtkSeP9)
- Support development: [Ko-fi](https://ko-fi.com/skuza)
- Mirror (code and releases, used by the launcher when GitHub is down): [git.gtahub.st/skuza/vodka](https://git.gtahub.st/skuza/vodka)

## Requirements

- **Minimum GPU** is **NVIDIA RTX** or **AMD Radeon RX 6000+ (RDNA 2+)**, with **8 GB or more of VRAM** on either family. NVIDIA RTX is the tested Windows configuration. GPUs without mesh shaders may show missing objects.
- ⚠️ AMD Radeon support is experimental (RDNA 2 or newer). Even high-end GPUs may crash, show missing textures or fail to start. Start with FSR and frame generation off.
- Selected Radeon RX 7000 cards enable the car glass shader by default. RX 6000, RX 9000 and unrecognized Radeon devices skip it because some drivers hang or crash during compilation. Car windows may appear dark or flicker when it is skipped. Set `LARP_AMD_GLASS_PREPASS=0` before starting the launcher to disable the shader on other Radeon cards.
- Windows 10 or 11 x64 and an x86-64-v3 CPU with AVX2. For experimental Linux support, see the [Linux guide](linux/README.md).
- A Direct3D 12 GPU and driver with enhanced barriers, Shader Model 6.6, Resource Binding Tier 3 for direct descriptor indexing, and support for 32-lane waves. Hardware ray tracing requires DXR. The benchmark below used an RTX 3070 and the Series S preset. Other GPUs, drivers, and the Series X preset may behave differently. [Direct3D 12 descriptor indexing requirements](https://microsoft.github.io/DirectX-Specs/d3d/HLSL_SM_6_6_DynamicResources.html#device-capability).
- On Windows, Microsoft Direct3D 12 Agility SDK 1.620.2 beside the executable. The downloader also offers DLSS, FidelityFX, Streamline, and SDL3 for the features you use.

## Quick start

For a per-user Windows installation, download `VODKA-Setup.exe` and `SHA256SUMS.txt` from the same release. Compare the installer hash using `Get-FileHash -Algorithm SHA256 .\VODKA-Setup.exe` before running it. Choose a dedicated VODKA folder.

For a portable installation, download `vodka-win64.zip` and `SHA256SUMS.txt` from the same release. Compare the listed hash with the output of `Get-FileHash -Algorithm SHA256 .\vodka-win64.zip`, then extract the ZIP to a writable folder outside your game directory.

To keep launcher settings beside the executable, create an empty file named `vodka-portable.txt` next to `vodka-launcher.exe` before first launch. Existing saves and settings stay where they are.

New installations follow the Windows display language. Choose **Settings → Launcher → Language** to switch languages or return to **System Default**. This setting only changes the launcher. The game has its own text and subtitle setting.

With multiple controllers connected, Auto checks for duplicate input from remapping software. This can delay PlayStation buttons and triggers by about 16 ms. Two simultaneous button presses on different controllers can look like a duplicate.

If a PlayStation controller does not respond, install **SDL3** under **System → Runtimes** and choose **SDL** under **Settings → Controls → PlayStation controller input**. Restart the game. **Native** gives the controller priority and pauses other controllers while it reports input. **Auto** respects your existing environment overrides. Switching input modes keeps your saved trigger and vibration preferences.

If the mouse pointer stays visible while you use a controller, try setting `LARP_HIDE_PAD_CURSOR=1`. You can also edit `bindings.ini` during play. The game reloads saved changes automatically.

### GUI launcher

Keep `vodka-launcher.exe` beside `vodka.exe`. The redesigned single-window launcher opens with H5 branding and the Dawn startup splash.

1. Choose your game folder in **Settings → Launcher → Folders**. You can also change the paths for saves, settings and the shader cache there.
2. The launcher automatically installs missing runtimes recommended for your GPU. Open **System → Runtimes** to install optional components or select **Repair** for files that fail verification. To manage downloads yourself, turn off **Install runtimes automatically** in **Settings → Launcher**.
3. In **Settings → Graphics**, choose a console profile under **Console quality** and a separate **Quality preset**. **Undo** restores only the settings affected by your last profile or preset change in this session.
4. Set resolution, HDR and the frame rate limit in **Settings → Display**. Remap keys in **Settings → Controls → Key bindings**. Changes save automatically. Select **Play** to start the game.

If the launcher reports a missing Microsoft Edge WebView2 Runtime, install or repair the Evergreen Runtime and reopen the launcher. The `vodka.exe` command line works without WebView2.

To watch the opening videos, turn off **Settings → Game → Skip intro videos** before starting the game.

**Go back to an older version** in **Settings → Launcher → Version → Other versions**. Select an eligible stable release from v0.4.15 onward, then confirm **Install and restart**. This changes the VODKA launcher and runtime together. Game files, saves and caches stay in place. Older launchers may ignore newer settings, so keep a copy of custom settings and shaders. Use **Check for updates** to return to the latest release.

### In-game settings and performance

- **F9** cycles through the compact overlay, the full overlay and off. Both show the running VODKA version, FPS and frame time. The full view plots the last 120 frames and marks hitches with a dot and their duration.
- **F10** opens **Graphics**, **Display**, **Controls**, **Key bindings** and **Advanced**. Click a tab, scroll the list and drag sliders, or use Tab and the arrow keys. On a controller, use the shoulder buttons and D-pad. The info panel shows when each change takes effect. Set the resolution in the launcher before starting the game.
- To restore one setting, choose **Reset to default**, press Delete or use X on a controller. An orange dot marks a saved value that differs from the default.

Find these settings under **F10 → Display → Overlays**. The launcher also offers performance overlay size and alerts.

- **Performance overlay size** scales F9 from 75% to 200% (default 100%). Enable **Performance overlay** in the launcher to see the size control there. The panel shrinks to fit. `LARP_PANEL_SCALE` overrides the saved size.
- **Performance overlay position** moves F9 to any corner. The default is top left. Set `LARP_PANEL_POSITION` to `top-left`, `top-right`, `bottom-left` or `bottom-right` to override `panel_position`.
- **Settings menu size** scales F10 from 75% to 115% (default 100%). `LARP_MENU_SCALE` overrides `menu_scale`.
- **Overlay opacity** sets the background of F9, F10 and notices from 40% to 100% (default 80%). `LARP_OVERLAY_OPACITY` overrides `overlay_opacity`. Both percentage overrides accept `85`, `85%` or `0.85`. F10 saves these choices in `settings.ini`.
- Open **F10 → Display → Performance alerts** to change the default **Auto** mode. Press **F11** during a warning to dismiss alerts until you restart the game. **Always** shows what limits FPS at the top of the screen. In this mode, **F11** hides or shows the bar. Choose **Off** to stop alerts.

### First-person camera

On game version 1.0.2.1, turn on **First-person view** under **F10 → Display → Camera** or **Settings → Game → Camera** in the launcher. **F7** switches views. **First-person field of view** sets the horizontal angle at 16:9 from 70° to 120°. Zoom and camera effects can change the visible angle. Use **Reset to default** in F10 to restore the original angle.

### HDR

Turn on HDR in Windows, enable **HDR** in **Settings → Display**, then restart the game. Adjust the four sliders there or under **F10 → Display → Brightness and HDR** while playing. Each slider overrides the game’s HDR menu until you reset it to default.

- **Peak brightness** (`hdr_peak_brightness`) sets the brightest highlights. Match your display's peak brightness. Choose 400 to 2000 nits in steps of 100, or 2500, 3000 or 4000. The game defaults to 1000.
- **Black level** (`hdr_black_level`) controls shadow depth. Lower values give deeper blacks.
- **Picture brightness** (`hdr_brightness`) controls overall brightness within the peak limit. Both brightness and black level range from 0 to 100 in steps of 5 and default to 50.
- **HUD brightness** (`hdr_paper_white`) sets the brightness of the HUD, menus and overlays. Choose 80, 100, 120, 150 (default), 180, 203, 250, 300, 400 or 500 nits. Direct `vodka.exe` launches also accept `LARP_HDR_PAPER_WHITE` from 80 to 500. The launcher clears this variable, so use the slider when launching from there.

If the picture starts dim, change **Picture brightness** under **F10 → Display** and change it back. The game normally gets a one-frame black level adjustment shortly after the world appears to refresh its HDR settings. Set `LARP_HDR_REFRESH=0` to disable this startup workaround for troubleshooting.

### Linux launcher

Windows and Linux use the same Tauri launcher. On Linux, install GTK 3 and WebKitGTK 4.1, extract `vodka-linux-x86_64.tar.gz` on a Linux filesystem and run `./vodka-launcher` inside the extracted `vodka` directory. In **System**, choose Proton with umu or an initialized Wine prefix for the Windows runtime, then select **Check setup**. Linux support is experimental. See the [Linux guide](linux/README.md) for dependencies, manual updates and command-line helpers.

### Command line

Open PowerShell in the extracted folder. This example downloads the Direct3D runtime, DLSS, Streamline, MFG-Unlocker (for RTX 20/30/40 DLSS Frame Generation), FidelityFX, and SDL3. Use `-Components D3D12` for the Direct3D runtime alone. The downloader verifies pinned SHA-256 digests and saves upstream license terms beside them.

```powershell
.\scripts\get-runtimes.ps1 -Components D3D12,DLSS,Streamline,MFG,FSR,SDL3
$env:LARP_DLSS_PATH = Join-Path $PWD.Path 'dlss'
$env:LARP_STREAMLINE_DIR = Join-Path $PWD.Path 'streamline'
$env:LARP_MFG_UNLOCKER = Join-Path $PWD.Path 'mfg\MFGUnlocker.dll'
$env:LARP_FSR_PATH = Join-Path $PWD.Path 'fsr'
$env:LARP_RESOLUTION = '1920x1080'
$env:LARP_FRAME_RATE = '60'
.\vodka.exe run 'F:\Games\Xbox Series Title\game_scarlett_master.exe' --execute --console series-s
```

Run `.\vodka.exe config` to see the active data and cache paths. On Windows they default to `%LOCALAPPDATA%\larp\data` and `%LOCALAPPDATA%\larp\cache`. If a `data` or `cache` folder already exists beside `vodka.exe`, as in a portable installation, that folder is used instead, and the launcher picks it up on first run too. Set `LARP_DATA_DIR` and `LARP_CACHE_DIR` to use other locations outside the source checkout.

Saved pipelines that no recent version lists and no run has read for 14 days are removed from the cache in the background, ten minutes after the game starts. Otherwise each update that changes a shader, and each driver update, leaves files behind that nothing uses again. vodka-slim first records what is in use for 14 days and removes nothing until then. Set `LARP_CACHE_MAX_AGE_DAYS` to another number of days, or to `0` to keep everything. Saves, settings, translated shaders and the pipeline lists are never removed.

### DLSS 5 Neural Rendering

Neural Rendering is experimental and off by default. It requires native Windows, an active upscaler and a current NVIDIA driver. Install the model under **System → Runtimes**. GeForce RTX 50 and recognized RTX PRO Blackwell workstation and laptop GPUs require a signed NVIDIA model and confirmation from NGX. GeForce RTX 20/30/40 and recognized RTX A-series and RTX Ada workstation and laptop GPUs prefer the signed model and can use the SHA-256-verified openNR fallback with driver 610.88 or newer. A model number alone, such as RTX 5000, does not identify the architecture.

### Native DLSS Frame Generation on RTX 20/30/40/50 (Built-in MFG-Unlocker)

On NVIDIA RTX GPUs (including RTX 20/30/40 series), the launcher integrates [Universal MFG-Unlocker v1.7.3](https://github.com/dashdogy/MFG-Unlocker) directly alongside NVIDIA Streamline so you get **native DLSS Frame Generation (2×–4×) + NVIDIA Reflex** with much higher visual quality than FSR Frame Generation:

```ini
upscaler = dlss
upscaler_mode = quality
frame_generator = dlss
frame_generation = 2x
reflex = on
```

Game Default (TAAU) uses the game’s own upscaler. At 1920×1080 it renders at 1280×720. Existing `upscaler = off` settings keep this behavior.

`upscaler_mode` takes `native` (DLAA with DLSS), `ultra quality`, `quality`, `balanced`, `performance` or `ultra performance`.

For Series S DLAA, select an output resolution up to 2560×1440, then choose DLSS and Native / DLAA. Auto works if it selects DLSS. Native mode is experimental on Series S and falls back to Quality if the memory checks fail.

With DLSS, FSR or XeSS, Auto selects Quality on Series S and Performance on Series X. Scaled render sizes round to whole 16-pixel tiles to keep reflection buffers aligned: at 1920×1080, Quality renders at 1280×720 and Performance renders at 960×544 on either profile (1920×1088 for Series X Performance at 3840×2160). DLAA uses the exact output resolution. The launcher shows the expected input size beside each mode. Press F9 to see the game’s actual render and output sizes. The separate DLSS model preset changes how DLSS processes the image.

**XeSS frame generation** requires **Intel XeSS** from **System → Runtimes**. In **Settings → Graphics**, set **Frame generation** to **2x**, then select **XeSS** under **Frame generation type** on NVIDIA or AMD. Restart the game. You can keep DLSS as your upscaler. This selects Intel’s swap chain and skips MFG Unlocker. It does not load a separate XeSS engine from an external SM86 pack.

FSR is also available for both upscaler and frame generator (`frame_generator = fsr`, `frame_generation = 2x`). The benchmark figures below count native rendered frames with frame generation disabled.

### PC recommendations and save imports

Open **System → Health → PC recommendations** to check the page file, GPU selection, driver, NVIDIA shader cache profile, hardware-accelerated GPU scheduling, game files, controller remappers, overlays, RAM, disk space and VRAM settings. **Apply all recommended** applies eligible fixes together. Page file and GPU scheduling changes require administrator approval and a restart.

To import LarpCity saves, open **Saves**. The launcher backs up your current VODKA saves before importing.

### Mods

Open **Mods → Folders** in the launcher and select **Open folder**. Copy trusted `.dll` or `.asi` files directly into the `mods` folder beside `vodka.exe`. Return to the launcher to refresh the list. Mods can access your files and run code on your PC.

Close the game before switching mods on or off. The next launch uses the enabled files. Check **System → Logs** for load errors. The optional extra folder is searched first. Duplicate names can be skipped, and ViceHook manages nearby ASI files.

**Native mods** and **VISE** are separate. Disabling native mods leaves VISE active. If VISE is installed, manage its loader, plugins and scripts in its own section. Luau scripts need `vise-luau.asi`. The launcher leaves conflicting files alone.

For command-line use, `LARP_MODS_DIR` adds a search folder and `LARP_NO_MODS=1` disables native mods. Native loading is based on LarpCity.

### Ultrawide (built-in VI-Ultrawide)

Turn on **Ultrawide** in **Settings → Display** (or set `LARP_ULTRAWIDE=1`) to play at your monitor's own resolution: 21:9, 32:9 or any other shape, with the HUD and menus laid out for it and the loading art fitted. It is [VI-Ultrawide](https://github.com/outcome/VI-Ultrawide) by **outcome**, built into `vodka.exe` (no `dxgi.dll` needed). Its options (a fixed `res_x`/`res_y` instead of the monitor's, `fov_scale`, `hud_scale`, `disable_upscaling`, ...) are in `ultrawide\uw-options.ini` beside `vodka.exe`, created on the first start with it on. Off by default; 16:9 players need nothing.

**Ultrawide and 16:10 monitors** — Choose **3440×1440** or a 16:10 size under **Resolution**, or set `LARP_RESOLUTION` to a preset such as `3440x1440`. These presets use VI-Ultrawide’s resolution, aspect ratio and UI fixes automatically, even with the Ultrawide toggle off. They ignore `uw-options.ini`. To return to a standard mode, turn off Ultrawide and choose Default or a 16:9 resolution.

### Mouse and keyboard

Use **F10 → Controls** for aim sensitivity, driving, **Extra PC keys** and **Button icons**. Open **F10 → Key bindings** to remap an action. Select its key, then press a new key or mouse button. Esc cancels and Delete clears the binding.

Extra PC keys include **H** for headlights, **G** for quick throw or detonation, **X** to switch shoulders, **Ctrl** to dive and the right mouse button to aim from a vehicle without braking. Controls are adapted from `CNF-Mouse-Keyboard`, `Night6767/NativeKeyboardandMouse`, `Darner` and `larpcity/larp` (GPL-3.0-or-later).

Keep your current controller scheme. With the default keyboard bindings, use **Shift** to run, **Space** to jump or use the handbrake, **Ctrl** to crouch or lean, **N** for the horn, and **Enter** to confirm menus. For automatic repeated taps, bind **Shift** to **Auto-sprint** under **F10 → Key bindings** and choose **Tap** under **F10 → Controls → Sprint input**. To mute controller feedback, set **Vibration & Haptics Strength** to **0** in the game's controller settings.

**Partial trigger pressure** — For a minigame that needs a steady trigger, hold **U** for LT or **O** for RT. Each starts at 50%. For a single-trigger prompt, a vehicle interaction, or a minigame that doesn't detect these keys, hold **Alt** as well (the default **RightStickMouse** modifier).

| Hold | Decrease | Increase |
| --- | --- | --- |
| **U** for LT | **7** | **8** |
| **O** for RT | **9** | **0** |

Use the top row of number keys. Release the number to keep that pressure, then release **U** or **O** to let go of the trigger. You can hold both triggers at different levels. For example, to steady engine RPM, hold **Alt + O**, tap **9** or **0** until the gauge is in range, then keep holding **Alt + O**. Existing key assignments take priority. In detected two-trigger minigames, the mouse buttons also raise pressure gradually while held and lower it on release.

With **Keyboard vehicle controls** on, pilots use **W/S** for throttle, **Shift/Ctrl** for pitch, **Q/E** for yaw and **G** for landing gear. Throttle follows the forward and back bindings. Choose two non-conflicting pitch keys under **F10 → Key bindings → Aircraft** or **Vehicles and aircraft** in the launcher to keep those keys on throttle. If either direction has no usable key, forward and back control pitch instead.

**Other shortcuts** · `F5` temporarily use on-foot controls · `F6` lock or unlock the cursor · `F7` switch views · `F8` cycle vehicle camera auto-center · `[` / `]` adjust aim sensitivity · `Alt+Enter` toggle borderless fullscreen.

### Photo mode export

Use the game's capture action in photo mode to save a full-size SDR PNG. The file is in the `screenshots` folder under Vodka's active data directory. Run `vodka.exe config` to see the directory, or set `LARP_DATA_DIR` to choose it. HDR10 captures are converted to SDR for the PNG.

### Effects

Find these settings under **Settings → Graphics → Effects** in the launcher and **F10 → Graphics → Effects** in game. You can also edit `settings.ini`.

- **Motion blur** (`motion_blur`) blurs camera and object movement.
- **Depth of field** (`depth_of_field` / `LARP_DEPTH_OF_FIELD=0`) keeps everything in focus when off.
- **Vignette** (`vignette` / `LARP_VIGNETTE=0`) darkens the corners. Turning it off rebuilds about 13 shaders at the next launch.
- **Aim and speed vignette** (`aim_vignette` / `LARP_AIM_VIGNETTE=0`) darkens the corners and changes exposure while aiming or driving fast. Requires version 1.0.2.1.
- **Dark screen edges** (`dark_edges` / `LARP_DARK_EDGES=0`) darkens the borders. Turn it back on if you see blocky edges.
- **Heat haze** (`heat_haze` / `LARP_HEAT_HAZE=0`) adds a shimmer above hot surfaces. Turning it off leaves the sky and atmosphere intact.

The five effects below **Motion blur** are experimental and default to **On**.

**Whiter sunlight** (`whiter_sunlight` / `LARP_WHITER_SUNLIGHT=0..100`) takes the yellow out of the game's own light. Choose 0% (default, unchanged), 25%, 50%, 75% or 100%. It changes live and rebuilds no shaders. Requires version 1.0.2.1.

## Performance

Measured on an **RTX 3070 8 GB** + **Ryzen 5 7600 (6C/12T)**, Xbox Series S preset, **1920×1080**, **DLSS Quality (Preset K)**, **Hardware Ray Tracing ON**, **Native / Frame Generation OFF**, 8 subrender workers, warm caches:

### VODKA v0.4.0 vs LarpCity `v1.2.6-rc.2` (Back-to-Back Warm Runs, `-NoCardTimes`)

| Benchmark | **VODKA v0.4.0** | LarpCity `v1.2.6-rc.2` (`06c7b857`) | Gain |
| --- | ---: | ---: | ---: |
| **City — Median (120 s open world)** | **`30.4 fps`** (`33.0 ms`) | `25.4 fps` (`39.4 ms`) | **+19.7%** (`+5.0 fps` / `-6.4 ms`) |
| **City — Matched Draws (`8.4k–9.1k`)** | **`29.8 fps`** | `26.0 fps` | **+14.6%** (`+3.8 fps`) |
| **City — 1% Low (p99 frametime)** | **`23.4 fps`** (`42.8 ms`) | `20.4 fps` (`49.1 ms`) | **+14.7%** (`+3.0 fps`) |
| **City — CPU Frame Prep** | **`3.9 ms`** | `6.3 ms` | **-38.1%** (`-2.4 ms`) |
| **Prologue — Median (best of 2 `rc.2`)** | **`47.0 fps`** | `43.2 fps` | **+8.8%** (`+3.8 fps`) |
| **Prologue — 1% Low (p99 frametime)** | **`36.2 fps`** | `33.0 fps` | **+9.7%** (`+3.2 fps`) |
| **Prologue — Peak VRAM** | **`6,122 MB`** | `6,414 MB` | **-292 MB** |

### Deterministic Prologue Cutscene (Historical Progression, `-NoCardTimes`)

| Metric / Draw Band | Original `cnf` v2 (`ce75e9b`) | **VODKA v0.2.2** | **VODKA v0.3.0 (Fat LTO + PGO)** | Gain vs `cnf` v2 |
| --- | --- | --- | --- | --- |
| **Overall Median FPS** | `40.20 fps` (`25.60 ms`) | `49.70 fps` (`20.10 ms`) | **`49.70 fps`** (`20.10 ms`) | **+23.6%** (`-5.50 ms`) |
| **Overall Mean FPS** | `36.34 fps` | `45.59 fps` | **`47.11 fps`** | **+29.6%** |
| **500–2000 draws** (interior / close-ups) | `43.80 fps` (`23.90 ms`) | `52.50 fps` (`19.10 ms`) | **`55.20 fps`** (`18.10 ms`) | **+26.0%** (`-5.80 ms`) |
| **3000–4500 draws** (heavy outdoor / water) | `27.60 fps` (`36.20 ms`) | `35.90 fps` (`27.80 ms`) | **`38.60 fps`** | **+39.9%** |
| **4500–7000 draws** (peak complexity) | `31.50 fps` (`31.70 ms`) | `35.90 fps` (`27.80 ms`) | **`36.90 fps`** | **+17.1%** |
| **Time to World Entry** | `60.5 s` | `52.4 s` | **`42.4 s`** | **-29.9%** (`-18.1 s`) |
| **Peak VRAM** | `7511 MB` | `7428 MB` | **`6415 MB`** | **-1096 MB** |

### Apples-to-Apples Same-Path `v0.2.2` → `v0.3.0` Progression (`LARP_CARD_TIMES=1`, `-Fast`)

| Build (same binary path & warm cache) | Overall Median | Mean | 1% Low | CPU Prep Median | `500–2000` draws | `3000–4500` draws |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| **VODKA v0.2.2** baseline | `38.70 fps` (`26.00 ms`) | `39.67 fps` | `25.40 fps` | `6.20 ms` | `49.50 fps` (`22.00 ms`) | `30.20 fps` |
| **VODKA v0.3.0 (Fat LTO + PGO)** | **`50.00 fps`** (`20.00 ms`) | **`47.14 fps`** | **`33.40 fps`** | **`3.00 ms`** | **`55.70 fps`** (`18.40 ms`) | **`37.60 fps`** |
| **Net `v0.3.0` Gain vs `v0.2.2`** | **+11.30 FPS (+29.2%)** | **+7.47 FPS** | **+8.00 FPS (+31.5%)** | **-3.20 ms (>2×)** | **+6.20 FPS (-3.60 ms)** | **+7.40 FPS (+24.5%)** |

### Open-World City Stress Test (`v0.3.0`, 15 s warmup + 120 s measurement, `-NoCardTimes`, 7000+ draws)

- **Overall:** **`33.00 fps` median** (`30.30 ms`), **`32.96 fps` mean**, **`48.4 s` world entry**, **`5867 MB` peak VRAM** (with NVIDIA DXCache trimmer reclaiming up to **~3.0 GB** of system RAM working set and `sendprep` gaining up to **1.29 ms/frame** of CPU/GPU overlap).
- **By draw band:** `3000–4500`: **`37.70 fps`** · `4500–7000`: **`33.10 fps`** · `7000+`: **`32.00 fps`** (`31.30 ms`).

In addition to Sprints 1–8 (which cut D3D12 command-list submissions from **152.5 to 78 lists/frame** and stripped >28,000 static DXIL instructions while keeping bit-exact unfused `SV_Position` invariance), `v0.3.0` adds Fat LTO + Prologue/City PGO (`x86-64-v3`), `RaytraceVBuffer` release-counter removal & `RAY_FLAG_SKIP_PROCEDURAL_PRIMITIVES` across 81 compute RT shaders, VRAM `LiveSlab` + `PREFER_FAST_TRACE` DXR acceleration, lock-free descriptor & region hot paths, 8 GB VRAM size-segregated heaps + `ownedslab` + `placeline`, split `sendprep` submissions, the complete **Gimzzy v3.0.0** audio-crackling and RAM/VRAM leak fix pack, and `larp-shader` exact mesh output counts & native f16/interp fixes. See the [changelog](CHANGELOG.md) for full details.

### Offline shader prewarming

To pre-translate shaders into the active `LARP_CACHE_DIR\shaders` cache before launching (also integrated into the GUI launcher):

```powershell
.\vodka.exe prepare-shaders 'F:\Games\Xbox Series Title' --pipelines
```

Choose **Settings → Advanced → Shader preparation**. All modes translate shaders. **Fast** stops there. On hardware, **Balanced** also prepares the same compute pipelines used during play. **Full**, the launcher default, additionally translates quad-mask pixel shaders recorded during earlier play. Graphics pipelines still need the game's actual render state and are prepared at launch. With `LARP_WARP=1`, Balanced checks compute and previously drawn shaders, and Full checks all translated shaders. These software checks leave hardware pipeline blobs alone.

On the command line, use `--prepare-mode full`, `--prepare-mode balanced` or `--prepare-mode fast`. The CLI defaults to Fast. The existing `--pipelines` flag selects Full and cannot be combined with `--prepare-mode`.

Hardware preparation checks each saved compute pipeline on the current driver. It can repair stale or damaged entries without clearing the rest of the cache.

## Diagnosing long frames

For a repeatable GPU crash, enable **Settings → Advanced → GPU crash diagnostics** before launching again. This adds diagnostic overhead. Turn it off after collecting the log. Command-line users can set `LARP_D3D12_DRED=hw` for hardware breadcrumbs on supported devices.

Keep the shader cache when updating. Upgrading to v0.7.7 requires one shader rebuild. Future updates can reuse unchanged translations when your GPU profile and settings match the verified shader table. The first launch can take longer while VODKA refreshes the pipeline manifest. It loads previously used pipelines and shadow casters while there is enough free RAM and Windows commit space.

The log reports frame intervals of 65 ms or more after startup. Search for `hitch: frame interval` and `DLSS frame generation: paused`. Times are in milliseconds. The preparation, wait and presentation counters can overlap, so adding them can overstate the delay.

Each hitch report shows the time and volume of data copied from the game's memory during preparation (`copies_ms`, `copies_mb`). `copyback_ms` measures time spent comparing and copying results back, and `copyback_mb` counts the data that changed. Both pairs measure activity between consecutive presents. Worker activity can cross frame boundaries, so compare several reports from the same view before attributing a slowdown to copying or streaming.

Optional environment variables for troubleshooting are listed below. Restart the game after changing one.

| Variable | Effect |
| --- | --- |
| `LARP_HITCH_MS=100` | Log frames of 100 ms or longer. Set to `0` to disable these reports. Unset, frames of 65 ms or longer are logged, or of twice the typical frame time when the game runs slower than that. |
| `LARP_HOST_RAM_FLOOR_MB=768` | Skip new optional GPU copies when free system memory drops below 768 MiB. Off by default. Host copies may take more memory and run slower. |
| `LARP_THIN_PRIORITY=normal` | Restore the previous translator thread priority and Windows power policy. |
| `LARP_THIN_PRIORITY=normal-unthrottled` | Keep translator threads at normal priority while requesting the same Windows power policy as the default demand mode. Use this to test priority inheritance separately from power throttling. |
| `LARP_REFLEX_CPU_SLEEP=always` | Let Reflex delay every game tick when it runs directly through the NVIDIA driver. By default (`auto`), VODKA skips that delay and pauses the driver's low latency mode while the processor limits the frame rate and the driver reports idle GPU time, and restores both when the GPU becomes the limit or the driver gives no report. `never` also skips it when the GPU is the limit. Frame generation keeps the delay in every mode. Has no effect when Reflex runs through Streamline. See [which Reflex setting applies](#which-reflex-setting-applies). |
| `LARP_BG_ECORES=0` | Disable background efficiency-core placement on hybrid CPUs. |
| `LARP_ADAPTIVE_MIP_LIMITS=1` | Experimental. Allow up to four times as many texture requests per frame after two slow frames. Keeps the game's page budget and returns to normal under RAM or VRAM pressure. Off by default. |
| `LARP_IN_WORLD_PIPELINE_WORKERS=2` | Limit pipeline workers after startup to two, capped by the startup worker count. |
| `LARP_LAZY_PIPELINES=1` | Skip replay of the full pipeline list. Compute, bake, cull and previously used graphics pipelines still load at startup. Leave Lazy Pipeline Compilation off for the smoothest first visit to a scene. |
| `LARP_PIPELINE_BANNER=startup` | Show compilation progress only during startup. The launcher's hide option still takes precedence. |
| `LARP_KEEP_GRAPHICS_PIPELINES=base` | Keep extra base pipelines in RAM. `all` adds quad variants. Both can increase startup time and memory use. Extra retention stops below 4 GiB of physical or commit headroom. Leave unset for selective preloading. |
| `LARP_RR_PREWARM_SR=0` | Skip early creation of the fallback upscaler on high-memory GPUs. |
| `LARP_DLSS_KEEP_SR=1` | Keep Super Resolution resident alongside Ray Reconstruction on all GPUs. By default, GPUs under 10 GiB DXGI budget (or with under 1 GiB headroom) release idle Super Resolution after 3 s of clean Ray Reconstruction to avoid duplicate VRAM use, with a 15 s backoff if the game alternates rapidly. Set `=0` to always release on any GPU. |
| `LARP_XMEM_SMALL_ARENA=0` | Give each of the title's small blocks of 2 MiB pages a reservation of its own again. By default they take places in large arenas reserved once, which keeps frame pacing even in long sessions. |

### Which Reflex setting applies

Before each game tick, the first rule that matches decides whether Reflex may delay it. Frame markers continue whenever Reflex is on.

1. **Reflex is off:** there is no delay and there are no markers. DLSS Frame Generation turns Reflex on when it is set to off. XeSS Frame Generation pauses Reflex unless `LARP_REFLEX_WITH_XEFG=1` is set.
2. **Reflex runs through Streamline:** the log shows `Reflex: through Streamline`. `LARP_REFLEX_CPU_SLEEP` has no effect.
   1. `LARP_SL_REFLEX_SLEEP=1` always allows the delay and `LARP_SL_REFLEX_SLEEP=0` always skips it.
   2. A frame limit set by `LARP_SL_REFLEX_LIMIT` keeps the delay.
   3. The delay is skipped while DLSS Frame Generation runs with MFG Unlocker or DLSS INT8. It stays on in all other cases, including native DLSS Frame Generation.
3. **Reflex runs directly through the NVIDIA driver:** frame generation that is requested or running keeps the delay, whatever `LARP_REFLEX_CPU_SLEEP` says. Otherwise `always`, `never` or `auto` decides. `LARP_SL_REFLEX_SLEEP` and `LARP_SL_REFLEX_LIMIT` have no effect.

Scheduling, pipeline retention and long-frame diagnostics incorporate work from [recompdev/Tequila v0.1.0](https://github.com/recompdev/tequila/tree/b1bafc74a939a183e36f98b175cb277c15a50b1f) under the GNU GPL.

## Build from source

Install Rust via rustup, Visual Studio Build Tools with the C++ x64 workload and Windows SDK, and an x64 DirectX Shader Compiler. This checkout specifies its Rust toolchain in `rust-toolchain.toml`. Set `DXC` to select a specific compiler. The launcher also needs Node.js 24, pnpm 11 and WebView2. Install NSIS for the Windows installer.

Run checks from the repository root in PowerShell. The launcher check installs the locked dependencies and builds the web UI before compiling the Tauri tests. These checks do not require game files.

```powershell
.\scripts\check.ps1                   # Runtime and launcher
.\scripts\check.ps1 -Scope Runtime    # Runtime only
.\scripts\check.ps1 -Scope Launcher   # Launcher only
.\scripts\tests\build-release.ps1     # Temporary packaging fixtures
```

Keep `shader-replace` beside `vodka.exe` when moving a build. If you use a custom Cargo target directory, build with that directory selected to stage the matching shaders. You can also point `LARP_SHADER_REPLACE` to an existing compiled shader folder.

Keep Cargo build outputs separate for each checkout. Sharing a target directory between checkouts can reuse stale binaries. Cargo's registry cache can still be shared. Replacement shaders compile with up to four DXC workers. Use `cargo build -j 1` to compile them serially.

To package a clean checkout, run the release script. For a local test build with uncommitted changes, pass `-AllowDirty`.

```powershell
.\scripts\build-release.ps1
```

The script builds `vodka.exe` with `-C target-cpu=x86-64-v3` and bundles it with `vodka-launcher.exe` and the replacement shaders. It writes the portable folder, ZIP, installer and checksums under `dist\`. Use `-SkipInstaller` for a portable build. This also removes any previous installer from `dist\`. Use `-TargetDir` for a dedicated Cargo output directory or `-SkipBuild` to repackage an existing compatible release build. Extract the resulting ZIP outside the checkout and follow the quick start.

## License and credits

VODKA is licensed under **GPL-3.0-or-later**. Third-party source retains its upstream notices. Publish each binary release alongside equivalent access to the complete corresponding source for that exact build at no additional charge, including its build scripts, shader sources, and launcher sources when applicable. See [LICENSE](LICENSE) and [GPLv3 section 6](https://www.gnu.org/licenses/gpl-3.0.html#section6).

- **VIctory**, by Marvisak and contributors, provides the original Xbox Series compatibility layer. [VIctory](https://github.com/Marvisak/VIctory).
- **XCL**, by ivall and contributors, served as a reference for title behavior. The resulting fixes were written in VIctory's code. [XCL](https://github.com/ivall/xcl).
- **[@frizzynero](https://github.com/nerofrizzy)** (GitHub nerofrizzy) contributed the ideas and implementation behind the shader cache write fallback and opt-in sun-shadow tile packing adapted from [Whiskey v0.1.1](https://github.com/nerofrizzy/Whiskey/releases/tag/v0.1.1).
- **[oVolkra](https://github.com/skuza-oss/vodka/pull/991)** corrected the layout of 3D texture mip levels across depth blocks in VODKA and [LarpCity](https://github.com/larpcity/larp/pull/4123).
- **[wh0am-i](https://github.com/skuza-oss/vodka/pull/1314)** contributed the design for retaining warm pipeline lists across configurations.
- **[borxR](https://github.com/skuza-oss/vodka/pull/1324)** contributed save read size checks.
- **[YCX81](https://github.com/skuza-oss/vodka/pull/1327)** contributed launcher diagnostics for fatal missing imports.
- **[CreativeNa](https://github.com/skuza-oss/vodka/issues/1323)** reported a compiler compatibility problem in two replacement shaders.
- **[VGLALALA](https://github.com/VGLALALA/vodka-rdna/pull/63)** identified five pixel shaders for the optional Radeon discard workaround.
- **[joshdude/PengVIn](https://git.gtahub.st/joshdude/PengVIn)** (GPL-3.0-or-later) provided the basis for Linux PCIe and Resizable BAR diagnostics, log search that ignores ANSI escape sequences, and the sharded texture layout cache.
- **[larp-more-better](https://github.com/larp-more-better/larp-more-better)** (GPL-3.0-or-later): **EmanuelErnesto** provided single-pass mip-0 detiling and direct plain-file DirectStorage reads (larp-more-better PR #219).
- **[geektechniquestudios](https://github.com/larpcity/larp/pull/2998)** developed the fog tile bounds fix, ported to VODKA by **[rinsrevenge](https://github.com/skuza-oss/vodka/pull/404)**.
- **Darner**, by TrustNo1 and contributors, provided mouse and keyboard bindings, 1:1 mouse look, map and menu hooks, and post-processing shader/hook strips (`depth_of_field`, `vignette`, `aim_vignette`, `dark_edges`, originally by way of VIda and ZiZc3's VI-Patch) ported from `v2026.12.04.01`. Darner also provided the benchmark baseline. [Darner](https://git.gtahub.st/TrustNo1/Darner).
- **larp (CNF build)** and its contributors provided the direct source base for this fork. [CNF-larp-GTA-6](https://github.com/roystonfernz21/CNF-larp-GTA-6).
- **Community Enhanced larp** (`gamingwithhomie/larp`) and its contributors provided several ported correctness, stability, performance, and screen-effect toggles (save recovery, indirect-record validation, BC7 dictionary decoding, GPU buffer sync/readback, `Wait32BitValueX` mask, Chapter 1 hang fix, upload deduplication, VRAM/RT/query optimizations, and PR #591 screen-effect wiring). [gamingwithhomie/larp](https://github.com/gamingwithhomie/larp).
- **VI-Ultrawide**, by outcome, provides ultrawide and any-resolution support with a scaled HUD (v0.1.9, built in as `crates/larp-ultrawide`). [outcome/VI-Ultrawide](https://github.com/outcome/VI-Ultrawide).
- **[VISE](https://github.com/letilav0/VISE)** by letilav0 (MIT) and **[No Filter](https://github.com/keiranross/nofilter)** by keiranross (GPL-3.0) showed where the game keeps its light colours and colour temperature, which Whiter sunlight changes. Neither mod is needed for it.
- **Universal MFG-Unlocker** (`dashdogy/MFG-Unlocker`), downloaded on demand with pinned SHA-256 verification by the launcher and `scripts/get-runtimes.ps1`, unlocks native Streamline DLSS Frame Generation on RTX 20/30/40 GPUs. [dashdogy/MFG-Unlocker](https://github.com/dashdogy/MFG-Unlocker).
- **OceanDrive**, by SpaYco and contributors (GPL-3.0), provided async depth-tested geometry / depth-only / shadow / quad-mask PSO compilation, slow PSO stall diagnostics, Series S native TAAU upscaler fallback, and automatic NVIDIA shader-heap profile setup. [OceanDrive](https://oceanport.site/SpaYco/OceanDrive).
- **Upstream `larpcity/larp`** contributors (GPL-3.0-or-later) provided dozens of ported CPU/GPU/DXR/shader/correctness improvements integrated across `v0.3.0`–`v0.4.0` (including `#930`, `#1017`, `#1092`, `#1127`, `#1140`, `#1400`, `#1403`, `#1418`, `#1432`, `#1436`, `#1437`, `#1444`, `#1447`, `#1459`, `#1465`, `#1477`, `#1526`, `#1549`, `#1585`, `#1640`, `#1679`, `#1684`, `#1700`, `#1712`, `#1713`, `#1716`, `#1717`, `#1719`, `#1735`, `#1755`, `#1769`, `#1774`, `#1818`, `#1820`, `#1837`, `#1860`, `#1864`, `#1874`, `#1965`, `#2458`, `#3096`, `#3121`, `#3145`, `#3251`, `#3531`). [larpcity/larp](https://github.com/larpcity/larp).
- **GIMZZY** (`GimzzyLarpSrcV3.0.0`, GPL-3.0-or-later) provided the audio crackling fix suite (MMCSS `"Pro Audio"` + `THREAD_PRIORITY_TIME_CRITICAL`, x86_64 MXCSR FTZ+DAZ denormal flushing, 60 ms XMA decoded-ahead lead buffer, pooled XMA/Opus buffers, non-blocking refill, 50 ms dry-hold), RAM/VRAM leak & settle-hitch cures (`drivercache` NVIDIA DXCache working-set trimmer, `sweepfree`, `cardwait`, placed-view shape ring & descriptor normalization), GPU overlap/RT improvements (`sendprep`, `placeline`, `cullfirst`, `LARP_RT_FAST_TRACE`), and `larp-shader` passes (`meshexact`, `interphigh`, `f16native`).
- **DropItLikeItsHot** (`RicerBoy/DropItLikeItsHot`, GPL-3.0-or-later), **MiniXS** (`Androtim/MiniXS`, GPL-3.0-or-later), and **Boxon** (`CaullenOmdahl/Boxon`, GPL-3.0-or-later) provided `LARP_FILLED_LEVELS` (`#764`), the `descriptor::remake` / `with_host_or_pending` fixes (`#469`/`#471`), 64-way address-striped `watch.rs` + 4 KiB dirty tracking + 2 MiB `cold_skip` + hybrid `frame.rs` spin-sleep + dynamic MMCSS `"Games"` worker boost (`MiniXS #482`).
