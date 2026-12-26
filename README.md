<p align="center">
  <img src="docs/lively-hands-logo.png" alt="Lively Hands logo" width="320">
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

1. Download **[lively_hands-0.9.0.smod](downloads/lively_hands-0.9.0.smod)** (click it, then the download button), or check the **[Releases page](../../releases)** for other versions. Older versions: [0.6.1](downloads/lively_hands-0.6.1.smod), [0.5.0](downloads/lively_hands-0.5.0.smod), [0.4.0](downloads/lively_hands-0.4.0.smod).
2. **Phone (64-bit ARM, Starling Preview):** open the `.smod` with Starling, then go to
   **Options > Mods > Compile**.
3. If the build fails, send the ZIP from **Options > Diagnostics** in a new issue.

Current version: **0.9.0 (beta)**

## Showcase

[![Lively Hands 0.9.0 showcase](docs/showcase-preview.png)](docs/showcase-preview.mp4)

▶ [Watch the 40 second showcase](docs/showcase-preview.mp4). **Note:** this is a *preview render* made from the
mod's animation code with stand-in item art, **not a recording from inside the game**.

## What's new in 0.9.0

- **Spear:** light and quick, with a springy carry and thrusts that draw back, follow through and chain into
  each other without snapping.
- **Trident:** heavier, with slow breathing, a charge that draws back and trembles, and a throw that recovers smoothly.
- **Shield:** it rises, holds while still moving with your body, and lowers smoothly.
- **New menu:** a sidebar with seven pages (Overview, Hands, Items, Movement, Studio, Presets, Advanced) in a
  dark charcoal and amber theme, with hints, a pager, and tap-a-name-to-reset.
- **Animation Studio:** play spear, trident, shield and movement clips on the item in your hand, with
  Play/Pause, Restart, Speed and Intensity.
- **Presets:** Default, Smooth, Cinematic, Dynamic, Combat, Lightweight and Items only, plus eight slots of
  your own that you can save, load, name, copy and delete. **Export / Import** the whole configuration to a file.
- **Hands:** Mirror Both Hands, Main > Off / Off > Main copy, and Reset main / off / both hands.
- **Items:** grouped as Combat, Tools, Utility and Consumables, each with idle, walk, sprint, smoothness and tempo.
- Spears and fishing rods now have their own item settings. Old settings files still load.

Still beta: nothing here has been tuned in game yet, and a trident has no "returning" animation (the game
gives mods no state for it). Tell me what looks off.

## Earlier changes

### What was new in 0.6.1

- **Calmer walking and running:** much smaller, smoother hand motion, so the hands no longer waggle.
- **Spear:** held and drawn by the mod in its own stance, with the fist on the shaft. It is carried
  tip up, held low when running, levelled when charging, and has a thrust and a lunge.
- **Trident:** held lower on the shaft, carried like a lance when running, with its own lunge swing,
  a strain while you charge a throw, and a **riptide dash** that drives it out point first and spins it.
- **Lantern:** hangs from a steady fist and swings like a weight; it trails when you run or turn.
- **Bow:** held face on, with the hand on the handle and the string hand at the arrow.
- Spears counted under Tridents in the Items tab.

Still beta: the spear and the riptide spin have not been tuned in game yet. Tell me what looks off.

### What was new in 0.5.0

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

### Pages

A sidebar on the left lists the seven pages; the heading and, where a page has more rows than fit,
a "1/3" pager sit at the top of the content. The name of a setting is also its reset button, and
the line above Reset explains whatever the pointer is over. The sidebar shows "Edited" once anything
differs from how it was when the screen opened.

- Overview: the version, an on/off switch, which preset the settings are (Default, Smooth, ... or
  Custom), how many custom presets are saved, quick speed / intensity / smoothness sliders, shortcuts,
  Mirror and Reset both hands.
- Hands (Hand Editor): Main hand and Off hand move a hand together with its item; Main arm and Off arm
  move only the arm. Each side has its own Amount and Tempo. Mirror: On/Off makes the off hand and
  arm the reflection of the main ones (left/right and two of the turns swap sides). Main > Off and
  Off > Main copy one side to the other, reflected. Reset main, Reset off and Reset both hands put
  hands, arms and their Amount/Tempo back (a mirrored pair is always reset together).
- Items (Item Animations): moves only the item. Categories are grouped as Combat (swords, axes,
  spears, tridents, shields), Tools (pickaxes, shovels, hoes), Utility (bows, crossbows, fishing rods,
  blocks, other) and Consumables (food, potions). Per category: position, rotation, scale,
  intensity, swing speed / angle / style, idle tempo, idle motion, walk motion, sprint motion and
  smoothness. Copy a category to another or all.
- Movement: how strongly each movement shows (idle, walk, sprint, jump and fall, sneak, swim, climb,
  swing speed and angle, action effects, combo) and how it is blended and timed (speed, intensity,
  smoothness, transition, camera response, hand bobbing, raise and lower speed, switching).
- Studio (Animation Studio): pick Spear, Trident, Shield or Moves, then a clip (spear idle / walk /
  sprint / attack, trident idle / walk / charge / throw, shield idle / walk / block / sprint, or walk /
  sprint / jump / switch), the hand (Main, Off or Both), and Play, Pause, Restart, Speed and Intensity.
  The clip loops on the item you are holding, so hold the matching item (the page says when you are
  not). Edit item opens that item's settings.
- Presets: Default, Smooth, Cinematic, Dynamic, Combat, Lightweight, Items only, and eight presets of
  your own (Save, Load, Name, Copy, Delete). Export settings writes every setting to
  lively_hands-export.txt in the mod's config folder; Import settings reads it back (asks twice).
- Advanced: show arms, Fit 3D packs, hand scale, arm width, length and depth.

Spears, tridents and shields each have their own motion: the spear is light and quick (springy
carry, thrusts with a draw-back and follow-through that chain into each other); the trident is
heavy (slow breathing, a charge that draws back and trembles, a throw that recovers); the shield is
steady (it rises, holds with the body's motion, and lowers). Old settings files load as before:
spears start from the trident's settings and fishing rods from "other".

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
- `src/studio.rs`: the Animation Studio clips; `src/presets.rs`: custom preset slot files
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
