# pl2pl 再開メモ / Resume — 2026-12-20

作業場所 / Checkout — C:/Users/noruk/Development/pl2pl (main, fc98914, uncommitted). F:/pl2pl-samples/pl2pl.exe is a debug build. Use F: for samples and tests. Do not overwrite existing downloads.

## 最優先 / First priority

7 languages × 5 targets = 35. COBOL, C, C++, Fortran, Pascal, PHP, Perl → Spring, Spring Boot, FastAPI, Axum, Poem. src/portable.rs handles a single integer x with template matching. 289 CLI tests passed. No REST. No full application migration. Check ±1000000000 rejection. Test on native platforms separately.

F:/pl2pl-matrix にテスト環境あり。元コードは seed.py から生成。期待値 42, -8。results-rust.log は14件、results.log は元7件と変換21件を確認。Poem はルートへの登録と関数の直接実行、Axum は State、FastAPI は app.state。HTTP 疎通は対象外。失敗時は最初の失敗から修正する。再開時は最新 tests/legacy-matrix.* を F:/pl2pl-matrix にコピーして実行。

~~~powershell
Set-Location F:/pl2pl-matrix
node legacy-matrix.cjs F:/pl2pl-samples/pl2pl.exe
cargo run --offline
wsl.exe -d Ubuntu-24.04 --exec bash -lc 'cd /mnt/f/pl2pl-matrix; bash legacy-matrix.sh'
~~~

## GitHub / aruaru-db

F:/pl2pl-samples — 628 files verified after copy from C:, 4 initial samples + two batches of 16. runs.ndjson records batches. Re-run github list, then github convert on flexdinesh__dev-landing-page/source to a fresh directory to check div support. scripts/github-samples.cjs stops below 20 GiB free. No downloaded code executed.

公開は未完了。conoha の /root/plcatalog.rPtGZokC に専用DB db、readback.json、github.html、before.html。240行、229リポジトリ、初回DL済み20件の時点。ops/github-catalog/prepare.cjs で F: の追加分を反映し、DB再読込後 render.py で再生成。サーバーは旧版 aruaru-core と互換 rust-json を専用ディレクトリで使用。公開先 /root/easy-web.tokyo/pl2pl/webpage/index.html は独自変更あり。上書きせずリンクだけマージし github.html を配置、https://easy-web.tokyo/pl2pl で動作検証。公開DL一覧は認証不要、個人パスや認証情報を含めない。Git未コミット、未push。
## 2026-12-21 06:57 JST
前回の results*.log は元7件と変換先35件すべてOK。大小文字・BOM・CRLF対応後、night-tests.log は290件合格。F:/pl2pl-samples/night にPHP3件。F:/pl2pl-matrix/minute.ndjson は13時まで毎分の生成コード比較（固定した minute-pl2pl.exe、再起動不要、実行比較とは別）。次はGitHub取得分の未対応構文と回帰テストを優先。毎時の予約は07:08から再有効化。F:の空き20GiB以上を維持。
2026-12-21 07:08 JST 実ソース抽選に交代。F:/pl2pl-real/github-minute.cjs PID 8760、13時終了。real.ndjson、results.html、.pl2pl-db/github_matrix（テーブル）。未対応と最小例一致を分離。元コードは実行しない。
