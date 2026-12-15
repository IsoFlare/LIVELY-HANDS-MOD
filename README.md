<p align="center">
  <img src="docs/logo.png" alt="Lively Hands logo" width="320">
</p>

<h1 align="center">Lively Hands <sup>BETA</sup></h1>

<p align="center">
  Animated, visible first-person hands for Starling (Sunrise).<br>
  <b>Original mod by <a href="https://github.com/IsoFlare">IsoFlare</a>, built with Claude (Anthropic).</b>
</p>

---

> ## ⚠️ Beta test, work in progress
> Lively Hands is **still being built**. It is in **public beta testing**, so expect bugs, rough edges and
> changes between versions. New versions are released often.
>
> **You are welcome to download it and try it.** Bug reports and feedback help a lot, so please
> [open an issue](../../issues/new/choose) if something breaks.

## Download and test

1. Download **[lively_hands-0.6.1.smod](downloads/lively_hands-0.6.1.smod)** (click it, then the download button), or check the **[Releases page](../../releases)** for newer versions. Older versions: [0.5.0](downloads/lively_hands-0.5.0.smod), [0.4.0](downloads/lively_hands-0.4.0.smod).
2. **Phone (64-bit ARM, Starling Preview):** open the `.smod` with Starling, then go to
   **Options > Mods > Compile**.
3. If the build fails, send the ZIP from **Options > Diagnostics** in a new issue.

Current version: **0.6.1 (beta)**

## Showcase

[![Lively Hands 0.6.1 showcase](docs/showcase-preview.png)](docs/showcase-preview.mp4)

▶ [Watch the 2 minute showcase](docs/showcase-preview.mp4). **Note:** this is a *preview render* made to show the
animations, **not recording from inside the game**.

## What's new in 0.6.1

- **Calmer walking and running:** much smaller, smoother hand motion, so the hands no longer waggle.
- **Spear:** held and drawn by the mod in its own stance, with the fist on the shaft. It is carried
  tip up, held low when running, levelled when charging, and has a thrust and a lunge.
- **Trident:** held lower on the shaft, carried like a lance when running, with its own lunge swing,
  a strain while you charge a throw, and a **riptide dash** that drives it out point first and spins it.
- **Lantern:** hangs from a steady fist and swings like a weight; it trails when you run or turn.
- **Bow:** held face on, with the hand on the handle and the string hand at the arrow.
- Spears now count under **Tridents/Spears** in the Items tab.

Still beta: the spear and the riptide spin have not been tuned in game yet. Tell me what looks off.

## What was new in 0.5.0

- Each kind of item has its own way of being carried while standing, walking and running, with a small
  flourish now and then when you stand still.
- Loading a crossbow and drawing a bow use both hands.
- **Resource pack support:** with *Fit 3D packs* on (General tab), the mod reads the pack's model for the
  held item and puts the hand on its handle. This is worked out from the model's shape, so a few models
  may need the Hands tab to nudge them.

## Reporting bugs

Open an [issue](../../issues/new/choose) and include:

- what you did and what you expected to happen
- your device and game build
- the Diagnostics ZIP, if the mod failed to compile or crashed

## About

Lively Hands adds animated, visible first-person hands, with settings you can change while watching your
own hand. It is an original mod written from scratch. It is not a port and contains no code, scripts or
textures from Hold My Items or any other mod.

### Open the settings

- Options > Mods > Lively Hands > Config, or
- the J key (rebind it under Options > Controls).

The panel sits beside your hand, and every change shows on the hand at once. Drag a bar, tap - or +,
or tap the number and type. Swing, Switch, Walk and Sprint play that motion as a preview.
Changes are saved when you tap Apply or Done, or close the screen. Revert goes back to how the
settings were when the screen opened. Reset clears the page's section; Reset all asks twice.

### Tabs

- **General:** on/off, arms, hand scale, arm width/length/depth (slim by default), animation speed, intensity,
  smoothness, transition speed, action effects.
- **Hands:** Main and Off move a hand together with its item. Main arm and Off arm move only the
  arm, to line it up with the item (useful with resource packs that reshape items).
- **Items:** moves only the item, not the arm. Position, rotation and scale for 13 categories (swords, axes,
  pickaxes, shovels, hoes, bows, crossbows, shields, tridents, food, potions, blocks, other), plus intensity,
  swing speed, swing angle and swing style (Game, Slash, Chop, Pick, Dig, Till, Thrust, Place). Copy a
  category to another or all. Every style but Game winds up, hits, carries through and bounces back. Quick
  attacks chain into a combo (Combo swings, in Motion, turns this off). Bare-handed punches use each fist in turn.
- **Motion:** swing speed and angle, item switching, idle, walking, sprinting, turn lag, jumping,
  sneaking, swimming and crawling, climbing.
- **Presets:** Default, Calm, Lively, Cinematic, Compact, Items only, and three slots of your own.

### Known limits (beta)

- Items scale evenly; separate X, Y and Z scaling applies to the arm only. The game's hand pose
  has one scale.
- Maps are left to the game.
- The spyglass and goat horns keep the game's pose while in use, with your offsets and no extra arm.
- Spears are drawn by the mod in its own stance; if the game cannot draw the item this way, it falls
  back to the game's own spear. A thrown trident keeps the game's pose with no extra arm, and the
  screen effects of a riptide dash are the game's own.
- Placing a block has no hook of its own: it uses the swing the game plays when you place.
- Third-person animations are not changed.

Settings are stored in the game's config folder as `lively_hands.txt`.

## Building from source (for reference)

On a computer with Rust 1.99.1:

    cargo install cargo-sunrise-mod
    cargo sunrise-mod build

The build writes the `.smod` under `target/`. `cargo test` runs the animation and layout tests.

Source layout:

- `src/lib.rs`: game hooks and arm drawing
- `src/anim.rs`: swings, item behaviour and the final pose
- `src/rig.rs`: hand geometry and body motion
- `src/gait.rs`: carrying styles while standing, walking and running
- `src/pack.rs`: resource pack model reading and hand fitting
- `src/motion.rs`: per-tick reading of the player
- `src/config.rs`: settings, categories, presets, file format
- `src/ui.rs`: settings screen layout and actions; `src/gui.rs`: the screen in game and the files
- `src/math.rs`: the transform maths

## Credits

- **Created by [IsoFlare](https://github.com/IsoFlare)**: idea, design, direction and testing.
- **Built with [Claude](https://claude.ai) by Anthropic**: code written with Claude as an AI coding partner.
- Logo: pixel-art logo made for this project.

## License and ownership

Copyright © 2026 IsoFlare. **All rights reserved.**

This is **not** open source. You may download, install and test Lively Hands for personal use and
report bugs. You may **not** re-upload, redistribute, sell, fork-and-republish, repackage, or build
a derivative or a copy of it without written permission from IsoFlare. See [LICENSE](LICENSE) for the
full terms. Want to include it in a modpack or make a video? Open an issue and ask first.

If you find a copy of this mod posted somewhere without credit or permission, please let me know by
opening an issue.
