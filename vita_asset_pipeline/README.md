# 魔夜 Vita 资源流水线

仓库入口为 `prepare-mofa-vita.py`，完整资源构建默认输出已验收的中间资源到 `dist/ux0/data/WitchontheHolyNight/assets/`；当前 Vita 安装使用三卷 PAK，生成步骤见下文。当前生产配方支持日／港版共用程序：v0 本体 `010012A017F18000` 与 1.0.2 更新 `010012A017F18800`（`v131072`）。美版和其他更新版本不在已验收范围内。按本体、更新、澄空 MOD 的顺序合并输入，保留本项目的 70% 变体与固定 PVRTC 策略，音频输出为 `voice.mrg`、`bgm.mrg`。详细支持范围见[资源制作说明](../doc/10-Switch原版资源提取.md)。

操作说明集中维护在以下文档：

- [资源构建：输入、工具准备、样本验证、全量构建与 CUDA](../doc/10-Switch原版资源提取.md)
- [Asset build guide (English)](../doc/10-switch-asset-extraction.en.md)
- [VPK 构建与工具链](../doc/03-构建与工具链.md)
- [交付目录与安装](../doc/08-素材与安装.md)

全量构建须通过与输入、转换代码绑定的样本门禁。完整交付验收后自动同步项目清单、启动文件表、图集索引与音频索引；VPK 构建检查 `knife/knife/data/vita_asset_binding.json`，防止内嵌元数据与资源错配。主机验收不等同于 Vita 实机验证，零缓存全量重建尚未独立验收。

`production/` 保留 main `09d9a49a653629f9a6cc1cae08df38259b629cbb` 的必要生产依赖，逐文件来源 SHA 见 `production/upstream.json`。其中包括 127 项历史编码二进制差分及三个自编译宿主辅助程序，源码与许可见 [source_replay 说明](production/tools/source_replay/README.md)。构建不依赖外部 `tools/` 转换脚本或月姬工程。

本目录的 `.runtime/` 是本机工具缓存；工具、密钥和游戏成品不提交 Git。首次运行仍需合法取得的密钥、固件字体与 SDK 编码工具等输入，详细要求见资源构建文档。Pillow 许可保留在 [PILLOW-LICENSE.txt](PILLOW-LICENSE.txt)。


## 最终运行资源：三卷 PAK（MOFAPAK1）

当前 Vita 运行交付使用 `data00.pak`、`data01.pak`、`data02.pak` 三卷主资源。程序从 `assets/` 直接有界读取，不需要解压；三卷必须来自同一次打包并与 VPK 内嵌清单匹配。PAK 不放进 VPK。旧版 1.21 不支持此格式，必须和旧版资源配套；不要混用程序与资源版本。

### 从已验收资源生成

在仓库根目录运行。`--output` 指向已有完整散件交付，`--pack-pak` 指向尚不存在的最终 PAK 目录：

```powershell
python prepare-mofa-vita.py --output dist/validated-loose --pack-pak dist/WitchontheHolyNight/assets
python prepare-mofa-vita.py --output dist/validated-loose --verify-pak dist/WitchontheHolyNight/assets
```

`dist/WitchontheHolyNight/` 是推荐的交付根目录；其 `assets/` 放三卷 PAK 和 `vita-540p-assets.json` 清单。打包命令以完整、已验收的散件 `assets/` 为输入，生成独立 PAK 目录，不会改写源文件。打包期间需额外约 4.7 GiB 空间。命令不会覆盖已有目标；更新请换一个新目录。

`--pack-pak` 和 `--verify-pak` 要求作为制作输入的完整散件与项目绑定匹配。两者都会验证输入；`--verify-pak` 还会从清单重建目录表并逐项核对包内 SHA-256。生成阶段先写入临时目录，完成回读验证后才发布。运行交付和设备安装使用三卷 PAK；散件是转换、验收和重新打包的中间输入，不是当前设备目录的回退方案。

### 安装

1. 关闭游戏，备份存档、原程序及旧资源。安装支持三卷 PAK 且与本次清单匹配的 VPK。
2. 将 `data00.pak`、`data01.pak`、`data02.pak` 一起放到 `ux0:data/WitchontheHolyNight/assets/`，不需要解压，也不要再嵌套一层 `assets`。不要替换保存存档、设置和日志的父目录。
3. 启动时只要发现任一卷，就要求三卷完整且索引一致。缺卷或混入其他交付的卷会被拒绝；不要与散件或旧版本文件混放。
4. 设备上检查开场视频、标题、剧情与语音、音乐、跨场景切换及存读档。PC 验包和编译不能替代这些检查。

### 格式与验证范围

- 每卷以 64 字节小端头开始：8 字节 `MOFAPAK1`，六个 u32（卷号、卷数、条目数、记录长度、索引 CRC32、该卷文件长度），32 字节资源清单 SHA-256。三卷使用同一份索引，无第四个文件。
- 每项 140 字节：96 字节 NUL 补齐的 ASCII 相对路径，三个 u32（卷号、绝对偏移、字节数），32 字节内容 SHA-256。按大小降序、同大小按路径排序，依次放入当前最短卷。每项 4 KiB 对齐，不二次压缩、不拆分单个文件，每卷不超过 `0x7fffffff` 字节。
- Vita 启动时核对卷号、长度、目录表、成员边界、编译清单标识及既有启动 CRC。大文件仍只抽查首尾；不在设备上扫描全部内容。剧情分卷、音频库、视频通过有界偏移读取。存档、设置、缓存和日志不经过 PAK。

### 开发测试

```bash
python3 -B -m unittest discover -s vita_asset_pipeline/tests
export KNIFE_LOOSE_ASSETS="$PWD/.work/validated-loose-assets/assets"
export KNIFE_PAK_ASSETS="$PWD/dist/WitchontheHolyNight/assets"
cd knife
cargo test --locked -p knife-assets -p knife-platform-vita -p knife-core -p knife-audio --lib
cargo test --locked -p knife-platform-vita -p knife-core -p knife-audio --test native_pak -- --ignored
```

### 日文剧情与 UI 补充包

完整资源包支持在已验收的 `assets/` 上附加日文剧情/字体归档和日文 UI 归档。准备原版日文 RomFS（含 `script_text.mrg`、`ja/FOT-MatissePro-B.otf`）以及带 `manifest.json` 的原版 PNG 导出目录（用于日文 UI），然后从仓库根目录运行：

```powershell
python prepare-mofa-vita.py `
  --pack-japanese `
  --japanese-romfs D:/path/to/original-romfs `
  --japanese-ui-export D:/path/to/png-export
```

流水线会验证当前完整 `assets/` 与项目绑定，临时封装并校验三卷 PAK，以同一资源清单绑定剧情包，之后构建 UI 包。默认生成 `dist/ux0/data/WitchontheHolyNight/language-ja.mrg` 和 `language-ja-ui/allui_ja.{hed,nam,mrg}`；输出已存在时会停止，不覆盖。部署时将两个补充包放在 `assets/` 的父目录，和 `assets/` 同级。源数据与算法边界、格式和手动构建步骤见[资源提取说明](../doc/10-Switch原版资源提取.md)。
