# mofa-vita · Witch on the Holy Night

[简体中文](README.md) · **English** · [日本語](README.ja.md) · [Project website](https://atspwang618.github.io/myvita.github.io/mofa-vita/) · [Documentation](doc/README.md)

An unofficial PS Vita port of *Witch on the Holy Night*, based on [AuroraWright/knife](https://github.com/AuroraWright/knife) 0.9.4. Native GXM rendering centers a 960×540 image on the Vita’s 960×544 display.

## Release and acknowledgments

**The unofficial PS Vita port of *Witch on the Holy Night* is out!**

- **Project lead:** 阡陌
- **Development:** [@SpriteLisen](https://github.com/SpriteLisen) · [@DeQxJ00](https://github.com/DeQxJ00)

From June 2023 to November 2026, we spent more than three years working toward one goal: bringing the story of *Witch on the Holy Night* to PS Vita.

[Our trailer](https://www.bilibili.com/video/BV1kmWj6mEDb) captures a little of that journey. It shows the game running at 960×540 with native GXM rendering and the Chengkong Chinese translation. We hope that hearing the music again and seeing those winter streets in the palm of your hand brings back a little of what made the story so special. ५꒰۶⁎⁼̴̀ω⁼̴́⁎꒱۶

Thank you to everyone who worked on the port, lent a hand or cheered us on. Special thanks to [@Sprite-Lisen](https://space.bilibili.com/7367622), [@初代NPC](https://space.bilibili.com/21196046), [@LXG好费劲](https://space.bilibili.com/2114977209), [@root_none](https://space.bilibili.com/34011782), @今何求, [@微月如枫_](https://space.bilibili.com/392619974), @一直改, @kasss and @DD for guiding us from our first experiments to the finishing touches.

We're also grateful to everyone who worked on the Chengkong fan translation of the original PC game. When preparing Chinese-language assets, you can choose either the official translation or the Chengkong translation.

If you run into a problem, please let us know on [GitHub Issues](https://github.com/ATSPwang618/mofa-vita/issues). Thank you! (๑>؂<๑)

### Project links

- **Website:** [Witch on the Holy Night for PS Vita](https://atspwang618.github.io/myvita.github.io/mofa-vita/)
- **Source code:** [ATSPwang618/mofa-vita](https://github.com/ATSPwang618/mofa-vita)
- **Videos:** [Project trailer](https://www.bilibili.com/video/BV1kmWj6mEDb) · [PS Vita gameplay](https://b23.tv/GqYsNx6)
- **PSVitaAlive:** [View the store listing](https://vegettosan.github.io/PSVitaAlive/app.html?title_id=KNIF00540)
- **Asset pack:** [Prepare your own](#preparing-assets-and-building-the-engine) or check the author's Telegram group, the Internet Archive or the PSVitaAlive homebrew store for updates.

> This is an unofficial fan port. Please supply your own game assets. The original work, artwork and music belong to their respective rights holders.

## Screenshots

| Title screen | Story scene |
| --- | --- |
| ![Title screen](doc/screenshots/01-title.jpg) | ![Story scene](doc/screenshots/04-story.jpg) |

| Archive | Voice settings |
| --- | --- |
| ![Archive](doc/screenshots/03-archive.jpg) | ![Voice settings](doc/screenshots/02-voices.jpg) |

<sub>Captured on a PS Vita running an earlier build.</sub>

## Installation and upgrades

> **Required plugin:** Before installing, make sure `ur0:data/libshacccg.suprx` is already on your PS Vita. The VPK does not include this plugin.

The game reads **three PAK files** directly (about 4.69 GiB total). No extraction is needed.

1. Install `mofa-vita.vpk` with VitaShell.
2. Copy all three PAK files to the directory shown below:

```text
ux0:data/WitchontheHolyNight/assets/
├── data00.pak
├── data01.pak
└── data02.pak
```

Before upgrading, close the game and back up your saves. When updating assets, replace only the three PAK files. Keep saves and settings in the parent directory.

Japanese story and UI data are separate add-ons: place `language-ja.mrg` and `language-ja-ui/` beside `assets/` under `ux0:data/WitchontheHolyNight/`.

Press **L + Square** for reading and rear-touch settings. Story text scales from 50% to 150%. See [installation and settings](doc/08-素材与安装.md) for details.

## Preparing assets and building the engine

- [Prepare game assets](doc/10-switch-asset-extraction.en.md): supported Japan/Hong Kong 1.0.2 (`v131072`) inputs, Title IDs and locked Chengkong MOD files.
- [Build and verify the three PAKs](vita_asset_pipeline/README.md): the runtime uses three PAK volumes. Package a validated delivery separately, or append `--pak-after-build <destination>` to a full asset build.
- [Build the matching VPK](doc/03-构建与工具链.md): use VitaSDK and the project's pinned Rust toolchain with the matching asset manifest.

The three PAKs passed host-side integrity and startup checks, plus archive and audio comparisons. Video playback, rendering, performance and long sessions still need testing on a Vita. See [diagnostics and device logs](doc/06-性能采集与分析.md) for troubleshooting.

## Layout and licensing

The Rust engine reads Switch game data. The desktop WGPU backend remains available for development. Supply your own keys and system fonts for conversion.

[knife/](knife/README.md) contains the engine,
[vita_asset_pipeline/](vita_asset_pipeline/README.md) the current resource pipeline,
[tools/](tools/README.md) development utilities, and [doc/](doc/README.md) the documentation.
`dist/`, `release/` and `.work/` are local outputs, not repository inputs.

Engine license: [MPL 2.0](knife/LICENSE); provenance: [UPSTREAM.txt](knife/UPSTREAM.txt).
Third-party dependencies retain their own notices. The locked recipe contains explicitly identified
historical game-derived encoding deltas; see its
[scope and licensing notes](vita_asset_pipeline/production/tools/source_replay/README.md).
