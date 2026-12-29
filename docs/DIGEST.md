# DIGEST (2026-12-29) — これだけ読む。追記せず全体を書き直す / Read only this; rewrite, never append

- (12-25 時点) cargo test 331/0、mojo-diff 7/7。
- 禁止: `git pull`、`rm -rf`、`F:\pl2pl` 変更、鍵の読取、`.tmp-*` add、stash 削除。
- テスト: WSL で `PATH=$HOME/.dotnet:$PATH DOTNET_ROOT=$HOME/.dotnet cargo test --release --locked`
- VPS: `ssh conoha 'cd /root/repository/pl2pl && git fetch -q && git merge --ff-only origin/main'`。VPS で Rust をビルドしない。ログ・控えは上限つき。
- `src/` の mod/依存追加は `webpage/converter` にも反映。`src/util.rs` は rustfmt 禁止。
- Web: 素人は HTML/CSS/一部 JS だけ。公開は Python 版、RMojo+RFastAPI は完全一致後に切替。確認は `experiments/notice/check.sh`。
- aruaru-llm の目標: Google/GitHub 調査+ChatGPT・Codex 系 OSS の良い所どりで、PC/タブレット/スマホ対応の Web とスマホアプリを新規作成(ライセンス順守)。aruaru-llm は Linux サーバーと Windows/Mac/Linux で動かす(目標)。最初の課題: お知らせ欄、動画一覧、検索・翻訳欄、壊れたページの修理(自動合否判定)。次にスマホ表示とアプリ作成。
- aruaru-llm 機能目標: チャット+添付、Win/Mac/Linux/Android/iPhone/iPad アプリ、指定された鍵ファイルで push/UP/DL 自動化(鍵は表示・コミット・AI 送信しない、実行前に了承)。
- 次: FastAPI の窓口まで比較 → pl2pl py2rust の失敗(辞書の一覧・内包表記・lambda 並べ替え)を修正。
- RMojo 修正 `83fdbde`(ブランチ notice-lab)は GitHub 未送信。
- 未対応: util.rs の RMojo 実行、RMojo rmem/iOS/panic=abort、auto-repair 失敗分岐、依存12リポのメジャー更新、aruaru-db/llm、VPS 実アップロード。
- 再開: 「作業フォルダ f:\sandbox 再開して」→ `F:\sandbox\RESUME29.md`。Resume: read that file first.
- Web 課題の合否判定: `experiments/web-tasks/`(設計 DESIGN.md)。aruaru-llm との接続、ブラウザー確認、py2rust 修正は未了。

## aruaru-llm の運用 (2026-12-29 追記) / Running aruaru-llm
**日本語**: aruaru-llm は VPS で1つだけ動かし(非同期・マルチスレッド)、open-sec・pl2pl・各サイトで共用する(分身の術でメモリ節約)。公開ページ https://easy-web.tokyo/aruaru-llm で翻訳と検索を試せる。入口 `/aruaru-api/` は easy-web.tokyo だけにあり(aruaru.tokyo・audiocafe.tokyo はただのホームページなので置かない)、回数制限つき(全サイト合計)で翻訳と検索だけ。デスクトップ版は Windows と Linux(v0.2.7)。macOS 版、公開チャット、open-sec・pl2pl との自動接続は未実装。
**English**: One async, multi-threaded aruaru-llm instance on the VPS is shared by open-sec, pl2pl and the sites to save memory. Try translation and search at https://easy-web.tokyo/aruaru-llm. The `/aruaru-api/` entry exists only on easy-web.tokyo (aruaru.tokyo and audiocafe.tokyo are plain homepages and do not use it), rate limited (shared total), translation and search only. Desktop builds: Windows and Linux (v0.2.7). Not yet: macOS, public chat, automatic use from open-sec and pl2pl.

