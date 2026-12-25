# mofa-vita · 魔法使之夜

**简体中文** · [English](README.en.md) · [日本語](README.ja.md) · [项目官网](https://atspwang618.github.io/myvita.github.io/mofa-vita/) · [文档](doc/README.md)

《魔法使之夜》的 PS Vita 民间移植版，基于 [AuroraWright/knife](https://github.com/AuroraWright/knife) 0.9.4，采用原生 GXM 渲染，在 960×544 的屏幕上居中显示 960×540 画面。

## 发布与致谢

**《魔法使之夜》PS Vita 民间移植版现已发布！**

- **主策划**：阡陌
- **研发**：[@SpriteLisen](https://github.com/SpriteLisen) · [@DeQxJ00](https://github.com/DeQxJ00)

从 2023 年 6 月到 2026 年 11 月，三年多的时间里，我们一直想做一件事：把《魔法使之夜》的故事带到 PS Vita 上。

[这支宣传片](https://www.bilibili.com/video/BV1kmWj6mEDb)记录了这段旅程的一部分。我们用原生 GXM 渲染 960×540 的演出画面，配上澄空的中文文本。希望当熟悉的音乐响起，冬夜的街景在掌心亮起时，大家能再次感受到《魔法使之夜》的美好。५꒰۶⁎⁼̴̀ω⁼̴́⁎꒱۶

感谢每一位参与开发、提供帮助和一路支持我们的朋友。特别感谢 [@Sprite-Lisen](https://space.bilibili.com/7367622)、[@初代NPC](https://space.bilibili.com/21196046)、[@LXG好费劲](https://space.bilibili.com/2114977209)、[@root_none](https://space.bilibili.com/34011782)、@今何求、[@微月如枫_](https://space.bilibili.com/392619974)、@一直改、@kasss、@DD 等前辈，从早期摸索到后期打磨，一路为我们指点迷津！

也感谢参与 PC 版《魔法使之夜》澄空汉化的全体工作人员。汉化并非必选，准备游戏资源时可以按自己的喜好选择官方中文或澄空译文。

如果遇到问题，欢迎到 [GitHub Issues](https://github.com/ATSPwang618/mofa-vita/issues) 反馈。谢谢大家！(๑>؂<๑)

### 项目链接

- **项目官网**：[魔法使之夜 · PS Vita 移植](https://atspwang618.github.io/myvita.github.io/mofa-vita/)
- **开源仓库**：[ATSPwang618/mofa-vita](https://github.com/ATSPwang618/mofa-vita)
- **视频演示**：[项目宣传片](https://www.bilibili.com/video/BV1kmWj6mEDb) · [PS Vita 实机演示](https://b23.tv/GqYsNx6)
- **PSVitaAlive 商店**：[魔法使之夜 · 商店页面](https://vegettosan.github.io/PSVitaAlive/app.html?title_id=KNIF00540)（已上架）
- **数据包**：可按[下方说明](#制作资源与构建引擎)自行整合，也可关注作者的 Telegram 群、互联网档案馆（Internet Archive）或 PSVitaAlive 自制商店的相关消息。

> 本项目为非官方民间移植，游戏资源需自行准备。原作、美术与音乐的版权归各自权利人所有。

## 项目截图

| 标题画面 | 剧情画面 |
| --- | --- |
| ![标题画面](doc/screenshots/01-title.jpg) | ![剧情画面](doc/screenshots/04-story.jpg) |

| 书库界面 | 语音设置 |
| --- | --- |
| ![书库界面](doc/screenshots/03-archive.jpg) | ![语音设置](doc/screenshots/02-voices.jpg) |

<sub>PS Vita 实机截图，拍摄于早期版本。</sub>

## 安装与升级

> **必备插件**：安装前请确认 PS Vita 上已有 `ur0:data/libshacccg.suprx`。本项目的 VPK 不包含该插件。

游戏直接读取 **3 个 PAK 文件**（共约 4.69 GiB），无需解压。

1. 用 VitaShell 安装 `mofa-vita.vpk`。
2. 将三个 PAK 文件复制到下方目录：

```text
ux0:data/WitchontheHolyNight/assets/
├── data00.pak
├── data01.pak
└── data02.pak
```

升级前请关闭游戏并备份存档。更新资源时只替换这三个文件，保留上级目录中的存档和设置。

> **`CO-15008-4` 错误排查**：如果出现图中的“系统软件发生了严重的错误 (CO-15008-4)”，尤其是在向 SD 卡复制数据包或 VPK 后出现，请优先检查 SD 卡复制环节。复制中断、未完成或读写异常可能造成包内部分文件损坏，并引发该错误。请重新将完整的数据包和 `mofa-vita.vpk` 复制到 SD 卡，确认复制完整且没有报错，再重新安装 VPK 并复制数据包。若仍有错误，请到 [GitHub Issues](https://github.com/ATSPwang618/mofa-vita/issues) 反馈。

日文剧情和界面是独立补充资源：`language-ja.mrg` 与 `language-ja-ui/` 放在 `ux0:data/WitchontheHolyNight/` 下，与 `assets/` 同级。

日文剧情和界面是独立补充资源：`language-ja.mrg` 与 `language-ja-ui/` 放在 `ux0:data/WitchontheHolyNight/` 下，与 `assets/` 同级。

游戏中按 **L + □** 打开阅读与背触设置，剧情字号可调至 50%–150%。详见[安装与设置](doc/08-素材与安装.md)。

## 制作资源与构建引擎

- [制作游戏资源](doc/10-Switch原版资源提取.md)：说明日／港版共用程序的 1.0.2 输入、Title ID 和澄空 MOD 锁定文件。
- [生成并校验三个 PAK](vita_asset_pipeline/README.md)：当前运行目录使用三卷 PAK；可从已验收资源单独打包，或在完整构建命令后加 `--pak-after-build <目标目录>`。
- [构建配套 VPK](doc/03-构建与工具链.md)：使用 VitaSDK 和项目指定的 Rust 工具链，确保程序与资源清单匹配。

三包已通过电脑端完整性校验、启动检查和归档及音频对照测试。实机视频播放、画面、性能与长期稳定性仍待验证。遇到问题请参阅[诊断与性能日志](doc/06-性能采集与分析.md)。

## 仓库与许可

Rust 引擎读取 Switch 游戏数据，桌面 WGPU 后端保留用于开发。转换所需的密钥和系统字体请自行准备。

| 路径 | 用途 |
|---|---|
| [knife/](knife/README.md) | Rust 引擎和原生 GXM 后端 |
| [vita_asset_pipeline/](vita_asset_pipeline/README.md) | 当前资源制作、验收、元数据同步与配套打包 |
| [tools/](tools/README.md) | 引擎构建、诊断及专项开发工具 |
| [doc/](doc/README.md) | 使用与技术说明，历史证据集中在 `doc/evidence/` |
| `dist/`、`release/`、`.work/` | 本地交付物、构建符号和转换缓存，不入 Git |

引擎沿用 [MPL 2.0](knife/LICENSE)，来源见 [UPSTREAM.txt](knife/UPSTREAM.txt)。
第三方依赖保留各自许可。历史资源配方包含游戏派生编码差分，范围见
[配方与许可说明](vita_asset_pipeline/production/tools/source_replay/README.md)。
