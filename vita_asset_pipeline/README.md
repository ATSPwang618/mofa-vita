# 魔夜 Vita 资源流水线

仓库入口为 `prepare-mofa-vita.py`，默认输出 `dist/ux0/data/WitchontheHolyNight/assets/`。按本体、更新、澄空 MOD 的顺序合并输入，保留本项目的 70% 变体与固定 PVRTC 策略，音频输出为 `voice.mrg`、`bgm.mrg`。

操作说明集中维护在以下文档：

- [资源构建：输入、工具准备、样本验证、全量构建与 CUDA](../doc/10-Switch原版资源提取.md)
- [Asset build guide (English)](../doc/10-switch-asset-extraction.en.md)
- [VPK 构建与工具链](../doc/03-构建与工具链.md)
- [交付目录与安装](../doc/08-素材与安装.md)

全量构建须通过与输入、转换代码绑定的样本门禁。完整交付验收后自动同步项目清单、启动文件表、图集索引与音频索引；VPK 构建检查 `knife/knife/data/vita_asset_binding.json`，防止内嵌元数据与资源错配。主机验收不等同于 Vita 实机验证，零缓存全量重建尚未独立验收。

`production/` 保留 main `09d9a49a653629f9a6cc1cae08df38259b629cbb` 的必要生产依赖，逐文件来源 SHA 见 `production/upstream.json`。其中包括 127 项历史编码二进制差分及三个自编译宿主辅助程序，源码与许可见 [source_replay 说明](production/tools/source_replay/README.md)。构建不依赖外部 `tools/` 转换脚本或月姬工程。

本目录的 `.runtime/` 是本机工具缓存；工具、密钥和游戏成品不提交 Git。首次运行仍需合法取得的密钥、固件字体与 SDK 编码工具等输入，详细要求见资源构建文档。Pillow 许可保留在 [PILLOW-LICENSE.txt](PILLOW-LICENSE.txt)。


## 可选：原生三包（MOFAPAK1）

使用包含 `knife-assets` 的新版 Vita 程序。旧版 1.21 程序不识别 PAK。此步骤只改变存储布局，不会重新编码图像、音频或视频。不要把这些包加入 VPK。

### 从已有资源生成

在仓库根目录运行，`--output` 指向包含 `assets` 的目录，`--pack-pak` 指向尚不存在的**最终资源目录**：

```powershell
python prepare-mofa-vita.py --output dist/WitchontheHolyNight --pack-pak dist/pak-v1/ux0/data/WitchontheHolyNight/assets
python prepare-mofa-vita.py --output dist/WitchontheHolyNight --verify-pak dist/pak-v1/ux0/data/WitchontheHolyNight/assets
```

如使用流水线默认的散件输出 `dist/ux0/data/WitchontheHolyNight`，省略 `--output` 即可。也可以在原有全量构建命令后加 `--pak-after-build dist/pak-v1/ux0/data/WitchontheHolyNight/assets`，生成并同步散件后再封装。全量转换仍需使用当前代码对应的样本验证结果。两种方式都保留散件，另需约 4.7 GiB 可用空间。命令不会覆盖已有目标；更新请换一个新目录。

`--pack-pak` 和 `--verify-pak` 要求原始散件与项目绑定匹配。二者均完整验证原始散件，后者还会从原始清单重建目录表并逐项核对包内 SHA-256。生成阶段先写到临时目录，完成回读验证后才发布。`--check` 仍用于散件，不要指向三包目录。

### 安装与回退

1. 关闭游戏，备份存档、原程序及旧 `assets`。安装支持三包且与本次清单匹配的 VPK。
2. 将 `data00.pak`、`data01.pak`、`data02.pak` 一起放到 `ux0:data/WitchontheHolyNight/assets/`，不需要解压，不要再嵌套一层 `assets`。不要替换保存存档、设置、日志的父目录。
3. 启动时只要发现任一卷，就要求三卷完整且索引一致，不从旧散件补文件。**回退**时移出全部三卷，恢复整套匹配的散件；旧 VPK 也必须搭配散件使用。
4. 设备上检查开场视频、标题、剧情与语音、音乐、跨场景切换及存读档。PC 验包和编译不能替代这些检查。

### 格式与验证范围

- 每卷以 64 字节小端头开始：8 字节 `MOFAPAK1`，六个 u32（卷号、卷数、条目数、记录长度、索引 CRC32、该卷文件长度），32 字节资源清单 SHA-256。三卷使用同一份索引，无第四个文件。
- 每项 140 字节：96 字节 NUL 补齐的 ASCII 相对路径，三个 u32（卷号、绝对偏移、字节数），32 字节内容 SHA-256。按大小降序、同大小按路径排序，依次放入当前最短卷。每项 4 KiB 对齐，不二次压缩、不拆分单个文件，每卷不超过 `0x7fffffff` 字节。
- Vita 启动时核对卷号、长度、目录表、成员边界、编译清单标识及既有启动 CRC。大文件仍只抽查首尾；不在设备上扫描全部内容。剧情分卷、音频库、视频通过有界偏移读取。存档、设置、缓存和日志不经过 PAK。

### 开发测试

```bash
python3 -B -m unittest discover -s vita_asset_pipeline/tests
export KNIFE_LOOSE_ASSETS="$PWD/dist/WitchontheHolyNight/assets"
export KNIFE_PAK_ASSETS="$PWD/dist/pak-v1/ux0/data/WitchontheHolyNight/assets"
cd knife
cargo test --locked -p knife-assets -p knife-platform-vita -p knife-core -p knife-audio --lib
cargo test --locked -p knife-platform-vita -p knife-core -p knife-audio --test native_pak -- --ignored
```