## pl2pl の提供方法 (2026-12-29 追記) / How pl2pl is delivered
**日本語(予定)**: pl2pl はダウンロードして使う。オフラインで動くブラウザーアプリとし、更新や aruaru-search を使うときだけオンラインにする。現状: 配布物(v0.2.4、Windows・macOS・Linux)と `self-update` はある。オフラインのブラウザーアプリ化と aruaru-search 連携は未実装または未確認。
**English (planned)**: pl2pl is downloaded and runs as an offline browser app; it goes online only for updates and aruaru-search. Now: release v0.2.4 (Windows, macOS, Linux) and `self-update` exist; the offline browser app and aruaru-search use are not implemented or not verified.
- 配布(予定): open-easy-web 上で動くオフラインブラウザーアプリ。入手先は https://easy-web.tokyo/pl2pl/ と /pl2pl/demo/(末尾の / が必要)と GitHub。未修正: latest の pl2pl-Setup-*.exe リンクが 404。 / Distributed from those pages; the latest pl2pl-Setup links are broken.

## pl2pl の配布と利用 (2026-12-29 追記) / pl2pl distribution and use
**日本語(予定)**: pl2pl は open-easy-web の上で動く、基本オフラインのブラウザーアプリ。入手は https://easy-web.tokyo/pl2pl/ 、https://easy-web.tokyo/pl2pl/demo/ 、GitHub の紹介ページから。インストール後は https://easy-web.tokyo/pl2pl にアクセスして使える。各利用者は open-easy-web で、好きなドメイン・IP アドレス・無料ドメインのどれかで自分の運用もできる。現状: ダウンロードページはある(v0.2.4)。open-easy-web 上での pl2pl の動作とドメイン設定は未確認。`/pl2pl/demo`(末尾の / なし)は別の画面へ転送される(ows-static の転送が前置きを落とすため)。
**English (planned)**: pl2pl is a mostly offline browser app running on open-easy-web. Get it from https://easy-web.tokyo/pl2pl/, https://easy-web.tokyo/pl2pl/demo/ or the GitHub page; after installing, use it through https://easy-web.tokyo/pl2pl. Users may also run their own with a domain, IP address or free domain via open-easy-web. Now: the download page exists (v0.2.4); running pl2pl under open-easy-web and its domain setup are not verified; `/pl2pl/demo` without the trailing slash redirects elsewhere (ows-static drops the prefix).

## pl2pl の配布と利用 (2026-12-29 追記) / Distribution and use
**日本語(予定)**: pl2pl は open-easy-web 上で動く、基本オフラインのブラウザーアプリ。入手元は https://easy-web.tokyo/pl2pl/ 、デモは https://easy-web.tokyo/pl2pl/demo 、GitHub の紹介ページ。インストール後は利用者の環境の `/pl2pl` で使う。利用者は open-easy-web で独自ドメイン、IP アドレス、無料ドメインのどれかを選ぶ。Cloudflare もおすすめの選択肢にする(注意: Cloudflare に無料ドメインはない。固定の公開には Cloudflare DNS 上のドメインが必要で、無料の trycloudflare.com は起動のたびに変わる試験用)。外部に公開するときはログインを必須にする。現状: open-easy-web の対応は DuckDNS で、Cloudflare は未実装。/pl2pl/demo は /demo/ (open-easy-web の画面) に移るため要修正。
**English (planned)**: pl2pl runs on open-easy-web as a mostly offline browser app. Get it from https://easy-web.tokyo/pl2pl/ (demo /pl2pl/demo) or the GitHub page; after installing, use it at `/pl2pl` on your own host. Choose your own domain, an IP address or a free domain; offer Cloudflare too (Cloudflare gives no free domains; a stable public name needs a domain on Cloudflare DNS, and free trycloudflare.com names change on each start and are for testing). Require login when exposed. Now: open-easy-web supports DuckDNS only; /pl2pl/demo redirects to /demo/ and needs fixing.

## 段取り表と開発依頼機能の設計 (2026-12-29) / Work plan and remote development design

**日本語**(設計のみ。未実装)

進め方: 同時に進めるのは1件。各件は合格条件を先に書き、自動試験が通ったら commit・push。ビルドと試験は手元の PC(VPS で Rust はビルドしない)。公開・配備・削除は了承後。

