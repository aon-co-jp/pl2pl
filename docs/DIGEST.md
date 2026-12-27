# DIGEST (2026-12-27 20:15) — 毎回これだけ読み、作業後は追記せず全体を書き直す

- repo aon-co-jp/pl2pl。作業ブランチ `fix-py2rust-panics-2026-12-27`。main には未マージ。
- 作業フォルダ `F:\sandbox`(pl2pl は `F:\sandbox\pl2pl\pl2pl-latest`、git ではない)。実行はローカル PC(PowerShell の1行)。クラウドでは回さない。
- 禁止: `git pull`、`rm -rf`、`F:\pl2pl` の変更、鍵の読み取り、`.tmp-*` の add。返答は日本語。
- VPS UPLOAD: 未実施。クラウドから届かない。PC 側で `ssh conoha 'cd /root/repository/pl2pl && git fetch -q && git merge --ff-only origin/main'`(接続先と鍵は PC 側の ssh 設定)。

## 実測済み(2026-12-27、PC 上の6言語、各5件、個別 rustc 通過数/検査数)
- C: coturn 4/40、blood 11/40、tailremote 4/40、zapret 6/40、nmap 6/40
- C#: DriverStoreExplorer 5/40、DotNetGuide 6/36、Dependencies 7/40、BenchmarkDotNet 17/40、DeskBox は170秒で時間切れ
- Fortran: fpm 21/40、stdlib 4/40、elmerfem・lapack は時間切れ
- Go: echo 0/40、lux 3/40、CasaOS 11/40、k6・netbird は時間切れ
- JavaScript: nw.js 7/40、preact 2/40、one-api 3/40、impress.js 0/38
- Python: nanoGPT 0/15、keras・gpt_academic は時間切れ、localstack は結果なし
- 通過率は 0〜50%。時間切れが約3割(全体 170秒)。keras では `ops/numpy.py`(337KB)と `numpy_test.py`(516KB)の1ファイルだけで25秒を超える。
- 速度: 残り24か所の `Regex::new` をキャッシュ化(keras の nn.py 16.1→2.9秒)。単体テスト 320/0。パニック3件修正。

## 構成テスト(2026-12-27 20:07 開始、結果待ち)
- 取得: COBOL / Perl / PHP+Laravel / Python+Django / Python+FastAPI。変換先: fastapi+react、rfastapi+reaxt(mojo)、rfastapi(rmojo)、rust+axum、rust+poem(すべて aruaru-db)。`scripts\run-stack.ps1` → `stack-out`。
- 事前確認で判明した未対応: COBOL は外部 `cobol_to`、Python/Java は外部 `2poem` が必要。PHP は `--target fastapi` のみ。backend `mojo`・frontend `reaxt` は未実装(react-ts で代用)。

## 次
1. `stack-out` の gaps を読み、未対応を分類して直す(cobol_to・2poem の導入、PHP 対応範囲、mojo/reaxt)。
2. 巨大ファイルの変換時間(`numpy.py` 15秒、上限は1ファイル25秒超)を再プロファイルして下げる。
3. 通過率の低い失敗の上位原因を集計して直す。
4. `sister-check.ps1` 未実行。x3mem: 倍率 8 まで+裏付け検査(テスト19/0)、LLM・3D ゲーム対応は未着手。
5. 12リポジトリの major 更新、aruaru-llm、aruaru-db の libsqlite3-sys。

## English
Read only this file; rewrite it whole. Branch `fix-py2rust-panics-2026-12-27`, not merged. Run everything on the local PC. VPS upload not done (unreachable from the cloud). Measured: per-file rustc pass 0-50%; about 30% of repos hit the 170 s whole-repo timeout (keras numpy.py alone >25 s). Stack test (COBOL/Perl/Laravel/Django/FastAPI -> 5 stacks) started 20:07; known gaps: cobol_to, 2poem, PHP only fastapi, no mojo backend or reaxt frontend.
