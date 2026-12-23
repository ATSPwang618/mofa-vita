# Build Vita assets from Switch inputs

Use `prepare-mofa-vita.py` at the repository root.
The implementation lives in [vita_asset_pipeline/](../vita_asset_pipeline/README.md);
the default delivery is `dist/ux0/data/WitchontheHolyNight/assets/`.
The old `tools/rebuild_final_assets.py` targets the historical package and is retained for investigation.

## Supported Switch release

The production recipe and acceptance records cover the shared Japan/Hong Kong Switch release of *Witch on the Holy Night*: the unpatched v0 BASE and the 1.0.2 update (application version `v131072`).

`v131072` is the application version field, not a Title ID.

| Input | Supported release | Title ID |
|---|---|---|
| BASE | Shared Japan/Hong Kong release, v0 | `010012A017F18000` |
| UPDATE | Shared Japan/Hong Kong release, 1.0.2 / `v131072` | `010012A017F18800` |

The BASE and UPDATE must come from the same release pair. The extractor checks the Program NCA Title ID, so do not rely on filenames alone.

**The US pair `0100751018DBA000` / `0100751018DBA800` is outside the supported scope.** Its update also reports `v131072`, but it must not be mixed with this recipe. Version 1.0.3 and other updates have no production acceptance record either.

## Get the Chengkong MOD

