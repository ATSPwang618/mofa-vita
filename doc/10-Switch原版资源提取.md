# 从 Switch 输入制作 Vita 资源

当前入口为仓库根目录 `prepare-mofa-vita.py`，转换代码和依赖集中在
[vita_asset_pipeline/](../vita_asset_pipeline/README.md)。
默认输出 `dist/ux0/data/WitchontheHolyNight/assets/`。
旧 `tools/rebuild_final_assets.py` 重放历史交付，用于调查，不再作为当前安装教程。

## 支持的 Switch 版本

当前生产配方和验收记录支持《魔法使之夜》Switch 日／港版共用程序：未打补丁的 v0 本体，以及 1.0.2 更新（应用版本 `v131072`）。

`v131072` 是应用版本字段，不是 Title ID。

| 输入 | 支持版本 | Title ID |
|---|---|---|
| BASE 本体 | 日／港版共用程序，v0 | `010012A017F18000` |
| UPDATE 更新 | 日／港版共用程序，1.0.2 / `v131072` | `010012A017F18800` |

本体和更新必须属于同一组。资源提取器会检查 Program NCA 的 Title ID，因此不要只根据文件名判断版本。

**美版 `0100751018DBA000` / `0100751018DBA800` 不在当前支持范围内。** 即使更新版本号同为 `v131072`，也不能与本配方混用。1.0.3 或其他更新版本同样没有本配方的生产验收记录。

## 获取澄空 MOD