| 段階 | 内容 | 合格条件 |
|---|---|---|
| 0 未確認の確認 | 公開ページの翻訳・検索ボタンをブラウザーで確認、翻訳の品質(「こんにちは」→「Hello to」)、/pl2pl/demo の転送先、Cloudflare を実アカウントで確認、open-sec 台帳の GitHub 反映 | 各件に「確認済み/不具合」を記録 |
| 1 設計 | 下の開発依頼機能の権限・画面・失敗時の戻し方 | 利用者が了承 |
| 2 ひな形 | スマホから依頼を登録 → PC の作業役が受け取り、結果を返す(読み取りのみ) | 依頼と結果がスマホに表示される |
| 3 基本 | GitHub の作業ブランチへ自動で書き込み、試験し、差分を表示 | お知らせ欄の修正が試験に合格 |
| 4 応用 | 承認1回で main へ取り込み、VPS は自分で取得して反映。失敗時は前の版へ戻す | 反映と戻しの両方を試験 |
| 5 発展 | pl2pl 変換の自動 DEBUG、添付ファイル、Android/iOS アプリ化 | 課題ごとの自動試験 |

開発依頼機能の設計:
- 画面はまず Web 版1つ(PC・タブレット・スマホ共通、ホーム画面に追加できる形)。端末アプリは段階5。
- 流れ: スマホ/Web → aruaru-llm(VPS、依頼の受付だけ)→ PC の作業役(取りに行く方式、ビルドと試験)→ GitHub の作業ブランチ → 承認 → main → VPS が取得。
- VPS の SSH 鍵は Web に置かない。GitHub は対象リポジトリだけに限った権限のトークン。鍵とトークンは表示・記録・AI 送信をしない。
- ログインと2段階認証が必須。main への取り込み・配備・削除は毎回承認。作業ブランチへの書き込みと試験は自動。
- 未決: コードを書くモデル。今の aruaru-llm は実用的なコードを書けない。(a) PC で動く大きめのローカルモデル、(b) 利用者自身の外部 API キー、のどちらを使うか。

**English** (design only, not implemented)

One item at a time, pass condition first, commit and push once automated tests pass; build and test on the local PC (no Rust builds on the VPS); publish, deploy and delete only after approval. Stages: 0 verify open items (web demo buttons, translation quality, /pl2pl/demo redirect, Cloudflare with a real account, open-sec ledger on GitHub), 1 design, 2 prototype (phone files a request, a PC worker returns a read-only result), 3 basic (worker writes to a GitHub work branch, tests, shows the diff), 4 applied (one approval merges to main, the VPS pulls, rollback on failure), 5 advanced (pl2pl auto debug, attachments, Android/iOS apps).

Remote development: one web app first. Phone/web → aruaru-llm on the VPS (queue only) → PC worker (pulls jobs) → work branch → approval → main → VPS pulls. No VPS SSH key in the web app; repo-limited GitHub token; never show, log or send secrets to AI; login with 2FA; approval for merge, deploy and delete. Open decision: which model writes code (a larger local model on the PC, or the user's own external API key), since aruaru-llm cannot yet write useful code.

**追記 2026-12-29**: open-easy-web に Cloudflare の動的DNS(自分のドメインの A/AAAA 更新、ローカルモード)を実装済み。Tunnel は未実装。 / Cloudflare dynamic DNS for your own domain is implemented in open-easy-web local mode; Tunnel is not.

- 2026-12-30: rust2py は構文木版を併用(試料3本が rustc と一致、詳細は PORTING.md)。直せない文は TODO のまま残す。 / rust2py now also uses an AST-based converter (3 samples match rustc, see PORTING.md); unconvertible statements stay TODO.
- 2026-12-30: rust2py TODO 979。Laravel 3例の生成アプリは 500 が 0 件、FastAPI と RFastAPI の応答一致(Laravel 本体との比較は未)。
- 2026-12-30: rustc 比較で無言の誤変換3種を修正。rust2py TODO 946。
- 2026-12-30: 比較例 a〜j が rustc と一致。rust2py TODO 939。
- 2026-12-30: 大型Laravel(BookStack)対応: 変換35秒、壊れたテンプレート0、出力を安定化。/ Large Laravel app: 35 s, no broken templates, stable output.
- 2026-12-30: Blade の共通関数(trans・url・setting 等)と lang/en 翻訳に対応。BookStack のテンプレート TODO 2045→313。/ Laravel view helpers and lang/en support; template TODOs 2045 → 313.
- 2026-12-30: 知識庫(knowledge/、週1自動更新、レポートに自動添付)と rust2py の修正。/ Knowledge base and rust2py fixes.
