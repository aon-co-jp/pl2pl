# DIGEST (2026-12-21) 引っ越し再開メッセージ: これだけ読む。作業ごとに上書き(30行以内)
pl2pl(Rust製ソース変換器)と姉妹 RMojo/RFaRea/RFastAPI/aruaru-db(GitHub aon-co-jp)の続き。チャットは日本語。

## 決まり
- pl2pl は新規 clone の `stars-loop-fix` ブランチ。F:\pl2pl は触らない。`git pull` しない(`git fetch`)。
- `rm -rf` 禁止。`.tmp-*` はコミットしない。秘密は画面にもコミットにも出さない。鍵は読まない。
- 新 REST は作らない(Connect/gRPC)。「できた」は実測のみ。README.md / README.japan.md は同期。
- README/PORTING/POLICY は全文を読まない(末尾だけ)。

## 現状(実測)
- rust2mojo は試料 7/7 が rustc と一致(Mojo 1.2.0, WSL Ubuntu-24.04)。struct は src/mojo_struct.rs(整数/struct フィールドのみ)。push 済み(3788657)。
- WSL .NET 10.0.405 + DOTNET_ROOT=$HOME/.dotnet、PATH に同ディレクトリを追加。cargo test --locked --test net_e2e が 2/2 合格。以前の失敗原因は未確定。
- scripts/check-line-of.sh で src/util.rs の line_of を直接実行。Rust と Mojo・RMojo が38か所一致、文字途中のエラーも確認。read は TODO。
- 比較テスト: `scripts/mojo-diff.sh <pl2pl> tests/mojo`(MATCH/DIFF 件数だけ見る)。
- RMojo(`rmojo-pycompat`, d0765d0): str.format 対応、pl2pl 出力5件が rustc と一致。
- 12リポジトリ: `security-deps-2026-12-21` push 済み。auto-merge 設定は未確認、マージ判断はユーザー。
- cargo check 失敗: open-bar(ALSA不足)、rs-link-fusion(元から)、aruaru-llm(原因未調査)。

## 次にやること
1. util.rs の read とファイル入出力 2. 変換で欠落する関数の報告 3. RMojo の rmem / iOS / panic=abort
4. 12リポジトリ major bump、aruaru-db の libsqlite3-sys 5. scripts/dev-loop.sh は rustc・Mojo・RMojo d0765d0 の3者比較で7/7一致。

## VPS upload(未実施)
ホスト名/IP、ユーザー名、鍵のパス(中身は不要)、アップロード先(案 /root/repository/pl2pl)をユーザーに聞き、scripts/vps-upload.ps1 を書いてユーザーのPCで実行してもらう。
