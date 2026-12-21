# DIGEST(毎回これだけ読む / read only this) 2026-12-21 17:02

**運用**: 作業開始時はこのファイルを読む。README/PORTING/POLICY は必要な箇所だけ検索して読む(全文は読まない)。作業のたびに、要約をさらに要約してこのファイルを上書きする(追記しない、30行以内)。

## 再開メッセージ(このまま貼る)
```
pl2pl(github.com/aon-co-jp/pl2pl、stars-loop-fix)の続き。日本語で返答。最初に docs/DIGEST.md だけ読む。
状態: rust2mojo は Mojo 1.2.0 で rustc と 6/7 一致。残り tests/mojo/d1_struct.rs(構造体未対応)。
次: ①src/mini.rs・src/emit_py.rs に構造体(@fieldwise_init)と1行 fn ②scripts/mojo-diff.sh 全件一致 ③src/util.rs を変換し RMojo(rmojo-pycompat d0765d0)で実行 ④RMojo の rmem・iOS・panic=abort 試験 ⑤12リポジトリ major bump 等(マージはユーザー判断) ⑥scripts/dev-loop.sh。
2026-12-21 17:30 まで開発。毎回 README(日英2つ)/PORTING/AGENTS/POLICY に日英1行、DIGEST を再要約して上書き、push。
VPS UPLOAD 未実施: ホスト・ユーザー名・鍵のパス(中身不要)・置き場所を聞き scripts/vps-upload.ps1 を作ってユーザーが実行。
決まり: rm -rf 禁止、.tmp-* をコミットしない、秘密を出さない、鍵を読まない、F:\pl2pl に触らない、git pull しない、REST を新規に作らない、実測した分だけ「できた」。
```

## English
Read only this file at start; search other docs for the part needed. After each step, re-summarize and overwrite it (30 lines max).
State: rust2mojo matches rustc on 6/7 samples (Mojo 1.2.0); d1_struct lacks struct support. Next: structs and one-line fns, util.rs on RMojo, RMojo rmem/iOS/panic=abort, 12-repo bumps (user decides merges), dev-loop.sh. VPS upload pending connection details. Same rules as above.
