# DIGEST (2026-12-22) 引っ越し再開メッセージ: これだけ読む。作業ごとに上書き(30行以内)
pl2pl(Rust製ソース変換器)と姉妹 RMojo/RFaRea/RFastAPI/aruaru-db(GitHub aon-co-jp)の続き。チャットは日本語。
## 決まり
- pl2pl は新規 clone の `stars-loop-fix` ブランチ。F:\pl2pl は触らない。`git pull` しない(`git fetch`)。
- `rm -rf` 禁止。`.tmp-*` はコミットしない。秘密は画面にもコミットにも出さない。鍵は読まない。
- 新 REST は作らない(Connect/gRPC)。「できた」は実測のみ。README.md / README.japan.md は同期。
- README/PORTING/POLICY は全文を読まない(末尾だけ)。
## 現状(実測)
- rust2mojo は試料 7/7 が rustc と一致(Mojo 1.2.0, WSL Ubuntu-24.04)。struct は src/mojo_struct.rs(整数/struct フィールドのみ)。push 済み(3788657)。
- WSL .NET 10.0.405 + DOTNET_ROOT=$HOME/.dotnet、PATH に同ディレクトリを追加。cargo test --locked --test net_e2e が 2/2 合格。以前の失敗原因は未確定。
- scripts/check-line-of.sh で src/util.rs の line_of を直接実行。Rust と Mojo・RMojo が38か所一致、文字途中のエラーも確認。既定モードの read は未対応。
- 比較テスト: `scripts/mojo-diff.sh <pl2pl> tests/mojo`(MATCH/DIFF 件数だけ見る)。
- RMojo(`rmojo-pycompat`, b5a7c61): str.format 対応、pl2pl 出力5件が rustc と一致。
- 12リポジトリ: `security-deps-2026-12-21` push 済み。auto-merge 設定は未確認、マージ判断はユーザー。
- cargo check 失敗: open-bar(ALSA不足)、rs-link-fusion(元から)、aruaru-llm(原因未調査)。
## 引っ越し再開メッセージ（別のアカウントに貼り付け可）
日本語で pl2pl を再開。新しい空の場所で以下を実行し、docs/DIGEST から着手してください。
git clone --single-branch -b stars-loop-fix https://github.com/aon-co-jp/pl2pl.git
cd pl2pl
毎回、終了・中断前に別アカウントでチャット履歴なしに再開できるよう docs/DIGEST を上書き。README・PORTING・AGENTS・POLICY の日英8ファイルと docs/DIGEST・docs/DIGEST.md を同期、選択コミットして push。
VPS は毎回 node scripts/public-guides.cjs でトップと /pl2pl/ の #pl2pl-public-guides を同期し HTTPS 照合。公開要約と GitHub 直リンクのみ（pl2pl stars-loop-fix 日英8件、姉妹9件 main）。内部情報は除外。
## 実測と次にやること
- pl2pl portable page-html page-vue sample.html --rmojo を追加。同じ場所の pl2pl-port が RFaRea 経由で RMojo d0765d0 の parse.mojo と page.mojo を実行。既定はRust。
- WSL Ubuntu 24.04、Rust、両処理系、Python 3.12 仮想環境で python3 -m pip install -r port/requirements.txt
- rustup target add wasm32-unknown-unknown の後 bash port/check.sh。各342件一致、FastAPI GraphQL・RFaRea open-cosmo・Tauri 互換コマンド・Hyper/Tokio 表示合格。
- 追加した page-react 入力は pl2pl 生成の Page() 単一要素のみ（LF/CRLF）。式・追加処理は拒否。Node.js WASM 456成功・7拒否。
- WSL cargo test --locked --bin pl2pl 299合格、port 3合格、bash port/check-cli.sh 24一致・4拒否。Windows x64 再ビルド版 Vue→React→HTML 合格。
- Windows x64 0.2.4 デバッグ版（React入力追加前）を実インストール済み（元のPCのみ、PATH変更なし）。本体・補助CLIのハッシュ一致。インストール先の pl2pl.exe test --out results は35/35合格、桁あふれ拒否、日本語入力3形式×6出力でRustとRMojoが一致、未対応3件拒否。
- React対応 Windows x64 は別IDで実インストール→内蔵35/35・桁あふれ拒否・24変換一致・4拒否・5ファイル一致→試験版のみ削除。旧版とPATH維持。再現は PORTING.md 末尾の installer/check-installed.ps1。ARM64 未検証。
- WSL 本体302・RMojo 24合格、Python/Mojo差分0。現行 util::read/write/write_report は PL2PL_MOJO_NATIVE_IO=1 (Mojo 1.2.0) または rmojo (RMojo b5a7c61)。PORTING.md 末尾参照。読込11件・書込7回・レポート5件一致（scripts/check-report.py）。RMojo は --read-file PATH / --write-file PATH を個別指定。次は files（収集・除外・並び順）。rxc、RMojo rmem/iOS/panic=abort、12リポジトリ依存更新も残る。