澄空汉化 MOD 的[下载页面](https://mahotsukaicn.github.io/2022/09/19/Download/)分别列出汉化补丁及使用教程，以及游戏本体。页面将本体说明为包含 v1.0.2 更新补丁的日文原版 NSP。

从“汉化补丁及使用教程”下载 MOD。页面提供的本体下载不能替代本指南要求的独立 BASE 和 UPDATE 输入。

资源流水线使用仓库锁定的澄空 **12 月 27 日更新版**。将 `--mod` 指向内层 `010012A017F18000/romfs/` 目录，其中应包含 `allui.mrg` 和 `script_text.mrg`。

下载页面的介绍和压缩包目录名不能单独证明版本匹配。请核对以下文件的 SHA-256：

| 文件 | SHA-256 |
|---|---|
| `allui.mrg` | `1eeb355d1b62a2e86e92dee0385fd98274295da6b8f2d2aba58567ad3faad699` |
| `script_text.mrg` | `1be83a011592abfdb38e3cd201b736e2f5e6674825d692337251802d821cb1a6` |
| `zc/arshanghaisonggbpro_lt.otf` | `0ebe4fac683355ea899a15a19f61bb3900135a424a8484ccf1758b73721eeef2` |

## 其他输入与默认路径

MOD 中与游戏同路径的文件会覆盖游戏输入；原始输入不会被修改。

默认 BASE、UPDATE 和 MOD 路径见 [switch.py](../vita_asset_pipeline/switch.py)。需要更换路径时，可以使用 `--base`、`--update` 和 `--mod`。

密钥默认位于 `%APPDATA%/Ryujinx/system/prod.keys`。构建还需要从 `%APPDATA%/Ryujinx/bis/system/Contents/registered` 中提取三个匹配的共享 BFTTF 字体。

合并后 RomFS 中的 `movie/logo.mp4` 用作标志，不需要历史桌面定制 logo。

## 工具与空间

使用 Windows x64 和 Python **3.13.1**。依赖版本固定为 Pillow **11.3.0**、NumPy **2.3.3**、ispc_texcomp **1.0.1**；缺少的 Python 包会安装到流水线 `.runtime/`。

Hactool 有校验下载入口。FFmpeg **8.0** 必须符合工具锁，可使用 `--ffmpeg` 指定。Vita SDK 的 `psp2pvrt64.exe` 和 `psp2gxt.exe` 首次从本机 `D:/unity/PSVITA/sdk/host_tools/bin/` 复制到工具缓存，并校验 SHA。

只有游戏数据目录不足以在空白机器完成重建；还需要密钥、固件字体和编码工具。脚本支持从无转换缓存开始运行，但目前尚未通过清空全部转换缓存后的单次全量重建验收。已有验收采用分阶段转换与已验证缓存续跑。

## 样本、全量和续跑

从仓库根目录执行：

**1. 检查工具与依赖**

```powershell
python prepare-mofa-vita.py --setup
```

**2. 运行样本门禁**

```powershell
python prepare-mofa-vita.py `
  --work-dir .work/mofa-asset-build `
  --verify-samples
```

**3. 执行全量构建**

```powershell
python prepare-mofa-vita.py `
  --work-dir .work/mofa-asset-build `
  --gate .work/mofa-asset-build/samples-main/verification.json `
  --jobs 8
```

**4. 检查交付资源**

```powershell
python prepare-mofa-vita.py --check
```

样本门禁绑定源输入和转换代码签名，覆盖原图、变体、70% 缩放、回退、PVRTC、
预览与音频。代码或来源改变后重新执行样本。
同一工作目录支持阶段续跑和内容寻址缓存；不要对同一目录并行启动两个构建。
已有完整输出不会被覆盖，重建另一份用 `--output <新目录>`。

并行最多使用 8 个工作进程，子进程线程数受限。
工作目录保存提取数据、中间归档和编码缓存，所需空间显著大于约 4.69 GiB 成品；
按输入、缓存和并发输出预留空间，失败时保留现场。

NVIDIA 机器可选：

**安装加速依赖：**

```powershell
python prepare-mofa-vita.py --setup-cuda
```

**用 CUDA 重新运行样本：**

```powershell
python prepare-mofa-vita.py `
  --work-dir .work/mofa-asset-build `
  --verify-samples `
  --image-backend cuda
```

**通过样本门禁后构建：**

```powershell
python prepare-mofa-vita.py `
  --work-dir .work/mofa-asset-build `
  --gate .work/mofa-asset-build/samples-main/verification.json `
  --image-backend cuda `
  --jobs 8
```

CUDA 只用于有收益的大图缩放、调色和 BC3 解码，70% RGBA8 路径匹配 Pillow 整数滤波。
原图变体不符合固定输出 SHA 时回 CPU 重算；小图保留 CPU。
DXT 仍用锁定 ISPC，PVRTC 仍用原 SDK 编码器，按纹理块有界并行。
这是局部加速，没有 CUDA PVRTC 编码实现，也不把缩放倍率当整包加速倍率。

## 验收与项目同步

保留项目既有 70% 变体策略、保护纹理、低内存 fallback、逻辑坐标、HED/NAM、
分卷和固定 11,616 项 PVRTC 选择。音频为 `voice.mrg` 与 `bgm.mrg`，
9,470 个 Ogg 加 `M10.bgmstart.mrg` 共 9,471 个逻辑成员。

当前交付为 **103 个物理文件、5,030,884,638 字节**。
这里的 103 个文件是转换与验收阶段的散件清单；设备运行交付将其封装为 `data00.pak`、`data01.pak`、`data02.pak`，并保留绑定清单。
101 个文件与主分支历史锁逐字节一致；
`movie/logo.mp4` 和实际清单按本次输入与门禁独立验证。
不要求这两项等于历史定制 logo 包，也不改写旧锁来接受差异。

验收检查完整物理集合、清单内容、所有音频成员、归档 SHA 和纹理预算，
成功后发布 `assets/`、`asset-validation.json`、`delivery.json` 和安装说明，
自动把清单、启动 profile、图集及音频索引同步到项目，并保存 SHA 绑定收据。

已有完整包需要重新同步时：

```powershell
python prepare-mofa-vita.py --sync-project
```

随后检查 VPK 与资源绑定：

```powershell
python vita_asset_pipeline/build_binding.py --check
```

同步先验收资源，随后按[构建指南](03-构建与工具链.md)重建 VPK。
完整资源验收、元数据绑定和实机运行是不同检查。

## 生产配方与专项开发

`production/` 固定主分支生产依赖、合同、工具锁及宿主辅助程序。
其中有 **127 项历史二进制编码差分**，必须匹配源生成中间结果与输出 SHA；
不是纯元数据，也不表示完整还原所有旧编码算法。
来源、源码和许可见[配方说明](../vita_asset_pipeline/production/tools/source_replay/README.md)。
不得为了接受不同输出改写固定锁。

原版 PNG 母版导出是独立历史工具，入口为 `tools/export-original-switch-png.py`、
`finalize-original-switch-png.py` 和 `repair-original-switch-scaling.py`。
它只处理声明的源版本，不替代含更新、汉化、变体及音频的完整包。
HD×0.5、普通图×0.75、控制图原采样，以及按生产表拆分语言、保留逻辑尺寸等规则
见脚本；历史审计见[证据索引](evidence/README.md)。

[安装](08-素材与安装.md) · [构建](03-构建与工具链.md) · [English](10-switch-asset-extraction.en.md)

## 日文剧情与 UI 补充包

主资源包以外的日文内容由两份补充包提供：`language-ja.mrg` 包含日文剧情行和 FOT-MatissePro 字体；`language-ja-ui/` 包含 `allui_ja.hed`、`allui_ja.nam`、`allui_ja.mrg`，提供日文设置、菜单和帮助界面。两者均放在 `ux0:data/WitchontheHolyNight/` 下，与 `assets/` 同级。仅安装 VPK 或主 PAK 不会带入这两份资源。

剧情源必须是匹配支持版本的原版日文 RomFS，至少含 `script_text.mrg`（10 个原始多语言块）与 `ja/FOT-MatissePro-B.otf`。流水线取前两块作为日文偏移表/文本，核对英文行 ID 与当前三卷 PAK 的精简脚本清单；允许已知英文第 964 行差异。字体须为 OpenType CFF（`OTTO`）。补充剧情包写入 PAK 清单绑定，避免混搭不同版本。

UI 源是原版 Switch PNG 导出目录，须有完整 `manifest.json`、`allui` 归档的日文 `_JA.NXZ` 图集，以及 `SYSMES_TEXT.DAT` 和 `CONTHELP_TXT_UV.BIN` 导出。打包器逐项检查源 PNG 哈希和尺寸，保持逻辑布局；编码图超过 Vita 的 960×1080 延迟加载边界时缩小编码图像，不改逻辑 UV 尺寸。输出只包含日文设置、菜单、显示图集和上述界面文字/UV 数据。

先按本指南生成并验收主资源 `assets/`，再执行：

```powershell
python prepare-mofa-vita.py `
  --pack-japanese `
  --japanese-romfs D:/path/to/original-romfs `
  --japanese-ui-export D:/path/to/png-export
```

默认输出为 `dist/ux0/data/WitchontheHolyNight/language-ja.mrg` 与 `language-ja-ui/`。路径可配合 `--output` 改变。已有同名输出时命令会停止，避免覆盖；更新应先保留旧输出，再使用新的输出目录生成和比对。最终安装布局如下：

```text
ux0:data/WitchontheHolyNight/
├── assets/                 # data00.pak、data01.pak、data02.pak 与绑定清单
├── language-ja.mrg
└── language-ja-ui/
    ├── allui_ja.hed
    ├── allui_ja.nam
    └── allui_ja.mrg
```

以上是离线格式/哈希检查，不代表设备运行验收。安装后重启游戏，再检查日文设置、标题、帮助、剧情字形、长文本和读档界面。
