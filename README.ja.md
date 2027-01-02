# Dev Toolbox

[English](README.md) | [简体中文](README.zh-CN.md) | 日本語

<img src="apps/desktop/resources/dev-toolbox-icon.png" width="72" alt="Dev Toolbox アイコン">

**Rust と GPUI Kit で構築したネイティブな開発ツールボックス。**

[公式サイト](https://toolbox.microapp.store/ja/) · [オンラインツール](https://toolbox.microapp.store/ja/tools/) · [ダウンロード](https://toolbox.microapp.store/ja/download/) · [更新履歴](https://toolbox.microapp.store/ja/changelog/)

デスクトップアプリの実行に JRE、Node.js、WebView は不要です。

## 実行

Windows 11 x64 と Direct3D 11 対応のグラフィックスドライバーが必要です。Rust/MSVC、Visual Studio C++ Build Tools、Windows SDK をインストールし、リポジトリのルートで実行してください。

```powershell
cargo run --locked -p dev-tool-box
# テストとリリース実行ファイルのビルド
./scripts/Build-Windows.ps1
```

ツールチェーンは Rust 1.100.1、GPUI Kit は 0.13.0 に固定しています。実行ファイルは `dist/windows/DevToolbox.exe` に生成されます。初回ビルドでは依存関係をダウンロードします。

## 言語

デスクトップ版は簡体字中国語、英語、日本語に対応しています。サイドバー下部で言語を選択すると、設定を端末に保存し、次回起動時に復元します。既存のインストールは別の言語を選ぶまで中国語を維持します。切り替えると画面のラベル、入力ヒント、状態メッセージ、日時と Cron の説明が更新され、入力内容、メモ、タスクは保持されます。日本語表示には Windows の Yu Gothic UI フォントを使用します。

Web サイトも [English](https://toolbox.microapp.store/)、[简体中文](https://toolbox.microapp.store/zh-CN/)、[日本語](https://toolbox.microapp.store/ja/)に対応しています。

## 機能

**15 個のデスクトップツール**を **5 つのグループ**に分類しています。処理はすべて端末内で実行し、**ライト・ダークテーマ**と複数ディスプレイに対応したウィンドウサイズ調整を提供します。

- **データ形式**：
  - **JSON ワークベンチ**：リアルタイム解析、色付きの折りたたみツリー、圧縮・展開、コピー、エスケープと解除、行番号、キーの並べ替え、XML/YAML/TOML 変換、Java/Go/Rust/TypeScript/Python/Kotlin のモデル生成。
  - **変換パイプライン（ミニ CyberChef）**：URL/Base64/Hex/Unicode/Gzip/JSON などをレシピとして組み合わせ、各段階の結果を確認できます。よく使うプリセットも用意しています。
  - **テキスト比較**：元のテキストと変更後のテキストを左右で編集し、比較・入れ替え操作と、追加・削除行数を含む色付き Unified Diff を表示します。
- **エンコードとセキュリティ**：
  - **エンコードとハッシュ**：エンコード・デコード、ハッシュ、暗号化と署名を分類し、入力や設定の変更で自動計算します。行単位の Base64、URL、Hex、Unicode、HTML エンティティ、Gzip+Base64、MD5、SHA-1/256/512、CRC32、HMAC-SHA256、AES-128-CBC、複数アルゴリズムのファイルハッシュに対応します。鍵入力は必要な場合のみ表示し、表示・非表示を切り替えられます。
  - **JWT 解析**：ヘッダーとペイロード、`iat/nbf/exp` の日時、有効期限を確認し、HS256/384/512 署名を端末内で検証します。鍵は表示・非表示を切り替えられます。
  - **UUID と鍵**：UUID v4/v7、NanoID、高エントロピーの Hex/Base64 鍵、パスワードを一括生成します。行ごとにコピーできるリストとテキスト表示を切り替えられます。
- **開発ユーティリティ**：
  - **タイムスタンプ**：Unix の秒・ミリ秒・マイクロ秒とローカル・UTC・ISO 8601 日時を一括で相互変換します。現在の日時をコピーできます。
  - **正規表現抽出**：Rust regex 構文ですべての一致を抽出します。先読み・後読みと後方参照は非対応です。
  - **Cron 解析**：5・6・7 フィールドの標準・Spring/Quartz Cron を解析し、選択した言語の説明と次の 10 回の実行日時を表示します。
  - **進数と色**：2・8・10・16 進数の相互変換と、色見本付き HEX/RGB/HSL 変換に対応します。
- **画像ツール**：
  - **QR コード**：サイズ、`L/M/Q/H` 誤り訂正、`0～12` モジュールの余白、中央のロゴを設定して PNG に書き出せます。余白が 4 モジュール未満の場合は読み取りに関する注意を表示します。
  - **画像ツール**：PNG/JPG/WebP の変換、縮小、圧縮、画像と Base64 Data URL の相互変換、ローカルへの書き出しに対応します。
- **ドキュメントと執筆**：
  - **メモ帳**：複数タブの作成・名前変更・終了、行番号と等幅フォントの切り替え、日時挿入・空行削除・空白除去・重複行削除・並べ替え、TXT の読み込みと書き出し、端末への自動保存。
  - **Markdown エディター**：左右の編集欄とネイティブ GPUI プレビューで、見出し、太字・斜体、インラインコード、リンク、引用、リスト、表、コードブロック、区切り線に対応します。プレビューのみの表示、`.md` の読み込みと書き出し、自動保存を提供します。
  - **ToDo リスト**：下の入力欄で Enter を押して追加し、すべて・未完了・完了の絞り込みと件数表示、行内編集、作成日時、完了済みの削除、Web 版と互換の JSON バックアップの読み込みと書き出しができます。

すべて端末内で処理し、アップロードやテレメトリーはありません。言語・テーマ設定と執筆データは `%LOCALAPPDATA%\DevToolbox\` に保存します。それ以外の開発ツールの入力はメモリー上に保持し、終了時に破棄します。

`Ctrl+Enter` で現在のツールの標準操作を実行し、`Ctrl+Q` で終了します。テキストツールの入力上限は 2 MB です。

AES は `Key|IV` 形式を使用し、Key と IV はそれぞれ 16 UTF-8 バイトです。CBC は開発時の互換性確認用で、認証付き暗号化を提供しません。新しい機密データの保存には使用しないでください。

## ディレクトリ構成

```text
apps/desktop/         GPUI Kit のデスクトップ画面
crates/toolbox-core/  テキスト・画像・執筆ツールと多言語対応の Rust コア
docs/                 リリース手順とプロジェクト文書
installer/windows/    Inno Setup インストーラー設定
scripts/              Windows ビルド、テスト、リリース検証、サイト生成
website/              多言語サイトと 15 個のブラウザー内ツール
```

## 検証

```powershell
python scripts/check_project.py
cargo fmt --all -- --check
cargo test --locked -p toolbox-core
cargo check --locked --workspace
```

ネイティブウィンドウを開かず、システムのマウス・キーボード・クリップボードを操作しないバックグラウンドテスト：

```powershell
./scripts/Test-Background.ps1
```

`headless-tests` は GPUI のメモリー内 TestPlatform で実際のコンポーネントを描画し、仮想イベントを送ります。15 ツールの操作、言語・テーマの切り替え、非同期ファイル選択、エラー状態、各ウィンドウサイズの操作部品を検証します。

## Windows インストーラーとリリース

```powershell
./scripts/Build-Installer.ps1
# リリース実行ファイルのビルド済みの場合：
./scripts/Build-Installer.ps1 -SkipAppBuild
# 隔離ディレクトリでサイレントインストールとアンインストールを検証：
./scripts/Verify-Installer.ps1
```

追加のビルド依存関係は Inno Setup 6 と Python の `pefile` パッケージです。リリース実行ファイルは Windows GUI サブシステムと静的 MSVC CRT を使用し、ICO とバージョン情報を埋め込みます。サイドバーには同じデザインの PNG を使用します。インストーラーは `dist/installer/DevToolbox-Setup-0.4.0-x64.exe` に出力し、`SHA256SUMS.txt` と `.sha256` ファイルも生成します。

リリースとサイト更新の手順は [docs/RELEASING.md](docs/RELEASING.md) と [website/README.md](website/README.md) を参照してください。

## ライセンス

[MIT License](LICENSE)
