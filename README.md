<p align="center">
  <img src="docs/lively-hands-logo.png" alt="Lively Hands logo" width="320">
</p>

<h1 align="center">Lively Hands <sup>BETA</sup></h1>

<p align="center">
  Animated first- and third-person hand and item animations for Starling (Sunrise).<br>
  Customize hand placement and size, with distinct motion for items and actions.
</p>

<p align="center">
  <a href="https://github.com/IsoFlare/LIVELY-HANDS-MOD/releases/download/V0.7.0/lively_hands-0.7.0_1.smod"><b>⬇ Download Lively Hands 0.7.0 (latest release)</b></a>
  · <a href="https://github.com/IsoFlare/LIVELY-HANDS-MOD/releases/tag/V0.7.0">Release notes</a>
  · <a href="../../issues/new/choose">Report a bug</a>
</p>

---

## Latest release: 0.7.0 beta

Lively Hands gives first-person hands and held items expressive animations for punches, attacks, tools, item use, and movement. Swords, spears, tridents, shields, bows, and everyday items each have their own handling and motion. Third-person animations let other players see movement and item actions, too.

This is a client-side visual mod: it does not change reach, speed, or damage. It is a beta build, so feedback and bug reports are welcome.

## Install

1. [Download the 0.7.0 `.smod` file](https://github.com/IsoFlare/LIVELY-HANDS-MOD/releases/download/V0.7.0/lively_hands-0.7.0_1.smod).
2. Open the file with Starling.
3. In game, go to **Options > Mods > Compile**.

Built for **Minecraft 26.3 / Starling build `814d486`**. See the [0.7.0 release page](https://github.com/IsoFlare/LIVELY-HANDS-MOD/releases/tag/V0.7.0) for details and the [Releases page](../../releases) for other versions.

## Showcase

[![Lively Hands showcase preview](docs/showcase-preview.png)](docs/showcase-preview.mp4)

▶ [Watch the showcase](docs/showcase-preview.mp4)

> **Preview only:** this render uses the mod's animation code and stand-in item art; it is not an in-game recording.

## Feedback and bug reports

[Open an issue](../../issues/new/choose) and include your device, game and Starling build, the item or action involved, and steps to reproduce the problem. For a crash or failed build, attach the ZIP from **Options > Diagnostics** if available.

## Building from source

With Rust 1.99.1 and `cargo-sunrise-mod` installed:

```bash
cargo install cargo-sunrise-mod
cargo sunrise-mod build
cargo test
```

## Credits

Created by [IsoFlare](https://github.com/IsoFlare), with [Claude](https://claude.ai) as an AI coding partner. The project logo is original pixel art.

## License

Copyright © 2026 IsoFlare. All rights reserved. Personal download, installation, testing, and bug reporting are permitted. Redistribution, resale, repackaging, and derivative works require written permission. See [LICENSE](LICENSE).