The [Chengkong translation download page](https://mahotsukaicn.github.io/2022/09/19/Download/) lists separate entries for the translation patch and instructions, and for the game. The page describes the game as a Japanese NSP that includes the v1.0.2 update.

Download the MOD from the translation-patch entry. The game download on that page does not replace the separate BASE and UPDATE inputs required by this guide.

The pipeline uses the project-locked **December 27 Chengkong MOD update**. Point `--mod` at the inner `010012A017F18000/romfs/` directory containing `allui.mrg` and `script_text.mrg`.

The download-page description and archive folder name do not prove an exact match. Check these SHA-256 values:

| File | SHA-256 |
|---|---|
| `allui.mrg` | `1eeb355d1b62a2e86e92dee0385fd98274295da6b8f2d2aba58567ad3faad699` |
| `script_text.mrg` | `1be83a011592abfdb38e3cd201b736e2f5e6674825d692337251802d821cb1a6` |
| `zc/arshanghaisonggbpro_lt.otf` | `0ebe4fac683355ea899a15a19f61bb3900135a424a8484ccf1758b73721eeef2` |

## Other inputs and default paths

MOD files overlay game files at matching paths. The original inputs are not modified.

Default BASE, UPDATE and MOD paths are defined in [switch.py](../vita_asset_pipeline/switch.py). Use `--base`, `--update` and `--mod` to select different paths.

The default keys path is `%APPDATA%/Ryujinx/system/prod.keys`. The build also needs three matching shared BFTTF fonts extracted from firmware under `%APPDATA%/Ryujinx/bis/system/Contents/registered`.

The merged RomFS supplies `movie/logo.mp4`; no historical custom desktop logo is required.

## Tools and disk space

Use Windows x64 with Python 3.13.1. The pinned package versions are Pillow 11.3.0, NumPy 2.3.3 and ispc_texcomp 1.0.1. Missing Python packages are installed in the pipeline's local `.runtime/` directory.

Hactool has a verified download path. FFmpeg 8.0 must match the tool lock; pass `--ffmpeg` to select it. The Vita SDK tools `psp2pvrt64.exe` and `psp2gxt.exe` are copied on first use from `D:/unity/PSVITA/sdk/host_tools/bin/` into the tool cache, then checked by SHA.

Game data alone is not enough for a clean-machine rebuild. You also need keys, firmware fonts and encoding tools. The script can start without conversion caches, but a clean, single-pass full rebuild has not yet been accepted. Existing acceptance used staged conversion and verified cache resumption.

## Run

**1. Check tools and dependencies**

```powershell
python prepare-mofa-vita.py --setup
```

**2. Run the sample gate**

```powershell
python prepare-mofa-vita.py `
  --work-dir .work/mofa-asset-build `
  --verify-samples
```

**3. Build the full assets**

```powershell
python prepare-mofa-vita.py `
  --work-dir .work/mofa-asset-build `
  --gate .work/mofa-asset-build/samples-main/verification.json `
  --jobs 8
```

**4. Check the delivery**

```powershell
python prepare-mofa-vita.py --check
```

The sample gate binds source identity and conversion code. Re-run it after either changes.
Resume using the same work directory; do not run concurrent builds there.
Existing complete outputs are preserved; choose `--output <new-directory>` for another delivery.
Extracted data and intermediate archives need substantially more space than the final 4.69 GiB pack.

### Optional NVIDIA acceleration

Install the isolated CUDA dependencies:

```powershell
python prepare-mofa-vita.py --setup-cuda
```

Run the sample gate again with CUDA enabled:

```powershell
python prepare-mofa-vita.py `
  --work-dir .work/mofa-asset-build `
  --verify-samples `
  --image-backend cuda
```

Then use the same option for the full build:

```powershell
python prepare-mofa-vita.py `
  --work-dir .work/mofa-asset-build `
  --gate .work/mofa-asset-build/samples-main/verification.json `
  --image-backend cuda `
  --jobs 8
```

CUDA accelerates eligible resizing, grading and BC3 decoding. The 70% RGBA8 path matches Pillow's integer filtering. DXT encoding remains with locked ISPC; PVRTC uses the original SDK encoder with up to eight bounded workers. Output SHA acceptance is unchanged.

## Acceptance and VPK binding

Keep the existing 70% variant policy, protected textures, fallback, logical coordinates,
archive names/volumes and fixed 11,616-entry PVRTC selection.
Audio uses two banks, `voice.mrg` and `bgm.mrg`, containing 9,471 logical members.

The current delivery has 103 physical files and 5,030,884,638 bytes.
101 files match the historical lock exactly. The requested-source logo and actual manifest
are independently validated, rather than forced to match the old custom-logo package.

Full validation checks the physical inventory, manifest, all audio members, archive hashes
and texture budget. Publication writes validation/delivery receipts and automatically synchronizes
the manifest, startup profile, atlas index, stream index and binding receipt into the project.

For an existing complete delivery, synchronize the project metadata:

```powershell
python prepare-mofa-vita.py --sync-project
```

Check the VPK-to-assets binding:

```powershell
python vita_asset_pipeline/build_binding.py --check
```

Then [build the matching VPK](03-构建与工具链.md). Host checks do not establish Vita gameplay validation.

The pinned production recipe includes 127 historical binary encoding deltas and host helpers.
It is not pure metadata or a complete reconstruction of every historical encoder.
Keep its [source provenance and licenses](../vita_asset_pipeline/production/tools/source_replay/README.md).
See the [Chinese guide](10-Switch原版资源提取.md) for input locations and historical image tools.

## Japanese story and UI add-ons

Japanese content is delivered separately from the main asset pack. `language-ja.mrg` contains Japanese story rows and the FOT-MatissePro font. `language-ja-ui/` contains `allui_ja.hed`, `allui_ja.nam`, and `allui_ja.mrg` for Japanese settings, menus, and help screens. Install both beside `assets/` under `ux0:data/WitchontheHolyNight/`. Installing only the VPK or main PAK set does not include these files.

The story source must be the matching supported-version Japanese retail RomFS and contain `script_text.mrg` (10 original multilingual blocks) and `ja/FOT-MatissePro-B.otf`. The packer takes the first two blocks as Japanese offsets and text, then checks row IDs against the compact script in the current three-volume PAK set. It allows the known English row 964 difference. The font must be OpenType CFF (`OTTO`). The story add-on is bound to the same PAK manifest to prevent mixing releases.

The UI source is the retail Switch PNG export with a complete `manifest.json`, Japanese `_JA.NXZ` atlases from `allui`, and exported `SYSMES_TEXT.DAT` and `CONTHELP_TXT_UV.BIN`. The packer checks each PNG hash and dimensions and preserves logical layout. Encoded images larger than the Vita 960×1080 deferred-loading bounds are resized without changing logical UV dimensions. The output contains only the Japanese settings, menu and display atlases plus the listed UI text/UV data.

After building and validating the main `assets/` delivery, run:

```powershell
python prepare-mofa-vita.py `
  --pack-japanese `
  --japanese-romfs D:/path/to/original-romfs `
  --japanese-ui-export D:/path/to/png-export
```

The default outputs are `dist/ux0/data/WitchontheHolyNight/language-ja.mrg` and `language-ja-ui/`. Use `--output` to select another delivery root. Existing outputs cause the command to stop without replacement; generate updates into a new directory and compare them first. Install the add-ons alongside `assets/`, which contains the three matching PAK volumes and their manifest. The main runtime assets are not loose files. Offline format and hash checks do not establish device runtime acceptance. After installation, restart the game and inspect Japanese settings, title, help, story glyphs, long passages, and save screens.
