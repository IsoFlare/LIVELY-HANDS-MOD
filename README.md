<p align="center">
  <img src="docs/lively-hands-logo.png" alt="Lively Hands logo" width="320">
</p>

<h1 align="center">Lively Hands <sup>BETA</sup></h1>

<p align="center">
  Animated, visible first-person hands and held items for <b>Starling (Sunrise)</b>.<br>
  Customize the look, motion, and timing while seeing the changes on your own hand.
</p>

<p align="center">
  <a href="downloads/lively_hands-0.9.0.smod"><b>Download 0.9.0 beta</b></a>
  · <a href="../../releases">Releases</a>
  · <a href="../../issues/new/choose">Report a bug</a>
</p>

---

## About

Lively Hands adds expressive first-person hands and item motion to Minecraft through Starling. It is built as an original mod for the Horizon/Minecraft 26.3 environment and includes in-game controls for hands, items, movement, presets, and animation previews.

This project is **public beta software**. Feedback is welcome, but features may change and some behavior has not yet been tuned in game.

## Download

1. Download [`lively_hands-0.9.0.smod`](downloads/lively_hands-0.9.0.smod), or use the [Releases page](../../releases).
2. On a 64-bit ARM phone using Starling Preview, open the `.smod` file with Starling.
3. Open **Options > Mods > Compile**.
4. Enable Lively Hands and open **Options > Mods > Lively Hands > Config**, or press **J**.

Older downloads:

- [0.7.0](downloads/lively_hands-0.7.0_1.smod)
- [0.6.1](downloads/lively_hands-0.6.1.smod)
- [0.5.0](downloads/lively_hands-0.5.0.smod)
- [0.4.0](downloads/lively_hands-0.4.0.smod)

## Showcase

[![Lively Hands 0.9.0 showcase](docs/showcase-preview.png)](docs/showcase-preview.mp4)

▶ [Watch the 40-second showcase](docs/showcase-preview.mp4)

> **Preview only:** the showcase is a render made from the mod's animation code using stand-in item art. It is not an in-game recording.

## Features

### 0.9.0

- **Spear animations:** springy carry, charge, thrust, and chained attacks.
- **Trident animations:** heavier breathing, charge, throw, and recovery.
- **Shield animations:** smooth raise, hold, lower, walking, sprinting, and blocking behavior.
- **Redesigned settings menu:** seven pages, charcoal-and-amber styling, hints, paging, and reset controls.
- **Animation Studio:** preview spear, trident, shield, and movement clips on the held item.
- **Presets:** Default, Smooth, Cinematic, Dynamic, Combat, Lightweight, and Items Only, plus eight custom preset slots.
- **Export and import:** save every setting to `lively_hands-export.txt` and restore it later.
- **Hand controls:** mirror both hands, copy one hand to the other, and reset individual or paired hand settings.
- **Item settings:** grouped controls for combat items, tools, utility items, and consumables.

### Earlier versions

- **0.6.1:** calmer walking and running, dedicated spear and trident motion, lantern carry, and bow handling.
- **0.5.0:** per-item carry styles, two-handed bows and crossbows, and 3D resource-pack model fitting.
- **0.4.0:** initial public beta release.

## Settings

The settings panel is available with:

- **Options > Mods > Lively Hands > Config**, or
- **J** on the keyboard (rebindable under **Options > Controls**).

Changes appear live on the held hand. The menu includes:

| Page | Purpose |
| --- | --- |
| Overview | Version, enabled state, preset status, quick sliders, shortcuts, and paired-hand reset |
| Hands | Independent hand and arm offsets, amount, tempo, mirroring, and copy/reset actions |
| Items | Position, rotation, scale, swing, idle, walk, sprint, and smoothness by item category |
| Movement | Idle, walking, sprinting, jumping, sneaking, swimming, climbing, swinging, and blending |
| Studio | Preview item and movement clips on the held item |
| Presets | Built-in presets and eight custom save slots |
| Advanced | Arm visibility, 3D resource-pack fitting, scale, width, length, and depth |

Settings are stored in the game's config folder as `lively_hands.txt`.

## Compatibility and limits

- The mod is intended for **Minecraft 26.3 / Starling**.
- Items scale uniformly; arm width, length, and depth are adjusted separately.
- Third-person animations are not changed.
- The spyglass and goat horn keep the game's pose while in use.
- A thrown trident keeps the game's pose and has no extra arm animation.
- Placing blocks uses the game's existing placement swing.
- Spear rendering may fall back to the game's own spear pose if the game cannot draw the custom stance.
- Resource-pack fitting is model-dependent and may require a small Hands-tab adjustment.

## Reporting bugs

Please [open an issue](../../issues/new/choose) and include:

- the Lively Hands and Starling/game build versions
- your phone model
- the held item or action involved
- steps to reproduce the problem
- the Diagnostics ZIP for crashes or failed builds

## Building from source

A computer build requires Rust 1.99.1 and `cargo-sunrise-mod`:

```bash
cargo install cargo-sunrise-mod
cargo sunrise-mod build
cargo test
```

The build writes `.smod` files under `target/`.

| Path | Responsibility |
| --- | --- |
| `src/lib.rs` | Game hooks and arm drawing |
| `src/anim.rs` | Swings, item behavior, and final pose |
| `src/rig.rs` | Hand geometry and body motion |
| `src/gait.rs` | Standing, walking, and running carry styles |
| `src/pack.rs` | Resource-pack model reading and hand fitting |
| `src/motion.rs` | Per-tick player motion |
| `src/config.rs` | Settings, presets, categories, and file format |
| `src/ui.rs` / `src/gui.rs` | Settings screen and in-game file actions |
| `src/studio.rs` / `src/presets.rs` | Animation Studio and custom preset files |
| `src/math.rs` | Transform mathematics |

## Credits

- **Created by [IsoFlare](https://github.com/IsoFlare)**: idea, design, direction, testing, and ownership.
- **Built with [Claude](https://claude.ai)**: AI coding partner.
- Logo: project pixel-art logo.

## License and ownership

Copyright © 2026 IsoFlare. **All rights reserved.**

Lively Hands is not open source. Personal download, installation, testing, and bug reporting are permitted. Re-uploading, redistribution, resale, re-packaging, or derivative or copied work requires written permission. See [LICENSE](LICENSE).

Modpacks and video coverage require permission. For permission requests or reports of unauthorized copies, open an issue.
