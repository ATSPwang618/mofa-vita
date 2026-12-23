# mofa-vita · 魔法使いの夜

[简体中文](README.md) · [English](README.en.md) · **日本語** · [プロジェクトサイト](https://atspwang618.github.io/myvita.github.io/mofa-vita/) · [ドキュメント](doc/README.md)

[AuroraWright/knife](https://github.com/AuroraWright/knife) 0.9.4 をベースにした『魔法使いの夜』の PS Vita 向け非公式移植版です。GXM でネイティブ描画し、960×544 の画面中央に 960×540 の映像を表示します。

## リリースと謝辞

**『魔法使いの夜』の PS Vita 向け非公式移植版を公開しました！**

- **企画責任者**：阡陌
- **開発**：[@SpriteLisen](https://github.com/SpriteLisen) · [@DeQxJ00](https://github.com/DeQxJ00)

2023 年 6 月から 2026 年 11 月までの 3 年余り、私たちがずっと目指してきたのは、『魔法使いの夜』の物語を PS Vita に届けることでした。

[この映像](https://www.bilibili.com/video/BV1kmWj6mEDb)には、その道のりの一端を収めました。GXM による 960×540 のネイティブ描画と、澄空チームの中国語訳でお届けします。懐かしい音楽が流れ、手のひらに冬の夜の街並みが浮かぶとき、皆さんにも『魔法使いの夜』の魅力をもう一度味わっていただけたらうれしいです。५꒰۶⁎⁼̴̀ω⁼̴́⁎꒱۶

開発に携わってくださった方々、力を貸してくださった方々、そして応援してくださった皆さんに心から感謝します。特に、初期の試行錯誤から最後の仕上げまでご指導くださった [@Sprite-Lisen](https://space.bilibili.com/7367622)、[@初代NPC](https://space.bilibili.com/21196046)、[@LXG好费劲](https://space.bilibili.com/2114977209)、[@root_none](https://space.bilibili.com/34011782)、@今何求、[@微月如枫_](https://space.bilibili.com/392619974)、@一直改、@kasss、@DD をはじめとする皆さん、本当にありがとうございました！

PC 版の中国語訳を手がけた澄空チームの皆さんにも感謝します。中国語のゲームデータを用意する際は、公式訳と澄空チームの訳からお好きなほうをお選びいただけます。

不具合がありましたら、[GitHub Issues](https://github.com/ATSPwang618/mofa-vita/issues) までお知らせください。よろしくお願いします！(๑>؂<๑)

### 関連リンク

- **プロジェクトサイト**：[魔法使いの夜 PS Vita 移植版](https://atspwang618.github.io/myvita.github.io/mofa-vita/)
- **ソースコード**：[ATSPwang618/mofa-vita](https://github.com/ATSPwang618/mofa-vita)
- **動画**：[プロモーション映像](https://www.bilibili.com/video/BV1kmWj6mEDb) · [PS Vita 実機映像](https://b23.tv/GqYsNx6)
- **PSVitaAlive ストア**：[魔法使いの夜のストアページ](https://vegettosan.github.io/PSVitaAlive/app.html?title_id=KNIF00540)（掲載中）
- **データパック**：[以下の手順](#ゲームデータの作成とビルド)でご自身で作成できます。作者の Telegram グループ、Internet Archive、PSVitaAlive ストアでも関連情報をご確認いただけます。

> 本プロジェクトはファンによる非公式移植です。ゲームデータはご自身でご用意ください。原作、イラスト、音楽の著作権はそれぞれの権利者に帰属します。

## スクリーンショット

| タイトル画面 | ストーリー画面 |
| --- | --- |
| ![タイトル画面](doc/screenshots/01-title.jpg) | ![ストーリー画面](doc/screenshots/04-story.jpg) |

| ライブラリ画面 | ボイス設定 |
| --- | --- |
| ![ライブラリ画面](doc/screenshots/03-archive.jpg) | ![ボイス設定](doc/screenshots/02-voices.jpg) |

<sub>開発初期のバージョンを PS Vita 実機で撮影したものです。</sub>

## インストールと更新

> **必須プラグイン**：インストール前に、PS Vita 本体に `ur0:data/libshacccg.suprx` があることをご確認ください。このプラグインは VPK に含まれていません。

ゲームは **3 つの PAK ファイル**（合計約 4.69 GiB）を直接読み込みます。展開は不要です。

1. VitaShell で `mofa-vita.vpk` をインストールします。
2. 3 つの PAK ファイルを次の場所にコピーします。

```text
ux0:data/WitchontheHolyNight/assets/
├── data00.pak
├── data01.pak
└── data02.pak
```

更新前にゲームを終了し、セーブデータをバックアップしてください。ゲームデータを更新するときは PAK ファイル 3 つだけを入れ替え、親フォルダーにあるセーブデータと設定は残してください。

日本語のストーリーと UI は追加データです。`language-ja.mrg` と `language-ja-ui/` を `assets/` と同じ `ux0:data/WitchontheHolyNight/` に配置してください。

ゲーム中に **L + □** で文字サイズと背面タッチパッドの設定を開きます。文字サイズは 50～150% の範囲で調整できます。詳しくは[インストールと設定](doc/08-素材与安装.md)をご覧ください。

## ゲームデータの作成とビルド

- [ゲームデータの作成](doc/10-switch-asset-extraction.en.md)：ゲーム本編、更新データ、澄空 MOD を組み合わせる例を紹介しています。
- [PAK の作成と検証](vita_asset_pipeline/README.md)：現在の実行環境では 3 巻 PAK を使用します。検証済みデータから個別に作成するか、フルビルドに `--pak-after-build <出力先>` を追加できます。
- [VPK のビルド](doc/03-构建与工具链.md)：VitaSDK と指定の Rust ツールチェーンを使用し、ゲームデータのマニフェストと一致する実行ファイルを作成します。

PC 上で PAK の整合性、起動時のチェック処理、アーカイブと音声の読み出しを確認しました。PS Vita 実機での動画再生、描画、性能、長時間の安定性は未検証です。問題があれば[診断とログ](doc/06-性能采集与分析.md)をご覧ください。

## リポジトリとライセンス

Rust 製のエンジンで Switch 版のゲームデータを読み込みます。開発用のデスクトップ版 WGPU バックエンドも残しています。変換に必要な鍵とシステムフォントはご自身でご用意ください。

[knife/](knife/README.md) にエンジン、[vita_asset_pipeline/](vita_asset_pipeline/README.md) にデータ作成ツール、[tools/](tools/README.md) に開発用ツール、[doc/](doc/README.md) にドキュメントがあります。`dist/`、`release/`、`.work/` はローカルの出力先で、Git の管理対象外です。

エンジンのライセンスは [MPL 2.0](knife/LICENSE) です。由来は [UPSTREAM.txt](knife/UPSTREAM.txt) をご覧ください。第三者の依存ライブラリにはそれぞれのライセンスが適用されます。過去の変換手順に含まれるゲーム由来のエンコード差分については、[対象範囲とライセンス](vita_asset_pipeline/production/tools/source_replay/README.md)をご確認ください。
