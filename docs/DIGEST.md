# DIGEST (2026-12-27) — 毎回これだけ読み、作業後は追記せず全体を書き直す

- repo aon-co-jp/pl2pl。作業ブランチ `fix-py2rust-panics-2026-12-27`(7260c5d)。main には未マージ。
- 作業フォルダは `F:\sandbox`(pl2pl は `F:\sandbox\pl2pl\pl2pl-latest`、git ではない)。実行は PC 本体の PowerShell(貼る1行だけ)。私の PC 側シェルは 4コア/4GB の Linux 仮想環境、cargo 入り。
- PC 側の実行は `scripts\run-stars.ps1`(言語別に独立プロセス)、姉妹リポジトリは `scripts\sister-check.ps1`(未実行)。
- 禁止: `git pull`、`rm -rf`、`F:\pl2pl` の変更、鍵の読み取り、`.tmp-*` の add。返答は日本語。
- VPS: `ssh conoha ...`(PC 側の ssh 設定)。クラウドからは届かない。今回は未実施。

## 実測済み(2026-12-27)
- py2rust のパニック3件を修正(複数バイト文字の切り出し8か所、`__init__` の unwrap、正規表現のグループ番号)。nanoGPT は 101→正常終了。
- 速度: プロファイルで `coll_stmt` が 53%。残り24か所の `Regex::new` を `rxc` に。keras の numpy/ops/nn.py 16.1→2.9秒、tensorflow/ops/numpy.py 45→15秒。単体テスト 320/0。
- js2rust 通過率(個別 rustc): nw.js 7/40、preact 2/40、one-api 3/40、impress.js 0/38。C: libsql 9/40、nmap 6/40、openvpn 0/40。「TODO 0件」は品質の指標にならない。
- x3mem: `--multiplier` を8まで。3倍超は裏付け(圧縮×率+ファイル)が1.25倍ないと拒否、`--assume-ratio` 追加、テスト19/0(Linux 仮想環境)。実機 apply は未確認。

## 未実施・次
- 速度: `tensorflow/ops/numpy.py` はまだ15秒。再プロファイル(`$HOME/prof` に pprof 版)で次の上位を直す。
- 精度: 個別 rustc 通過率が低い。失敗の上位原因を集計して直す。
- cs2rust は URL 不具合(`c#`)修正後の再測定が未了。go・fortran・python の再測定も。`sister-check.ps1` 未実行。
- RMojo: `portable.rs` の言語表は PC で実行成功。集計は固定値のデモ(実データは github_matrix 経由)。`util.rs` は rust2mojo で関数2つのみ変換。
- x3mem: 大型 LLM・3D ゲーム対応は未着手。
- VPS UPLOAD、12リポジトリの major 更新、aruaru-llm、aruaru-db の libsqlite3-sys。

## English
Read only this file; rewrite it whole. Work branch `fix-py2rust-panics-2026-12-27` (7260c5d, not merged). Local work dir `F:\sandbox`; run on the PC via one-line PowerShell commands. Done and measured today: 3 py2rust panics fixed, 24 uncached regex compiles memoized (3-5x faster on keras files, 320 tests pass), per-file rustc pass rates recorded (low: 0-18%), x3mem multiplier up to 8 with a backing check (19 tests). Next: re-profile, raise rustc pass rate, re-measure c#/go/fortran/python, run sister-check, VPS upload (blocked: no route from cloud).
