## Windows x64 · TEST プレビュー / Preview

**[Windows インストーラーをダウンロード / Download installer](https://github.com/aon-co-jp/pl2pl/releases/download/windows-test-20261221/pl2pl-Setup-x64.exe)**

未署名のWindows x64版です。インストール後、スタートメニューの **pl2pl TEST** を開いてください。COBOL、C、C++、Fortran、Pascal、PHP、Perl から Spring、Spring Boot、FastAPI、Axum、Poem への小規模な整数計算のコード生成を35通り検査します。命令順と異常入力の拒否を確認します。生成コードのコンパイル・実行は含みません。アプリ全体の自動移行は未対応です。

Unsigned Windows x64 preview. Open **pl2pl TEST** from the Start menu to run 35 offline code-generation checks on small integer examples. The checks cover statement order and invalid input. They do not compile or execute generated applications. Full application migration remains unsupported.

- JSON reports / 結果保存先 — `%LOCALAPPDATA%\pl2pl\TEST`
- CLI — `pl2pl test --out .\reports`
- Includes / 同梱 — `pl2pl.exe`, `cobol_to.exe`, `java_to.exe`, embedded aruaru-db storage, English and Japanese README.
- GitHub search requires Git and authenticated GitHub CLI / GitHub検索にはGitと認証済みのGitHub CLIが必要です。
- SHA-256 — `a093040d8754faa909d46daafac3e70f1fdca3ceb32bce565932a0af9e1fa7c4`
