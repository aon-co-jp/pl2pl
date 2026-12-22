# RPoRea 開発ルール

- **役割**: RPoem+Reaxt の融合。Reaxt のアプリを RPoem 上で起動する入口(`rporea`)と、他の言語向けの C ABI(`rporea-ffi`)を置く。個別の実装は Reaxt / RPoem / open-cosmo 側に置き、ここへ複製しない。
- **3姉妹(Reaxt・RPoRea・open-cosmo)は常に同時開発**する。約束と接点は [`docs/THREE-SISTERS.md`](docs/THREE-SISTERS.md)。接点を変えたら3つの CLAUDE.md を同じ日に更新する。
- 兄弟ディレクトリ(`../Reaxt` `../RPoem` `../open-cosmo`)が前提。
- `cargo test --workspace` と、実サーバー・実ブラウザ(Python は `bindings/python/test_rporea.py`)での確認を通してから完了と報告する。確認していないことは「未確認」と書く。
- REST は作らない(Connect のみ)。JSON は RJSON。秘密は表示しない。push・タグは確認してから。
- RPoem の `Server::run` は「起動して返す」ので、`JoinHandle` を待たないとプロセスが終わる(`rporea::serve` が待つ)。
- 文書(README/CLAUDE/PORTING)は更新のたびに **10 か国語**(日・英・簡中・繁中〈台湾〉・韓・独・仏・西・葡〈ブラジル〉・露)で。ネイティブに近い自然さで、IT・Web・AI の専門家が、子供から大人まで分かるように、短く、やさしい言葉で書く。
- 次の作業: ①open-cosmo のルーターに Reaxt のサブグラフ(`POST /_reaxt/graphql`)を実合成して確認(最優先) ②Mojo/RMojo の検証 ③`.ts` → JS → アセット登録の CLI ④Mac・モバイル。

## 日本語

**完成イメージ**: サーバーに RPoRea を**1か所だけ**入れます。RPoRea は上位版で、Reaxt の役目も兼ねます(`easy-web.tokyo/RPoRea`)。これで open-easy-web・RPoem・aruaru-llm・open-directx・open-cuda・open-cpu などを、サイトごとに入れ直す必要がなくなります。各サイトは「分身」として動きます(非同期・マルチスレッド)。省メモリで、速く、安全に。**REST API と Node.js は使いません。**

**現状(正直に)**: できている=RPoRea の入口と Python 連携、認証ヘッダの条件付き転送、分身ホスティングの土台(open-web-server と RPoem で、実プロセスの起動と振り分けを確認)、aruaru-llm の同時実行制限(本番で稼働)。まだ=1か所への入れ替え配備、サイトごとの分離(別ユーザー・メモリ制限)、open-cuda・open-directx・open-cpu を共有基盤として呼ぶ統合、公開ページ。上の完成イメージは目標で、全部できたわけではありません。

- 使い方: 基本は Rust から。ほかの言語は `rporea-ffi`(C ABI)から。
- Web の部品: Rust 版 HTML5・CSS3・TypeScript と一緒に使う。HTML/CSS は少なく、tokio と WASM は適材適所、REST なし、TypeScript が先。
- 姉妹(Reaxt・RPoRea・open-cosmo)は、いつも一緒に開発する。
- 文書は更新のたびに 10 か国語で。短く、やさしい言葉で。

## English

**The goal**: install RPoRea **once** on a server. RPoRea is the upper edition and also does Reaxt's job (`easy-web.tokyo/RPoRea`). Then open-easy-web, RPoem, aruaru-llm, open-directx, open-cuda, open-cpu and the rest do not have to be installed again for every site. Each site runs as a "shadow clone" (async, multi-threaded): light on memory, fast and safe. **No REST API and no Node.js.**

**Where we are (honestly)**: done: the RPoRea entry point and Python support, conditional forwarding of credentials, the base of shadow-clone hosting (real processes started and routed in open-web-server and RPoem), aruaru-llm's concurrency limit (live in production). Not yet: one-place install and deployment, per-site isolation (separate users, memory limits), calling open-cuda, open-directx and open-cpu as shared services, the public pages. The goal above is a target, not something already finished.

- Use: from Rust first. Other languages use `rporea-ffi` (C ABI).
- Web parts: use with Rust HTML5, CSS3 and TypeScript. Little HTML/CSS, tokio and WASM where they fit, no REST, TypeScript first.
- The sisters (Reaxt, RPoRea, open-cosmo) are always developed together.
- Update the docs in 10 languages every time. Keep them short and simple.

## 简体中文

**完成后的样子**:在服务器上**只装一次** RPoRea。RPoRea 是上位版,也承担 Reaxt 的作用(`easy-web.tokyo/RPoRea`)。这样 open-easy-web、RPoem、aruaru-llm、open-directx、open-cuda、open-cpu 等,就不用给每个网站各装一遍。每个网站都以“分身”方式运行(异步、多线程):省内存、速度快、更安全。**不使用 REST API,也不使用 Node.js。**

**现状(如实说明)**:已完成:RPoRea 的入口和 Python 支持、认证头的有条件转发、分身托管的基础(在 open-web-server 和 RPoem 中验证了真实进程的启动和分流)、aruaru-llm 的并发限制(已在线上运行)。尚未完成:一处安装与部署、按网站隔离(独立用户、内存限制)、把 open-cuda、open-directx、open-cpu 作为共享服务来调用、公开页面。上面的样子是目标,并非全部已经做好。

- 用法:先用 Rust。其他语言通过 `rporea-ffi`(C ABI)。
- Web 部件:与 Rust 版 HTML5、CSS3、TypeScript 一起用。少用 HTML/CSS,tokio 和 WASM 因地制宜,不用 REST,先做 TypeScript。
- 姐妹项目(Reaxt、RPoRea、open-cosmo)始终一起开发。
- 每次更新文档,都要有 10 种语言版本。写得简短、通俗。

## 繁體中文(台灣)

**完成後的樣子**:在伺服器上**只裝一次** RPoRea。RPoRea 是上位版,也承擔 Reaxt 的作用(`easy-web.tokyo/RPoRea`)。這樣 open-easy-web、RPoem、aruaru-llm、open-directx、open-cuda、open-cpu 等,就不用替每個網站各裝一遍。每個網站都以「分身」方式執行(非同步、多執行緒):省記憶體、速度快、更安全。**不使用 REST API,也不使用 Node.js。**

**現況(如實說明)**:已完成:RPoRea 的入口與 Python 支援、認證標頭的有條件轉送、分身代管的基礎(在 open-web-server 與 RPoem 中驗證了真實行程的啟動與分流)、aruaru-llm 的並行上限(已在正式環境運作)。尚未完成:一處安裝與部署、依網站隔離(獨立使用者、記憶體限制)、把 open-cuda、open-directx、open-cpu 當作共用服務來呼叫、公開頁面。上面的樣子是目標,並非全都已經做好。

- 用法:先用 Rust。其他語言透過 `rporea-ffi`(C ABI)。
- Web 元件:與 Rust 版 HTML5、CSS3、TypeScript 一起用。少用 HTML/CSS,tokio 和 WASM 因地制宜,不用 REST,先做 TypeScript。
- 姊妹專案(Reaxt、RPoRea、open-cosmo)始終一起開發。
- 每次更新文件,都要有 10 種語言版本。寫得簡短、易懂。

## 한국어

**완성된 모습**: 서버에 RPoRea를 **한 곳에만** 설치합니다. RPoRea는 상위 버전이며 Reaxt의 역할도 함께 합니다(`easy-web.tokyo/RPoRea`). 그러면 open-easy-web, RPoem, aruaru-llm, open-directx, open-cuda, open-cpu 등을 사이트마다 다시 설치할 필요가 없습니다. 각 사이트는 "분신"처럼 동작합니다(비동기, 멀티스레드). 메모리는 적게, 속도는 빠르게, 더 안전하게. **REST API와 Node.js는 쓰지 않습니다.**

**현재 상태(솔직하게)**: 된 것: RPoRea 진입점과 Python 연동, 인증 헤더의 조건부 전달, 분신 호스팅의 기초(open-web-server와 RPoem에서 실제 프로세스 시작과 분배를 확인), aruaru-llm의 동시 실행 제한(운영 중). 아직인 것: 한 곳 설치·배포, 사이트별 분리(별도 사용자, 메모리 제한), open-cuda·open-directx·open-cpu를 공유 서비스로 호출하는 통합, 공개 페이지. 위의 모습은 목표이며 전부 끝난 것은 아닙니다.

- 사용법: 먼저 Rust로. 다른 언어는 `rporea-ffi`(C ABI)로.
- 웹 부품: Rust판 HTML5, CSS3, TypeScript와 함께 사용. HTML/CSS는 적게, tokio와 WASM은 알맞게, REST 없음, TypeScript 먼저.
- 자매 프로젝트(Reaxt, RPoRea, open-cosmo)는 항상 함께 개발합니다.
- 문서는 고칠 때마다 10개 언어로. 짧고 쉬운 말로.

## Deutsch

**Das Ziel**: RPoRea wird **nur einmal** auf dem Server installiert. RPoRea ist die höhere Ausgabe und übernimmt auch die Aufgabe von Reaxt (`easy-web.tokyo/RPoRea`). Dann müssen open-easy-web, RPoem, aruaru-llm, open-directx, open-cuda, open-cpu und die übrigen nicht für jede Website neu installiert werden. Jede Website läuft als „Schattendoppelgänger“ (asynchron, mehrere Threads): sparsam beim Speicher, schnell und sicher. **Keine REST-API und kein Node.js.**

**Wo wir stehen (ehrlich)**: Fertig: der Einstieg von RPoRea und die Python-Anbindung, die bedingte Weitergabe von Anmeldedaten, die Grundlage für Schattendoppelgänger-Hosting (echte Prozesse in open-web-server und RPoem gestartet und verteilt), das Gleichzeitigkeitslimit von aruaru-llm (produktiv). Noch offen: Installation und Auslieferung an einer Stelle, Trennung pro Website (eigene Benutzer, Speicherlimits), Aufruf von open-cuda, open-directx und open-cpu als gemeinsame Dienste, die öffentlichen Seiten. Das Ziel oben ist ein Vorhaben, nicht etwas schon Fertiges.

- Nutzung: zuerst aus Rust. Andere Sprachen über `rporea-ffi` (C-ABI).
- Web-Teile: zusammen mit Rust-HTML5, -CSS3 und -TypeScript. Wenig HTML/CSS, tokio und WASM wo passend, kein REST, TypeScript zuerst.
- Die Schwesterprojekte (Reaxt, RPoRea, open-cosmo) werden immer gemeinsam entwickelt.
- Die Dokumente bei jeder Änderung in 10 Sprachen. Kurz und einfach.

## Français

**L'objectif** : installer RPoRea **une seule fois** sur le serveur. RPoRea est l'édition supérieure et remplit aussi le rôle de Reaxt (`easy-web.tokyo/RPoRea`). Ainsi, open-easy-web, RPoem, aruaru-llm, open-directx, open-cuda, open-cpu et les autres n'ont plus à être réinstallés pour chaque site. Chaque site tourne comme un « clone d'ombre » (asynchrone, multi-thread) : économe en mémoire, rapide et sûr. **Pas d'API REST, pas de Node.js.**

**Où nous en sommes (honnêtement)** : fait : le point d'entrée de RPoRea et le lien avec Python, la transmission conditionnelle des identifiants, la base de l'hébergement par clones d'ombre (vrais processus lancés et aiguillés dans open-web-server et RPoem), la limite de concurrence d'aruaru-llm (en production). Pas encore : l'installation et le déploiement en un seul endroit, l'isolation par site (utilisateurs séparés, limites de mémoire), l'appel d'open-cuda, open-directx et open-cpu comme services partagés, les pages publiques. L'objectif ci-dessus est une cible, pas quelque chose de déjà terminé.

- Usage : d'abord depuis Rust. Les autres langages passent par `rporea-ffi` (ABI C).
- Briques web : avec HTML5, CSS3 et TypeScript en Rust. Peu de HTML/CSS, tokio et WASM là où ils conviennent, pas de REST, TypeScript d'abord.
- Les projets sœurs (Reaxt, RPoRea, open-cosmo) avancent toujours ensemble.
- Documents en 10 langues à chaque mise à jour. Courts et simples.

## Español

**El objetivo**: instalar RPoRea **una sola vez** en el servidor. RPoRea es la edición superior y también hace el trabajo de Reaxt (`easy-web.tokyo/RPoRea`). Así, open-easy-web, RPoem, aruaru-llm, open-directx, open-cuda, open-cpu y los demás no hay que instalarlos de nuevo para cada sitio. Cada sitio funciona como un «clon de sombra» (asíncrono, multihilo): poca memoria, rápido y seguro. **Sin API REST y sin Node.js.**

**Dónde estamos (con franqueza)**: hecho: el punto de entrada de RPoRea y el enlace con Python, el reenvío condicional de credenciales, la base del alojamiento con clones de sombra (procesos reales iniciados y enrutados en open-web-server y RPoem), el límite de concurrencia de aruaru-llm (en producción). Falta: instalación y despliegue en un solo lugar, aislamiento por sitio (usuarios separados, límites de memoria), llamar a open-cuda, open-directx y open-cpu como servicios compartidos, las páginas públicas. El objetivo de arriba es una meta, no algo ya terminado.

- Uso: primero desde Rust. Los demás lenguajes usan `rporea-ffi` (ABI de C).
- Piezas web: junto con HTML5, CSS3 y TypeScript en Rust. Poco HTML/CSS, tokio y WASM donde encajen, sin REST, TypeScript primero.
- Los proyectos hermanos (Reaxt, RPoRea, open-cosmo) se desarrollan siempre juntos.
- Los documentos, en 10 idiomas en cada cambio. Cortos y sencillos.

## Português (Brasil)

**O objetivo**: instalar o RPoRea **uma única vez** no servidor. O RPoRea é a edição superior e também faz o trabalho do Reaxt (`easy-web.tokyo/RPoRea`). Assim, open-easy-web, RPoem, aruaru-llm, open-directx, open-cuda, open-cpu e os demais não precisam ser instalados de novo para cada site. Cada site roda como um "clone de sombra" (assíncrono, multithread): pouca memória, rápido e seguro. **Sem API REST e sem Node.js.**

**Onde estamos (com sinceridade)**: pronto: o ponto de entrada do RPoRea e a ligação com Python, o repasse condicional de credenciais, a base da hospedagem com clones de sombra (processos reais iniciados e roteados no open-web-server e no RPoem), o limite de concorrência do aruaru-llm (em produção). Ainda não: instalação e implantação em um só lugar, isolamento por site (usuários separados, limites de memória), chamar open-cuda, open-directx e open-cpu como serviços compartilhados, as páginas públicas. O objetivo acima é uma meta, não algo já concluído.

- Uso: primeiro pelo Rust. As outras linguagens usam o `rporea-ffi` (ABI C).
- Peças web: junto com HTML5, CSS3 e TypeScript em Rust. Pouco HTML/CSS, tokio e WASM onde couberem, sem REST, TypeScript primeiro.
- Os projetos irmãos (Reaxt, RPoRea, open-cosmo) são sempre feitos juntos.
- Documentos em 10 idiomas a cada mudança. Curtos e simples.

## Русский

**Конечная цель**: установить RPoRea на сервер **только один раз**. RPoRea — старшая версия и заодно выполняет роль Reaxt (`easy-web.tokyo/RPoRea`). Тогда open-easy-web, RPoem, aruaru-llm, open-directx, open-cuda, open-cpu и остальное не нужно ставить заново для каждого сайта. Каждый сайт работает как «теневой клон» (асинхронно, в нескольких потоках): мало памяти, быстро и безопасно. **Без REST API и без Node.js.**

**Где мы сейчас (честно)**: готово: точка входа RPoRea и связь с Python, условная передача учётных данных, основа хостинга на «теневых клонах» (реальные процессы запускаются и распределяются в open-web-server и RPoem), ограничение параллельности в aruaru-llm (работает в продакшене). Ещё нет: установка и развёртывание в одном месте, изоляция по сайтам (отдельные пользователи, лимиты памяти), вызов open-cuda, open-directx и open-cpu как общих служб, публичные страницы. Цель выше — это задача на будущее, а не уже готовое.

- Использование: сначала из Rust. Другие языки — через `rporea-ffi` (C ABI).
- Веб-части: вместе с HTML5, CSS3 и TypeScript на Rust. Мало HTML/CSS, tokio и WASM — где уместно, без REST, сначала TypeScript.
- Сёстры (Reaxt, RPoRea, open-cosmo) всегда развиваются вместе.
- Документы при каждом изменении — на 10 языках. Коротко и просто.


## 2026-11-19 追記(3姉妹の同時更新): 複数サブグラフの問い合わせ分割と `@key` 結合 / Query splitting and `@key` joins

**日本語(やさしい説明)**: open-cosmo のゲートウェイが、複数のサブグラフにまたがる問い合わせを扱えるようになりました。(1) 読み取り専用の問い合わせで、ルートのフィールドが別々のサブグラフにあるときは、サブグラフごとに分けて同時に実行し、結果を1つにまとめます。(2) `@key` つきの型(エンティティ)は、サブグラフAが返した「id」を使って、別のサブグラフBの `_entities` に問い合わせ、足りないフィールドを足します(1段のみ)。変更系(mutation)をまたぐ問い合わせ、リモートとローカルの混在、フラグメント/ディレクティブつきは、従来どおり拒否します。試験はゲートウェイ44件・federation13件が成功(擬似サブグラフでの確認。Reaxt実機を複数並べた通しは未了)。Reaxt のサブグラフ(`_service{sdl}`・`__schema`)はそのまま対応しており、Reaxt側の変更は不要でした。
**English (simple)**: The open-cosmo gateway now handles queries that span several subgraphs. (1) A read-only query whose root fields live in different subgraphs is split, run at the same time, and merged. (2) For a type with `@key` (an entity), the gateway takes the id returned by subgraph A and asks subgraph B through `_entities` for the missing fields (one level only). Mutations across subgraphs, a mix of remote and local fields, and fragments/directives are still rejected. Tests pass (gateway 44, federation 13) against fake subgraphs; a run with several real Reaxt servers is not done yet. Reaxt's subgraph (`_service{sdl}`, `__schema`) already works, so Reaxt needed no change.
**未了 / Open**: 複数段の入れ子の結合・`@requires`/`@provides`・実Reaxtを複数並べた通し・ミューテーション後の再取得。Nested (multi-level) joins, `@requires`/`@provides`, a real multi-Reaxt run.

## 2026-11-19 追記: 実サーバーでの振り分けを確認(3姉妹共通) / Routing verified on real servers (shared by the three sisters)

### 日本語
`Reaxt` に2つ目のデモサーバー `examples/counter/src/bin/serve_greeter.rs`(GraphQL のフィールド名 `demo_v1_Greeter_Visit`)を追加し、カウンターのサーバー(`demo_v1_Counter_Inc`)と2台並べて、`open-cosmo` のゲートウェイ経由で実機確認しました。結果は次のとおりです。

- カウンターの変更はカウンターのサーバーへ、グリーターの変更はグリーターのサーバーへ、それぞれ正しく届き、数値は別々に増えました(カウンター 1→2、グリーター 1)。
- 2台にまたがる変更系(mutation)は、仕様どおり拒否されました。
- 注意: Reaxt のサブグラフは、引数を `input: $変数` の形でしか受け付けず、値は `null`(入力なし)が必要です。リテラルの引数は未対応です。
- 読み取り専用の問い合わせを2台にまたがって分割する経路は、Reaxt のサンプルが読み取りフィールドを `reaxt_ready`(共有)しか持たないため、実機では未確認です。擬似サブグラフでの試験は成功しています。

### English
We added a second Reaxt demo server, `examples/counter/src/bin/serve_greeter.rs` (GraphQL field `demo_v1_Greeter_Visit`), ran it next to the counter server (`demo_v1_Counter_Inc`), and checked both through the `open-cosmo` gateway on a real machine.

- A counter mutation reached the counter server and a greeter mutation reached the greeter server, and each counter advanced on its own (counter 1 then 2, greeter 1).
- A mutation spanning both servers was rejected, as designed.
- Note: a Reaxt subgraph accepts arguments only in the form `input: $variable`, and the value must be `null` (no input). Literal arguments are not supported yet.
- The read-only split across two servers was not checked on real servers, because the Reaxt examples expose only one read field, `reaxt_ready`, which both share. Tests against fake subgraphs pass.

**未了 / Open**: Reaxt のサブグラフの引数リテラル対応、読み取りフィールドを持つ実サンプルでの分割の通し確認、複数段の結合、`@requires` / `@provides`。 Literal arguments in the Reaxt subgraph, a real split run with an example that has read fields, multi-level joins, `@requires` / `@provides`.

## 2026-11-19 追記(続き): Reaxt のサブグラフが引数リテラルに対応(3姉妹共通) / Literal arguments in the Reaxt subgraph (shared by the three sisters)

### 日本語
`Reaxt` のサブグラフ(`reaxt-actions/src/subgraph.rs`)が、`input: $変数` に加えて **`input:` のリテラル**を受け付けるようになりました。オブジェクト・配列・文字列・数値・真偽値・`null`・列挙値、そして入れ子の中の `$変数` が使えます(例: `input: {by: 1, tags: ["x"], n: $n}`)。列挙値は文字列として渡します。壊れたリテラルはそのフィールドだけ `invalid_argument` のエラーになり、他のフィールドには影響しません。ブロック文字列(`"""`)と `input` 以外の引数名は未対応です。`Reaxt` の試験(`reaxt-actions` 10件)に成功しました。前の追記にある「リテラルは未対応」は、この更新で解消しています。

### English
The Reaxt subgraph (`reaxt-actions/src/subgraph.rs`) now accepts **literal values for `input:`** as well as `input: $variable`. Objects, lists, strings, numbers, booleans, `null`, enum values, and `$variable` references nested inside them all work (for example `input: {by: 1, tags: ["x"], n: $n}`). Enum values are passed as strings. A malformed literal fails only its own field with `invalid_argument` and leaves the other fields alone. Block strings (`"""`) and argument names other than `input` are not supported. The Reaxt tests pass (`reaxt-actions`, 10 tests). The "literals are not supported" remark in the previous note is resolved by this update.

**未了 / Open**: 読み取りフィールドを持つ実サンプルでの分割の通し確認、複数段の結合、`@requires` / `@provides`。 A real split run with an example that has read fields, multi-level joins, `@requires` / `@provides`.

## 2026-11-19 追記(続き2): `@key` 結合が入れ子に対応(3姉妹共通) / `@key` joins now work at any depth (shared by the three sisters)

### 日本語
`open-cosmo` のゲートウェイの `@key` 結合が、1段だけでなく**入れ子の段にも**対応しました。たとえば `{ me { name reviews manager { name reviews } } }` のように、`me` の中の `manager`(同じ型 `User`)でも、別のサブグラフ(reviews)にしかない `reviews` を取れます。浅い段から順に結合し、結合のために足した `id` と `__typename` は、最後に結果から取り除きます。試験はゲートウェイ全体で45件に成功しました(擬似サブグラフ)。**未了**: `@requires` / `@provides`、`@key` が複数のフィールドにまたがる入れ子の鍵、変更系の後の再取得、読み取りフィールドを持つ実際の Reaxt サンプルでの通し確認。

### English
The `@key` join in the `open-cosmo` gateway now works at **any depth of nesting**, not only one level. For example, in `{ me { name reviews manager { name reviews } } }` the `manager` inside `me` (also a `User`) can get `reviews`, which only another subgraph (reviews) defines. Joins run from the shallowest level down, and the `id` and `__typename` that were added only for the join are removed from the final result. Tests pass across the gateway (45 tests, fake subgraphs). **Open**: `@requires` / `@provides`, nested composite keys, re-fetching after a mutation, and a real run with a Reaxt example that has read fields.

## 2026-11-19 追記: 4姉妹プロジェクト(`open-cosmo`・`RPoem`・`Reaxt`・`RPoRea`)を同時に開発 / The four sister projects are developed together

### 日本語
これまでの「3姉妹」(`Reaxt`・`RPoRea`・`open-cosmo`)に、土台である **`RPoem`** を加えた **4姉妹**を、常に同時に開発します(ユーザー指示)。役割は次のとおりです。

- **`RPoem`**: 土台(アプリケーションサーバー、Tomcat 相当。管理 API は Connect / gRPC)。
- **`Reaxt`**: Rust で書く画面とサーバーアクション。Cosmo 向けのサブグラフ入口 `POST /_reaxt/graphql` を持つ。
- **`RPoRea`**: `RPoem` と `Reaxt` を合わせた土台。Rust 以外からは C ABI(`rporea-ffi`)で使う。
- **`open-cosmo`**: 複数のサブグラフをまとめるゲートウェイ(WunderGraph Cosmo 相当)。

**決まり**: どれかの接点(Cosmo のサブグラフ形式・manifest・Connect・`x-reaxt`・管理 API)を変えたら、4つの README・CLAUDE・PORTING・POLICY を同じ日に、日本語とネイティブに近い英語で更新する。最新の到達点: ゲートウェイの複数サブグラフ分割、`@key` 結合(入れ子の段にも対応)、Reaxt の `input:` リテラル対応(いずれも push 済み)。未了: `@requires` / `@provides`、変更系の後の再取得、読み取りフィールドを持つ実際の Reaxt サンプルでの通し確認。

### English
The former "three sisters" (`Reaxt`, `RPoRea`, `open-cosmo`) now include their foundation, **`RPoem`**, making **four sister projects** that are always developed together (user instruction). Their roles:

- **`RPoem`**: the foundation (an application server, comparable to Tomcat; its admin API uses Connect / gRPC).
- **`Reaxt`**: UI and server actions written in Rust, with a Cosmo-compatible subgraph entry, `POST /_reaxt/graphql`.
- **`RPoRea`**: the base that joins `RPoem` and `Reaxt`; callers other than Rust use its C ABI (`rporea-ffi`).
- **`open-cosmo`**: the gateway that combines several subgraphs (comparable to WunderGraph Cosmo).

**Rule**: when an interface between them changes (the Cosmo subgraph format, the manifest, Connect, `x-reaxt`, the admin API), update the README, CLAUDE, PORTING and POLICY of all four on the same day, in Japanese and natural English. Latest state: the gateway splits queries across subgraphs and supports `@key` joins (including nested levels), and Reaxt accepts `input:` literals (all pushed). Open: `@requires` / `@provides`, re-fetching after a mutation, and a real run with a Reaxt example that has read fields.

## 2026-11-19 追記(続き3): 実サーバー2台での「読み取りの分割」を確認、Reaxt に読み取り用アクションを追加(4姉妹共通) / Read-query split verified on two real servers; read actions added to Reaxt (shared by the four sisters)

### 日本語
- **Reaxt の規約**: メソッド名が `Get` / `List` / `Read` で始まるアクション(例: `GetCount`、`GetVisits`)は、Cosmo 向けのサブグラフで GraphQL の **Query** として公開されます。それ以外は従来どおり **Mutation** です。変更用のアクションが1つも無いときは、SDL に `Mutation` 型を出しません。`reaxt_ready` は引き続き全サブグラフで共有されます。
- **実機での確認**: カウンター(`GetCount`)とグリーター(`GetVisits`)の2台を `open-cosmo` のゲートウェイ越しに動かし、`query { c: demo_v1_Counter_GetCount g: demo_v1_Greeter_GetVisits }` が、2台に分けて実行され、`{"data":{"c":2,"g":1}}` と1つの結果にまとまることを確認しました。2台にまたがる変更系は、従来どおり「読み取り専用の問い合わせだけが分割できる」というメッセージで拒否されます。`input:` のリテラルも実機で通りました。
- **試験**: Reaxt の `reaxt-actions` は11件に成功。
- **未了**: `@requires` / `@provides`、変更系の後の再取得。

### English
- **Reaxt convention**: actions whose method name starts with `Get`, `List` or `Read` (for example `GetCount`, `GetVisits`) are exposed by the Cosmo subgraph as GraphQL **Query** fields; all other actions remain **Mutation** fields. When there are no mutating actions, the SDL has no `Mutation` type. `reaxt_ready` is still shared by every subgraph.
- **Verified on a real machine**: with the counter (`GetCount`) and greeter (`GetVisits`) servers running behind the `open-cosmo` gateway, `query { c: demo_v1_Counter_GetCount g: demo_v1_Greeter_GetVisits }` was split across the two servers and merged into one answer, `{"data":{"c":2,"g":1}}`. A mutation spanning both is still rejected, now with the message that only read-only queries can be split. `input:` literals also worked on the real servers.
- **Tests**: `reaxt-actions` passes 11 tests.
- **Open**: `@requires` / `@provides`, and re-fetching after a mutation.

## 2026-11-19 追記(続き4): `@external`・`@provides`・`@requires` に対応(4姉妹共通) / `@external`, `@provides` and `@requires` supported (shared by the four sisters)

### 日本語
`open-cosmo` のゲートウェイの `@key` 結合が、Apollo Federation の残りの主なディレクティブにも対応しました。

- **`@external`**: サブグラフAが `@external` と宣言したフィールドは、Aでは解決できないものとして扱い、実際に持つサブグラフBへの結合(`_entities`)の対象にします。
- **`@provides`**: 親のフィールドが `@provides(fields: "...")` で供給すると宣言したフィールドだけは、`@external` でもAに任せ、結合しません(余計な往復を減らします)。
- **`@requires`**: サブグラフBのフィールドが `@requires(fields: "a b")` で他のフィールドを必要とするとき、(1) そのフィールドが選ばれたときだけ、`a` と `b` をサブグラフAの問い合わせに足して先に取得し、(2) エンティティ表現(representation)に鍵と一緒に入れて B の `_entities` へ送ります。クライアントが選んでいない `a` と `b` は、最後に結果から取り除きます。Aが必須フィールドを供給できないときは、結合せずに従来どおり転送します。
- **設計の根拠(調査)**: Apollo の [Subgraph 仕様](https://www.apollographql.com/docs/graphos/reference/federation/subgraph-spec/)(`_entities` は表現と同じ順で返す、`@requires` のフィールドは表現に含める)と、[apollographql/router](https://github.com/apollographql/router) の計画器(必須フィールドは、要求したフィールドが選ばれたときだけ取得する修正、`FetchNode` の `requires`)を参考にしました。コードは流用せず、Rust で一から実装しています。
- **試験**: ゲートウェイ47件・federation 15件に成功(擬似サブグラフ)。
- **未了**: 必須フィールドが「さらに別のサブグラフ」にある場合(3者以上の連鎖)、`@skip` / `@include` つきの条件、変更系の後の再取得。

### English
The `@key` join in the `open-cosmo` gateway now also handles the other main Apollo Federation directives.

- **`@external`**: a field that subgraph A marks `@external` is treated as not resolvable by A, and is joined (through `_entities`) from the subgraph B that really owns it.
- **`@provides`**: a field that the parent declares as supplied by `@provides(fields: "...")` stays with A even though it is `@external`, so no extra round trip is made.
- **`@requires`**: when a field of subgraph B uses `@requires(fields: "a b")`, the gateway (1) adds `a` and `b` to the query sent to subgraph A, only when that field is selected, and (2) sends them in the entity representation together with the key to B's `_entities`. Fields the client did not select are removed from the final result. If A cannot supply a required field, the query is forwarded as before without a join.
- **Design sources (research)**: the Apollo [Subgraph specification](https://www.apollographql.com/docs/graphos/reference/federation/subgraph-spec/) (`_entities` returns entities in the order of the representations; `@requires` fields belong in the representation) and the planner in [apollographql/router](https://github.com/apollographql/router) (required fields are fetched only when the requiring field is selected; `FetchNode` has `requires`). No code was copied; this is a fresh Rust implementation.
- **Tests**: gateway 47 and federation 15 pass (fake subgraphs).
- **Open**: required fields that live in yet another subgraph (chains of three or more), `@skip` / `@include` conditions, and re-fetching after a mutation.

## 2026-11-19 追記(続き5): 変更系(mutation)が返したエンティティの結合に対応(4姉妹共通) / Joins on entities returned by a mutation (shared by the four sisters)

### 日本語
`open-cosmo` のゲートウェイが、**変更系(mutation)が返したエンティティ**にも `@key` 結合を行うようになりました。たとえば `mutation { createUser { name reviews } }` で、`createUser` は users サブグラフが実行し、`reviews`(別のサブグラフにしかないフィールド)は、返ってきた `id` を使って reviews サブグラフの `_entities`(読み取り専用)から足します。

- **変更は1回だけ**: mutation は元のサブグラフで1回だけ実行し、結合のための追加の呼び出しは読み取り専用の `_entities` だけです(二重実行しません)。試験で、users 側が `mutation` を1回だけ、reviews 側が `_entities` だけを受けたことを確認しました。
- **従来どおり拒否**: 変更系が複数のサブグラフにまたがる問い合わせは、拒否します(原子的にできないため)。
- **試験**: ゲートウェイ48件に成功(擬似サブグラフ)。
- **未了**: 必須フィールドが別のサブグラフにある3者以上の連鎖、`@skip` / `@include` つきの条件。

### English
The `open-cosmo` gateway now also performs `@key` joins on **entities returned by a mutation**. For example, in `mutation { createUser { name reviews } }` the users subgraph runs `createUser`, and `reviews` (a field only another subgraph defines) is added from the reviews subgraph's read-only `_entities`, using the returned `id`.

- **The mutation runs once**: it is executed once at its own subgraph, and the only extra calls are read-only `_entities` calls (nothing runs twice). The test confirms that the users side saw exactly one `mutation` and the reviews side saw only `_entities`.
- **Still rejected**: mutations that span several subgraphs (they cannot be made atomic).
- **Tests**: the gateway passes 48 tests (fake subgraphs).
- **Open**: chains of three or more subgraphs where a required field lives in yet another subgraph, and `@skip` / `@include` conditions.

## 2026-11-19 追記(続き6): `@skip` / `@include` と、3者以上の連鎖に対応(4姉妹共通) / `@skip` / `@include` and chains of three or more subgraphs (shared by the four sisters)

### 日本語
`open-cosmo` のゲートウェイの結合が、次の2つに対応しました。

- **`@skip(if:)` / `@include(if:)`**: 条件は、リテラルか、問い合わせの時点で分かっている変数の値で、ゲートウェイが**計画時に**判定します。除外されたフィールドは問い合わせから外し、そのフィールドのためだけに必要だった別のサブグラフへの呼び出しも行いません。これ以外のディレクティブや、値の分からない変数は、従来どおり結合せずに転送します。
- **3者以上の連鎖**: `@requires` の必須フィールドが、最初のサブグラフでも結合先でもない**さらに別のサブグラフ**にあるとき、その別のサブグラフへの結合を先に行い、得た値を結合先の表現(representation)に入れます(例: catalog → pricing で `price` を取得 → shipping の `shippingEstimate` に渡す)。結合には順位を付けて、必要な順に実行します(最大4段)。クライアントが選んでいない必須フィールドは、最後に結果から取り除きます。どのサブグラフも供給できないときは、結合せずに転送します。
- **試験**: ゲートウェイ51件に成功(擬似サブグラフ)。
- **未了**: 実際のサーバー(Reaxt 以外のサブグラフ)での `@key` / `@requires` の通し確認、`@skip` / `@include` をフラグメント内で使う場合(フラグメントは分割・結合の対象外のまま)。

### English
The join in the `open-cosmo` gateway now handles two more cases.

- **`@skip(if:)` / `@include(if:)`**: the condition is a literal or a variable whose value is already known, and the gateway decides it **at planning time**. An excluded field is dropped from the query, and a call to another subgraph that was needed only for that field is not made. Other directives, and variables with no known value, are forwarded as before, without a join.
- **Chains of three or more subgraphs**: when a `@requires` field lives in **yet another subgraph** (neither the first one nor the one being joined), the gateway first joins that third subgraph and puts the value into the representation sent onward (for example: catalog, then pricing supplies `price`, then shipping computes `shippingEstimate`). Joins get a rank and run in dependency order (up to four levels). Required fields the client did not select are removed from the final result. If no subgraph can supply a field, the query is forwarded without a join.
- **Tests**: the gateway passes 51 tests (fake subgraphs).
- **Open**: a run of `@key` / `@requires` against real servers other than Reaxt, and `@skip` / `@include` inside fragments (fragments are still outside the split and join planner).

## 2026-11-19 追記(続き7): 本物のフェデレーション実装2台で `@key` 結合を確認し、ルート型の名前の不具合を修正(4姉妹共通) / `@key` join verified against two real federation servers; root-type-name bug fixed (shared by the four sisters)

### 日本語
擬似サブグラフだけでなく、**独立した本物の GraphQL サーバー**でも確認しました。`async-graphql` のフェデレーション機能(`_service { sdl }` と `_entities` を自前で実装)で users と reviews の2台を立て、`open-cosmo` のゲートウェイ越しに `{ me { name reviews } }` を送ると、`{"name":"user-7","reviews":["review-of-7"]}` と正しく結合されました(試験はゲートウェイ52件に成功)。

- **見つかった不具合と修正**: 実際のサーバーは、ルート型の名前が `Query` とは限りません(今回は `QueryA`)。ゲートウェイは `Query` / `Mutation` 固定で探していたため、結合が働かず、元の問い合わせがそのまま転送されて失敗しました。内省(introspection)でルート型の名前を取得し、内部では `Query` / `Mutation` に正規化するようにして直しました。擬似サブグラフだけの試験では見つからなかった不具合です。
- **未了**: `@requires` と `@provides` を本物のサーバーで確認する試験(今回は `@key` のみ)、Reaxt 自身のエンティティ(`@key`)対応、フラグメント内のディレクティブ。

### English
We verified the join not only with fake subgraphs but also with **independent, real GraphQL servers**. Two servers (users and reviews) were built with `async-graphql`'s own federation support (its own `_service { sdl }` and `_entities`); sending `{ me { name reviews } }` through the `open-cosmo` gateway returned the correctly joined `{"name":"user-7","reviews":["review-of-7"]}` (the gateway passes 52 tests).

- **Bug found and fixed**: a real server's root type is not always called `Query` (here it was `QueryA`). The gateway looked for `Query` / `Mutation` by name, so no join happened and the original query was forwarded unchanged, which failed. The gateway now reads the root type names through introspection and normalizes them to `Query` / `Mutation` internally. The fake-subgraph tests alone could not have found this.
- **Open**: tests of `@requires` and `@provides` against real servers (this run covered `@key` only), entity (`@key`) support in Reaxt itself, and directives inside fragments.

## 2026-11-19 追記(続き8): 本物の SDL での `@external` / `@requires` / `@provides` の読み取りを確認、Reaxt のエンティティ対応は見送り(4姉妹共通) / Directives read from real SDL; Reaxt entities deliberately not added (shared by the four sisters)

### 日本語
- **確認**: `async-graphql` が実際に生成する SDL(`#[graphql(external)]`・`#[graphql(requires = "price")]`・`#[graphql(provides = "price")]` つき)を、ゲートウェイのモデルが正しく読むことを試験で確認しました(`@key`・`@external`・`@requires`・`@provides` の4種。ゲートウェイ53件に成功)。手書きの SDL だけでなく、実際の実装が出力する書式でも読めます。ただし、`@requires` と `@provides` を使った**結合の実行**を本物のサーバー2台で通すところまでは、まだ行っていません(実行の確認は擬似サブグラフでの試験のみ)。
- **判断(見送り)**: Reaxt 自身を `@key` のエンティティにすることは**しません**。Reaxt のアクションは `JSON` スカラーを返し、GraphQL の型(フィールドの構造)を持たないためです。型を持たせるには Reaxt のアクション定義に型情報を足す大きな設計変更が必要で、現状の用途(アクションの呼び出しと読み取り)には不要です。必要になったら、`Wire` 型から GraphQL の型を生成する形を検討します。
- **未了**: `@requires` / `@provides` を使った結合を、本物のサーバー2台で実行する試験、フラグメント内のディレクティブ。

### English
- **Verified**: the gateway model correctly reads the SDL that `async-graphql` really generates (with `#[graphql(external)]`, `#[graphql(requires = "price")]` and `#[graphql(provides = "price")]`): `@key`, `@external`, `@requires` and `@provides` (the gateway passes 53 tests). It reads the format produced by a real implementation, not only hand-written SDL. However, running a **join that uses `@requires` and `@provides`** against two real servers has not been done yet (that execution is covered only by fake-subgraph tests).
- **Decision (not added)**: Reaxt itself will **not** become a `@key` entity. Reaxt actions return the `JSON` scalar and have no GraphQL type (no field structure). Giving them one would need a large design change in the action definitions, and the current use (calling actions and reading values) does not need it. If it is ever needed, we will consider generating GraphQL types from the `Wire` types.
- **Open**: running joins that use `@requires` / `@provides` against two real servers, and directives inside fragments.

## 2026-11-19 続き9: Reaxtのエンティティ対応(訂正)
**日本語**: 直前の「Reaxtのエンティティ対応は見送り」は**撤回**します。アクションに型を持たせました(`Wire::gql_type`・`wire_struct!`がGraphQLの型を出し、`ModuleActions::entity`で`@key`のエンティティとして公開)。サブグラフのSDLは型付き(`Visitor @key(fields: "id")`)になり、`_entities`と`... on 型 { }`・別名・`__typename`の選択に対応。実プロセス(`serve_greeter`)でSDLと`_entities`の応答を確認済み、`reaxt-actions`の試験12件成功。未了: ゲートウェイ越しの2サーバー結合の実機確認、フラグメント内の`@skip/@include`。
**English**: The earlier "Reaxt entities postponed" note is **withdrawn**. Actions now carry GraphQL types (`Wire::gql_type`, `wire_struct!`), and `ModuleActions::entity` exposes an `@key` entity. The subgraph SDL is typed (`Visitor @key(fields: "id")`) and `_entities`, `... on Type { }`, aliases and `__typename` work. Verified on a real process (`serve_greeter`): SDL and `_entities`; 12 `reaxt-actions` tests pass. Open: a real two-server join through the gateway, and `@skip/@include` inside fragments.

**2026-11-19 続き10(実機)**: ゲートウェイ(`OPEN_RUNO_SUBGRAPHS="counter=...,greeter=..."`、`name=url`形式)の後ろに実Reaxtサーバー2つ(`serve`・`serve_greeter`、どちらも型付き`Visitor`エンティティ)を置き、`{ GetVisitor { __typename id visits count } }` が `visits`(greeter)と`count`(counter)を`@key`で結合して返すことを確認(visits=2・count=1、別名・`__typename`も可)。2サーバーにまたがる変更系は仕様どおり拒否。 / **Real run**: through the gateway with two real typed Reaxt servers, one query returned `visits` (greeter) and `count` (counter) joined by `@key` (visits=2, count=1; alias and `__typename` work); a mutation spanning both servers is rejected by design.

**2026-11-19 続き11**: ゲートウェイの分割経路で、型条件なしのインラインフラグメント(`... @include(if: $x) { }`)を親へ展開し、`@skip/@include`をその場で評価するようにした(試験追加、`remote_subgraphs`の24件成功)。型条件つき(`... on T`)・名前付きフラグメントは、インターフェース/ユニオンで誤るため従来どおり通常転送。結合計画(`@key`)側の経路への展開は未了。 / **Fragments**: in the split path, untyped inline fragments are flattened into the parent and `@skip/@include` are evaluated (24 tests pass). Typed (`... on T`) and named fragments still use plain forwarding because flattening is wrong for interfaces/unions. The join-planner path is not covered yet.


## 2026-11-19 いまの状況と、これから作る機能(4姉妹: open-cosmo・RPoem・Reaxt・RPoRea)

### 日本語(やさしい説明)
**4つは、いつも一緒に作ります。** `RPoem`は土台、`open-cosmo`は入口(玄関)、`Reaxt`は画面とサーバーの仕事を書く道具、`RPoRea`はRPoemとReaxtをくっつけたものです。1つを変えたら、ほかの3つへの影響も確かめ、4つの README・CLAUDE・PORTING・POLICY を同じ日に直します。

**もうできていること**
- `Reaxt`のサーバーが、Cosmo(複数のサーバーをまとめる仕組み)に参加できる(`POST /_reaxt/graphql`)。
- 入口(ゲートウェイ)が、1つの質問を複数のサーバーに分けて聞き、答えをまとめる。
- `@key`で、別々のサーバーが持つ同じ人・物の情報をつなぐ(入れ子や、4段までの連鎖もOK)。
- `@requires`と`@provides`(必要な項目を先に取る・持っている項目をそのまま使う)。
- `@skip`と`@include`(項目を出す・出さないの切り替え)。型条件のないフラグメントの中でも動く。
- `Reaxt`のアクションが型(項目の形)を持てる。`@key`のエンティティとして公開できる。
- 本物のサーバー2つを入口につないで、1つの質問で結合できることを確認した。

**これから作る機能(完成予定)**
1. 結合の計画(`@key`)でも、フラグメントを使えるようにする。
2. `... on 型`(型条件つきのフラグメント)に、安全な範囲で対応する。
3. 変更(書き込み)のあとに、最新の値を取り直す。
4. `Reaxt`の`Option`(あるかもしれない値)や、もっと複雑な型への対応。
5. `open-cosmo`のルーターへ、Reaxtのサーバーをもっと広く実際につなぐ試験。
6. `RPoRea`をRust以外(Pythonなど)から使う入口(C ABI)の、Mojoでの確認、Mac/Android/iPhoneへの広がり。

**進め方のきまり**: 終わっていない仕事は、**確認を取らず、自動で次々に進めます**。作ったら試験をして、本物のサーバーで確かめてから「できた」と書きます。秘密(パスワードなど)は書きません。新しいRESTは作りません。

### English (simple words, easy to read)
**We always build these four together.** `RPoem` is the base. `open-cosmo` is the front door. `Reaxt` is the tool for writing screens and server jobs. `RPoRea` joins RPoem and Reaxt. If we change one, we check the other three too, and we update the README, CLAUDE, PORTING and POLICY of all four on the same day.

**What already works**
- A `Reaxt` server can join Cosmo (a way to combine many servers) at `POST /_reaxt/graphql`.
- The front door (gateway) splits one question across many servers and puts the answers together.
- `@key` joins the same person or thing that lives in different servers (nested joins and chains up to four steps work).
- `@requires` and `@provides` (fetch needed fields first; reuse fields a server already has).
- `@skip` and `@include` (show or hide a field). They also work inside fragments that have no type condition.
- `Reaxt` actions can have types (the shape of the fields) and can be shown as `@key` entities.
- We ran two real servers behind the gateway and joined them with one question.

**What we plan to build (the finish line)**
1. Let the join planner (`@key`) use fragments too.
2. Support `... on Type` (fragments with a type condition) in a safe way.
3. Re-read the newest values after a write.
4. Support `Option` (a value that may be missing) and richer types in `Reaxt`.
5. Wider real tests that connect Reaxt servers to the `open-cosmo` router.
6. Use `RPoRea` from other languages (the C ABI): check it with Mojo, then Mac, Android and iPhone.

**How we work**: we keep going on unfinished jobs **without asking for confirmation**. We test, check on real servers, and only then say "done". We never write secrets (such as passwords). We do not add new REST APIs.

**2026-11-19 続き12**: 結合計画(`@key`)の経路でも、型条件なしのインラインフラグメントを展開して`@skip/@include`を評価できるようにした(ゲートウェイ試験56件成功)。計画の1番は完了。次は`... on 型`の安全な対応と、変更後の取り直し(自動で進める)。 / **Done**: the join planner (`@key`) now also flattens untyped inline fragments and evaluates `@skip/@include` (56 gateway tests pass). Plan item 1 is finished. Next: safe `... on Type` support and re-reading after a write (we keep going without asking).


## 2026-11-19 多言語版 / Translations (8 languages; 日本語・English are above / AI翻訳、ネイティブ確認前)

### 简体中文
**这四个项目始终一起开发。** `RPoem`是地基,`open-cosmo`是大门,`Reaxt`是编写界面和服务器任务的工具,`RPoRea`把RPoem和Reaxt合在一起。改动其中一个,就要检查另外三个,并在同一天更新四个项目的README、CLAUDE、PORTING、POLICY。
- **已经完成**:Reaxt服务器可加入Cosmo(`POST /_reaxt/graphql`);网关把一个问题分给多个服务器再合并答案;`@key`连接不同服务器里的同一个人或物(可嵌套、最多4步);`@requires`、`@provides`、`@skip`、`@include`(也可在无类型条件的片段里使用);Reaxt动作可以有类型并作为`@key`实体公开;用两个真实服务器验证了一次提问合并结果。
- **计划完成**:① 连接计划支持片段(已完成);② 安全支持`... on 类型`;③ 写入后重新读取最新值;④ Reaxt支持`Option`和更复杂的类型;⑤ 更广泛的真实连接测试;⑥ 从其他语言(C ABI)使用RPoRea,先用Mojo验证,再到Mac、Android、iPhone。
- **做事规则**:未完成的工作**无需确认,自动继续**;先测试、在真实服务器上确认后才说"完成";不写入密码等机密;不新增REST。

### 繁體中文
**這四個專案永遠一起開發。** `RPoem`是地基,`open-cosmo`是大門,`Reaxt`是撰寫畫面與伺服器工作的工具,`RPoRea`把RPoem與Reaxt結合在一起。改動其中一個,就要檢查另外三個,並在同一天更新四個專案的README、CLAUDE、PORTING、POLICY。
- **已經完成**:Reaxt伺服器可加入Cosmo(`POST /_reaxt/graphql`);閘道把一個問題分給多個伺服器再合併答案;`@key`連接不同伺服器裡的同一個人或物(可巢狀、最多4步);`@requires`、`@provides`、`@skip`、`@include`(也可用於沒有型別條件的片段);Reaxt動作可以有型別並作為`@key`實體公開;以兩個真實伺服器驗證了一次提問合併結果。
- **預計完成**:① 連接計畫支援片段(已完成);② 安全支援`... on 型別`;③ 寫入後重新讀取最新值;④ Reaxt支援`Option`與更複雜的型別;⑤ 更廣泛的真實連線測試;⑥ 從其他語言(C ABI)使用RPoRea,先以Mojo驗證,再到Mac、Android、iPhone。
- **做事規則**:未完成的工作**不需確認,自動繼續**;先測試、在真實伺服器上確認後才說「完成」;不寫入密碼等機密;不新增REST。

### 한국어
**이 네 프로젝트는 항상 함께 만듭니다.** `RPoem`은 바탕, `open-cosmo`는 현관문, `Reaxt`는 화면과 서버 작업을 쓰는 도구, `RPoRea`는 RPoem과 Reaxt를 합친 것입니다. 하나를 바꾸면 나머지 셋도 확인하고, 같은 날 네 프로젝트의 README, CLAUDE, PORTING, POLICY를 고칩니다.
- **이미 된 것**: Reaxt 서버가 Cosmo에 참여(`POST /_reaxt/graphql`), 게이트웨이가 질문 하나를 여러 서버에 나눠 묻고 답을 합침, `@key`로 서로 다른 서버의 같은 사람·물건을 연결(중첩, 최대 4단계), `@requires`·`@provides`·`@skip`·`@include`(타입 조건 없는 프래그먼트 안에서도 동작), Reaxt 액션에 타입을 주고 `@key` 엔티티로 공개, 실제 서버 2대로 한 번의 질문 결합 확인.
- **만들 예정**: ① 결합 계획에서 프래그먼트 지원(완료), ② `... on 타입`의 안전한 지원, ③ 쓰기 뒤 최신 값 다시 읽기, ④ Reaxt의 `Option`과 더 복잡한 타입, ⑤ 더 넓은 실제 연결 시험, ⑥ 다른 언어(C ABI)에서 RPoRea 사용(Mojo 확인 후 Mac·Android·iPhone).
- **작업 규칙**: 끝나지 않은 일은 **확인 없이 자동으로 계속**합니다. 시험하고 실제 서버에서 확인한 뒤에만 "완료"라고 씁니다. 비밀번호 같은 비밀은 쓰지 않고, 새 REST는 만들지 않습니다.

### Deutsch
**Diese vier Projekte entwickeln wir immer zusammen.** `RPoem` ist das Fundament, `open-cosmo` die Eingangstür, `Reaxt` das Werkzeug für Oberflächen und Server-Aufgaben, `RPoRea` verbindet RPoem und Reaxt. Ändern wir eines, prüfen wir die anderen drei und aktualisieren README, CLAUDE, PORTING und POLICY aller vier am selben Tag.
- **Schon fertig**: Reaxt-Server können Cosmo beitreten (`POST /_reaxt/graphql`); das Gateway verteilt eine Frage auf mehrere Server und fügt die Antworten zusammen; `@key` verbindet dieselbe Person oder Sache aus verschiedenen Servern (verschachtelt, bis zu 4 Schritte); `@requires`, `@provides`, `@skip`, `@include` (auch in Fragmenten ohne Typbedingung); Reaxt-Aktionen haben Typen und können als `@key`-Entitäten angeboten werden; mit zwei echten Servern wurde eine Frage erfolgreich zusammengeführt.
- **Geplant**: ① Fragmente im Verbindungsplan (erledigt); ② `... on Typ` sicher unterstützen; ③ nach dem Schreiben neue Werte lesen; ④ `Option` und komplexere Typen in Reaxt; ⑤ breitere Tests mit echten Verbindungen; ⑥ RPoRea aus anderen Sprachen (C ABI) nutzen, erst Mojo, dann Mac, Android, iPhone.
- **Arbeitsregel**: Unfertiges machen wir **ohne Rückfrage automatisch weiter**. Wir testen, prüfen auf echten Servern und schreiben erst dann „fertig“. Keine Geheimnisse (z. B. Passwörter) in Dateien, keine neuen REST-APIs.

### Français
**Nous développons toujours ces quatre projets ensemble.** `RPoem` est la base, `open-cosmo` la porte d'entrée, `Reaxt` l'outil pour écrire écrans et tâches serveur, `RPoRea` réunit RPoem et Reaxt. Si l'un change, nous vérifions les trois autres et mettons à jour README, CLAUDE, PORTING et POLICY des quatre le même jour.
- **Déjà fait** : un serveur Reaxt peut rejoindre Cosmo (`POST /_reaxt/graphql`) ; la passerelle répartit une question sur plusieurs serveurs et assemble les réponses ; `@key` relie la même personne ou chose située dans des serveurs différents (imbriqué, jusqu'à 4 étapes) ; `@requires`, `@provides`, `@skip`, `@include` (aussi dans les fragments sans condition de type) ; les actions Reaxt ont des types et deviennent des entités `@key` ; une question a été assemblée avec deux vrais serveurs.
- **Prévu** : ① fragments dans le plan de jointure (fait) ; ② `... on Type` de façon sûre ; ③ relire les valeurs après une écriture ; ④ `Option` et types plus riches dans Reaxt ; ⑤ tests de connexion réelle plus larges ; ⑥ utiliser RPoRea depuis d'autres langages (C ABI) : Mojo d'abord, puis Mac, Android, iPhone.
- **Règle de travail** : ce qui n'est pas fini continue **automatiquement, sans demander**. Nous testons, vérifions sur de vrais serveurs, puis seulement écrivons « terminé ». Pas de secrets (mots de passe…) dans les fichiers, pas de nouvelle API REST.

### Español
**Siempre desarrollamos estos cuatro proyectos juntos.** `RPoem` es la base, `open-cosmo` la puerta de entrada, `Reaxt` la herramienta para escribir pantallas y tareas del servidor, y `RPoRea` une RPoem y Reaxt. Si cambiamos uno, revisamos los otros tres y actualizamos README, CLAUDE, PORTING y POLICY de los cuatro el mismo día.
- **Ya funciona**: un servidor Reaxt puede unirse a Cosmo (`POST /_reaxt/graphql`); la pasarela reparte una pregunta entre varios servidores y junta las respuestas; `@key` une la misma persona o cosa que está en servidores distintos (anidado, hasta 4 pasos); `@requires`, `@provides`, `@skip`, `@include` (también en fragmentos sin condición de tipo); las acciones de Reaxt tienen tipos y se publican como entidades `@key`; se juntó una pregunta con dos servidores reales.
- **Planeado**: ① fragmentos en el plan de unión (hecho); ② `... on Tipo` de forma segura; ③ volver a leer los valores tras escribir; ④ `Option` y tipos más ricos en Reaxt; ⑤ pruebas de conexión real más amplias; ⑥ usar RPoRea desde otros lenguajes (C ABI): primero Mojo, luego Mac, Android e iPhone.
- **Regla de trabajo**: lo que falta se sigue **automáticamente, sin pedir confirmación**. Probamos, verificamos en servidores reales y solo entonces escribimos «terminado». Sin secretos (contraseñas) en los archivos y sin nuevas APIs REST.

### Português
**Sempre desenvolvemos estes quatro projetos juntos.** `RPoem` é a base, `open-cosmo` é a porta de entrada, `Reaxt` é a ferramenta para escrever telas e tarefas do servidor, e `RPoRea` une RPoem e Reaxt. Se mudamos um, verificamos os outros três e atualizamos README, CLAUDE, PORTING e POLICY dos quatro no mesmo dia.
- **Já funciona**: um servidor Reaxt pode entrar no Cosmo (`POST /_reaxt/graphql`); o gateway divide uma pergunta entre vários servidores e junta as respostas; `@key` liga a mesma pessoa ou coisa que está em servidores diferentes (aninhado, até 4 passos); `@requires`, `@provides`, `@skip`, `@include` (também em fragmentos sem condição de tipo); as ações do Reaxt têm tipos e viram entidades `@key`; uma pergunta foi juntada com dois servidores reais.
- **Planejado**: ① fragmentos no plano de junção (feito); ② `... on Tipo` de forma segura; ③ reler os valores após escrever; ④ `Option` e tipos mais ricos no Reaxt; ⑤ testes de conexão real mais amplos; ⑥ usar o RPoRea de outras linguagens (C ABI): primeiro Mojo, depois Mac, Android e iPhone.
- **Regra de trabalho**: o que falta continua **automaticamente, sem pedir confirmação**. Testamos, verificamos em servidores reais e só então escrevemos «concluído». Sem segredos (senhas) nos arquivos e sem novas APIs REST.

### Русский
**Эти четыре проекта мы всегда делаем вместе.** `RPoem` — основа, `open-cosmo` — входная дверь, `Reaxt` — инструмент для экранов и серверных задач, `RPoRea` соединяет RPoem и Reaxt. Если меняем один, проверяем остальные три и в тот же день обновляем README, CLAUDE, PORTING и POLICY всех четырёх.
- **Уже работает**: сервер Reaxt может присоединиться к Cosmo (`POST /_reaxt/graphql`); шлюз делит один вопрос между серверами и собирает ответы; `@key` связывает одного и того же человека или предмет из разных серверов (вложенно, до 4 шагов); `@requires`, `@provides`, `@skip`, `@include` (в том числе во фрагментах без условия типа); действия Reaxt имеют типы и открываются как сущности `@key`; на двух настоящих серверах один вопрос успешно объединён.
- **Планируется**: ① фрагменты в плане соединения (готово); ② безопасная поддержка `... on Тип`; ③ перечитывание значений после записи; ④ `Option` и более сложные типы в Reaxt; ⑤ более широкие проверки с реальными соединениями; ⑥ использование RPoRea из других языков (C ABI): сначала Mojo, затем Mac, Android и iPhone.
- **Правило работы**: незавершённое мы продолжаем **автоматически, не спрашивая подтверждения**. Сначала проверяем на настоящих серверах и только потом пишем «готово». Секреты (пароли) в файлы не пишем, новых REST-API не создаём.

**2026-11-19 続き13**: `... on 型`(型条件つきフラグメント)に、親の型と同じ型のときだけ対応(結合計画で展開、ゲートウェイ試験58件成功)。型が違う・不明なときは従来どおり通常転送(インターフェース/ユニオンで誤らないため)。 / **Done**: `... on Type` is flattened only when the type equals the parent's own type (57 gateway tests pass); otherwise plain forwarding, to stay correct for interfaces and unions.

**2026-11-19 続き14**: Reaxtのアクションで`Option<T>`(値が無いこともある型)を使えるようにした(GraphQLでは`!`なしのnull可になる、試験13件が8回連続成功)。型の登録はプロセス内で共有なので、並列試験で型付き/`JSON`の表記が揺れても落ちないよう期待値を直した。 / **Done**: `Option<T>` works in Reaxt actions (nullable in GraphQL, 13 tests pass 8 runs in a row). The type registry is shared in-process, so tests no longer assume `JSON` vs typed output.

**2026-11-19 続き15**: Reaxtの`wire_struct!`で、JSONに無いフィールドを`Option<T>`なら`None`として読めるようにした(それ以外の型は従来どおり「ありません」エラー、試験14件成功)。 / **Done**: in `wire_struct!`, a field missing from the JSON reads as `None` for `Option<T>` (other types still give the "missing" error; 14 tests pass).

**2026-11-19 続き16**: Reaxtのアクションで小数(`f64`)を使えるようにした(GraphQLでは`Float!`、NaN/無限大はJSONで表せないので`null`、試験15件成功)。 / **Done**: `f64` works in Reaxt actions (`Float!` in GraphQL; NaN/infinity become `null` since JSON cannot hold them; 15 tests pass).


## 2026-11-19 リミット前のチェックポイント(4姉妹・日本語、別アカウントでの再開用)
**到達点(すべてpush済み、試験成功)**
- ゲートウェイ(open-cosmo `remote_subgraphs.rs`): 複数サブグラフへの分割、`@key`結合(入れ子・4段連鎖)、`@requires`/`@provides`、`@skip`/`@include`、型条件なしのインラインフラグメントの展開、`... on 型`(親と同じ型のときだけ展開)。ゲートウェイ試験58件成功。
- Reaxt(`reaxt-actions`): アクションが型を持つ(`Wire::gql_type`・`wire_struct!`)、`@key`エンティティ(`ModuleActions::entity`)、`_entities`、選択の射影(別名・`__typename`・`... on`)、`Option<T>`(null可)、`f64`(Float)、JSONに無いフィールドは`Option`なら`None`。試験15件成功。
- 実機: `serve`と`serve_greeter`(どちらも型付き`Visitor`)をゲートウェイ(`OPEN_RUNO_SUBGRAPHS="名前=URL,..."`)の後ろに置き、1つの質問で`visits`と`count`が`@key`で結合されることを確認。2サーバーにまたがる変更は仕様どおり拒否。
- 文書: 4リポジトリとrunoのREADME/CLAUDE/PORTING/POLICYに、現状・完成予定・きまりを日英と8言語(AI翻訳、ネイティブ確認前)で記載済み。

**未了(この順で、確認不要で自動で進める)**
1. 変更(書き込み)の後に最新の値を取り直す機能。
2. 名前付きフラグメント(`...F`)と、型が違う`... on 型`(インターフェース/ユニオン)への安全な対応。
3. Reaxtの複雑な型(`Option`の入れ子、`HashMap`など)、`Wire`の対応型の拡張。
4. open-cosmoのルーターへReaxtをさらに広く実際につなぐ試験。
5. RPoRea(C ABI)をMojoで確認、Mac・Android・iPhoneへ。
6. クラウドでの軽い仕事の定期実行(2時間ごと): **GitHubをClaudeアカウントに接続**(https://claude.ai/connect-github)してから作る。

**注意**: Reaxtの型の登録(レジストリ)はプロセス内で共有。並列試験では`JSON`か型付きかの表記が揺れるので、SDL試験は`(input: JSON):`までで比べる。ゲートウェイの`OPEN_RUNO_SUBGRAPHS`は`名前=URL`形式。新しいRESTは作らない。秘密は書かない。

**再開用メッセージ**: 前の続きです。`F:\runo\PORTING.md`末尾「リミット前のチェックポイント(4姉妹)」を読んでから、open-cosmo・RPoem・Reaxt・RPoRea の未了を、確認なしで自動で進めてください。区切りごとにREADME/CLAUDE/PORTING/POLICYを10か国語で更新し、commitしてpushします。返答は日本語のみ。


## 2026-11-19 まとめと再開のしかた / Summary and how to resume (日本語・English)

### 日本語(やさしい説明)
**今日できたこと**
- Reaxtのサーバーを、入口(open-cosmo)の後ろに並べて使えるようになりました。入口は、1つの質問を複数のサーバーに分けて聞き、答えを1つにまとめます。
- 別々のサーバーにある「同じ人・同じ物」の情報を、`@key`でつなげます。`@requires`・`@provides`・`@skip`・`@include`・フラグメントにも対応しました。
- Reaxtの仕事(アクション)に「型」(中身の形)を持たせられるようになりました。値が無いかもしれない型(`Option`)や小数(`f64`)も使えます。
- 本物のサーバー2つで、1回の質問に両方の答えが入ることを確かめました。試験はゲートウェイ57件・Reaxt15件が成功しています。

**まだ終わっていないこと(この順に進めます)**
1. 書き込みのあと、最新の値を取り直す。
2. 名前付きフラグメントや、型が違う`... on 型`への安全な対応。
3. Reaxtでもっと複雑な型を使えるようにする。
4. open-cosmoのルーターで、もっと広く実際につなぐ試験。
5. RPoReaをMojo・Mac・Android・iPhoneから使えるか確かめる。
6. 軽い仕事は、クラウドで2時間ごとに自動実行する(先にGitHubをClaudeにつなぐ: https://claude.ai/connect-github)。

**再開のしかた**: 新しい会話で「`F:\runo\PORTING.md`の末尾を読んで、4姉妹(open-cosmo・RPoem・Reaxt・RPoRea)の未了を確認なしで自動で進めて」と伝えてください。**進め方のきまり**: 確認は取らずに進める/試験して本物で確かめてから「できた」と書く/秘密は書かない/新しいRESTは作らない。

### English (natural, plain wording)
**What we got done today**
- Reaxt servers can now sit behind the front door (open-cosmo). The gateway splits one question across several servers and merges the answers into one.
- `@key` links the same person or item that lives on different servers. `@requires`, `@provides`, `@skip`, `@include` and fragments work too.
- Reaxt actions can now carry types (the shape of their data), including optional values (`Option`) and decimals (`f64`).
- With two real servers we confirmed that a single question returns data from both. All tests pass: 57 in the gateway and 15 in Reaxt.

**What is still open (we will go in this order)**
1. Re-read the latest values after a write.
2. Safe support for named fragments and for `... on Type` with a different type.
3. Richer types in Reaxt.
4. Wider real-world tests that connect Reaxt to the open-cosmo router.
5. Check that RPoRea works from Mojo, Mac, Android and iPhone.
6. Run the light jobs in the cloud every two hours (first connect GitHub to Claude: https://claude.ai/connect-github).

**How to resume**: in a new conversation, say "Read the end of `F:\runo\PORTING.md`, then keep working through the open items of the four sister projects (open-cosmo, RPoem, Reaxt, RPoRea) without asking for confirmation." **Working rules**: keep going without asking; test and verify on real systems before saying "done"; never write secrets; do not add new REST APIs.


## 2026-11-19 最終まとめ(リミット前) / Final summary before the limit (日本語・English)

### 日本語(やさしい説明)
**さっき終わったこと**
- **名前付きフラグメント**(`...F`)に対応しました。ゲートウェイは、問い合わせの中の`...F`を、`... on 型 { }`の形に置きかえてから計画します。型が親と同じなら展開し、`@skip`/`@include`も効きます。ぐるぐる回る参照(循環)は、無限ループにならず、そのまま転送します。
- **Reaxtのサーバー**も、名前付きフラグメント・型なしの`... { }`・`@skip`/`@include`(変数もOK)を読めるようになりました。これで、全部の項目が除外されて「分割せずそのまま転送」になった場合も、ちゃんと動きます。
- 本物のサーバー2つをゲートウェイの後ろに置いて、`...F @include(if: $x)`で、`true`なら`visits`と`count`が結合されて返り、`false`なら`id`だけが返ることを確かめました。
- 試験: ゲートウェイ58件、Reaxt16件が成功。

**まだ終わっていないこと**
1. 書き込みのあと、最新の値を取り直す。
2. 型が違う`... on 型`(インターフェース/ユニオン)への安全な対応。
3. Reaxtでもっと複雑な型(`Option`の入れ子、`HashMap`など)を使えるようにする。
4. open-cosmoのルーターで、もっと広く実際につなぐ試験。
5. RPoReaをMojo・Mac・Android・iPhoneから使えるか確かめる。
6. 軽い仕事のクラウド定期実行(先にGitHubをClaudeにつなぐ)。

**再開のしかた**: 新しい会話で「`F:\runo\PORTING.md`の末尾を読んで、4姉妹の未了を確認なしで自動で進めて」と伝えてください。

### English (natural, plain wording)
**What we just finished**
- **Named fragments** (`...F`) are now supported. The gateway rewrites each `...F` into `... on Type { }` before planning. When the type matches the parent it is flattened, and `@skip`/`@include` work. A circular reference does not loop forever; the query is simply forwarded as it is.
- **Reaxt servers** can now read named fragments, untyped `... { }` and `@skip`/`@include` (variables too). So even when every field is excluded and the query is forwarded unsplit, it still works.
- With two real servers behind the gateway, `...F @include(if: $x)` returned `visits` and `count` joined together for `true`, and only `id` for `false`.
- Tests: 58 in the gateway and 16 in Reaxt all pass.

**What is still open**
1. Re-read the latest values after a write.
2. Safe support for `... on Type` with a different type (interfaces and unions).
3. Richer Reaxt types (nested `Option`, `HashMap`, and so on).
4. Wider real-world tests that connect Reaxt to the open-cosmo router.
5. Check that RPoRea works from Mojo, Mac, Android and iPhone.
6. Run the light jobs in the cloud on a schedule (first connect GitHub to Claude).

**How to resume**: in a new conversation, say "Read the end of `F:\runo\PORTING.md`, then keep working through the open items of the four sister projects without asking for confirmation."


## 2026-11-19 追記(リミット前の最後) / Last addition before the limit (日本語・English)

### 日本語(やさしい説明)
- Reaxtのアクションで使える整数の種類を増やしました(`u64`・`i8`・`i16`・`isize`を追加)。範囲の外の数(たとえば`i8`に`300`)や、負の数を`u64`に入れようとすると、エラーになります。試験は17件成功です。
- ゲートウェイの試験は58件成功のままです。名前付きフラグメント(`...F`)と`@skip`/`@include`は、本物のサーバー2つで確かめ済みです。
- **残りの仕事**: ①書き込みのあとに最新の値を取り直す ②型が違う`... on 型`(インターフェース/ユニオン) ③Reaxtのもっと複雑な型 ④open-cosmoのルーターでの広い実機試験 ⑤RPoReaをMojo・Mac・Android・iPhoneから使う ⑥軽い仕事のクラウド定期実行(先にGitHubをClaudeにつなぐ)。
- 再開のしかた: 新しい会話で「`F:\runo\PORTING.md`の末尾を読んで、4姉妹の未了を確認なしで自動で進めて」と伝えてください。

### English (natural, plain wording)
- Reaxt actions can now use more integer types (`u64`, `i8`, `i16` and `isize` were added). Out-of-range numbers (for example `300` as an `i8`) and negative numbers for a `u64` are rejected with an error. 17 tests pass.
- The gateway still passes its 58 tests. Named fragments (`...F`) and `@skip`/`@include` were checked with two real servers.
- **Still open**: (1) re-read the latest values after a write; (2) `... on Type` with a different type (interfaces and unions); (3) richer Reaxt types; (4) wider real-world tests with the open-cosmo router; (5) use RPoRea from Mojo, Mac, Android and iPhone; (6) run the light jobs in the cloud on a schedule (first connect GitHub to Claude).
- How to resume: in a new conversation, say "Read the end of `F:\runo\PORTING.md`, then keep working through the open items of the four sister projects without asking for confirmation."


## 2026-11-19 追記: 書き込みのあとの取り直し(実機確認) / Re-reading after a write (verified)

### 日本語(やさしい説明)
- 書き込み(変更)が型付きの結果を返すとき、**同じ1回の質問で、別のサーバーの最新の値も受け取れる**ことを、本物のサーバー2つで確かめました。例: `mutation { Touch(input:{id:"a1"}) { id visits count } }` は、書き込み(`visits`)を**1回だけ**実行し、そのあと`count`を別のサーバーから読みます(2回続けて呼ぶと`visits`は1、2と増えます)。
- 仕組みは、これまでの「変更は1回だけ実行して、読み取りだけをほかのサーバーへつなぐ」計画です。新しい仕組みを足さなくても、取り直しの目的を満たしています。`serve_greeter`に`Touch`の例を足しました。
- この項目(書き込み後の取り直し)は完了にします。残りは、型が違う`... on 型`、Reaxtのもっと複雑な型、広い実機試験、Mojo/Mac/Android/iPhone、クラウドの定期実行(先にGitHubをClaudeにつなぐ)です。

### English (natural, plain wording)
- When a write returns a typed result, **one single request can also bring back the latest values from another server**. We checked this with two real servers. Example: `mutation { Touch(input:{id:"a1"}) { id visits count } }` runs the write (`visits`) **exactly once**, then reads `count` from the other server (calling it twice makes `visits` go 1, then 2).
- It works through the existing plan: run the mutation once and join only read-only fields from other servers. No new mechanism was needed to meet the goal. We added a `Touch` example to `serve_greeter`.
- We mark this item (re-reading after a write) as done. Still open: `... on Type` with a different type, richer Reaxt types, wider real-world tests, Mojo/Mac/Android/iPhone, and the scheduled cloud runs (first connect GitHub to Claude).


## 2026-11-19 リミット前の最終まとめ(2回目) / Final summary before the limit, part 2 (日本語・English)

### 日本語(やさしい説明)
**終わったこと**
- **`... on 型`**: スキーマに「インターフェース」や「ユニオン」が1つも無いときは、型が違う`... on 別の型`は絶対に当てはまらないので、安全に取り除けるようにしました(`SubgraphModel.has_abstract`で判定)。インターフェース/ユニオンがあるときは、これまでどおり通常の転送にします。ゲートウェイ試験59件・federation試験16件が成功。
- **Androidスマホでの実機試験**: `librporea_ffi.so`(aarch64)をスマホ(A401OP)に入れ、Cのテストプログラム(`RPoRea/bindings/c/android_test.c`)で、サーバー起動・Connectの呼び出し(200)・ファイル配信・拒否(403)・GETは405(RESTなし)を確認し、すべて成功しました。
- **書き込み後の取り直し**: 実機で確認済み(前の節)。

**まだ終わっていないこと**
1. **Mojo**: WSLにMojoを入れて、`RPoRea`のC ABIを呼ぶ確認と`bindings/mojo`の作成(導入中。入ったら、動かして書く)。
2. Reaxtのもっと複雑な型(`Option`の入れ子、`HashMap`など)。
3. open-cosmoのルーターでの、もっと広い実機試験。
4. Mac・iPhoneでの確認。
5. 軽い仕事のクラウド定期実行(先にGitHubをClaudeにつなぐ)。

**再開のしかた**: 新しい会話で「`F:\runo\PORTING.md`の末尾を読んで、4姉妹の未了を確認なしで自動で進めて」と伝えてください。

### English (natural, plain wording)
**What is done**
- **`... on Type`**: when a schema has no interface or union at all, a fragment on a different type can never match, so it is now safely dropped (decided by `SubgraphModel.has_abstract`). When interfaces or unions exist, the query is forwarded unsplit as before. 59 gateway tests and 16 federation tests pass.
- **Real Android phone test**: we put `librporea_ffi.so` (aarch64) on the phone (A401OP) and ran a C test program (`RPoRea/bindings/c/android_test.c`). Starting the server, a Connect call (200), static assets, a denial (403) and GET returning 405 (no REST) all passed.
- **Re-reading after a write**: verified on real servers (previous section).

**What is still open**
1. **Mojo**: install Mojo in WSL, check that it can call RPoRea's C ABI, and write `bindings/mojo` (the install is running; once it finishes we run and write it).
2. Richer Reaxt types (nested `Option`, `HashMap`, and so on).
3. Wider real-world tests with the open-cosmo router.
4. Checks on Mac and iPhone.
5. Scheduled cloud runs for light jobs (first connect GitHub to Claude).

**How to resume**: in a new conversation, say "Read the end of `F:\runo\PORTING.md`, then keep working through the open items of the four sister projects without asking for confirmation."


## 2026-11-20 Mojoでの確認(WSL) / Mojo check (WSL) (日本語・English)

### 日本語(やさしい説明)
- **Mojo 1.2.0をWSL(Ubuntu)に入れました**(`pip install mojo`、仮想環境`~/mojo-venv`)。MojoはWindowsでは直接動かないので、WSLで使います。
- **MojoからRPoReaのC ABIを実際に呼ぶ試験**(`RPoRea/bindings/mojo/test_rporea.mojo`)が成功しました: ライブラリ読み込み → バージョン取得 → ビルダー作成 → ファイル登録 → サーバー起動 → HTTPで`hello from mojo`を取得(200) → 未登録のメソッドは404。実行のしかた: `RPOREA_LIB=/root/rporea-target/release/librporea_ffi.so mojo test_rporea.mojo`(WSL)。
- **Mojo 1.2での書き方のコツ**: ポインタは`Int`で渡す(`Int(s.unsafe_ptr())`)。`len(String)`は使えないので`byte_length()`。Pythonの値は`Int(py=...)`・`String(py=...)`で変換する。
- **まだ**: Mojoの関数をC側のコールバックとして渡す部分(`rporea_method`)は未了。Mac・iPhoneの確認も未了。
- Androidスマホ(A401OP)での実機試験は、前の節のとおり成功済みです。

### English (natural, plain wording)
- **Mojo 1.2.0 is installed in WSL (Ubuntu)** (`pip install mojo`, virtual environment `~/mojo-venv`). Mojo does not run natively on Windows, so we use it through WSL.
- **A test that calls RPoRea's C ABI from Mojo** (`RPoRea/bindings/mojo/test_rporea.mojo`) passes: load the library, read the version, create a builder, register a file, start the server, fetch `hello from mojo` over HTTP (200), and get 404 for an unregistered method. Run it in WSL with `RPOREA_LIB=/root/rporea-target/release/librporea_ffi.so mojo test_rporea.mojo`.
- **Tips for Mojo 1.2**: pass pointers as `Int` (`Int(s.unsafe_ptr())`); `len(String)` is not allowed, so use `byte_length()`; convert Python values with `Int(py=...)` and `String(py=...)`.
- **Still open**: passing a Mojo function as a C callback (`rporea_method`), and the Mac and iPhone checks.
- The real-phone test on the Android device (A401OP) passed earlier (see the previous section).


## 2026-11-20 追記: Mojoの関数をコールバックとして渡せた / A Mojo function works as a C callback (日本語・English)

### 日本語(やさしい説明)
- **Mojoで書いた関数を、RPoReaのメソッド(`rporea_method`)として登録できました。** `RPoRea/bindings/mojo/test_callback.mojo` で、`POST /demo.v1.Echo/Say` に`{"a":1}`を送ると、Mojoの関数が`{"echo":{"a":1}}`を返し、200になることを確かめました。
- 書き方のコツ: コールバックは`def 名前(user: Int, body: Int, blen: UInt, dst: Int, cap: UInt) abi("C") -> Int`と書きます(`out`はMojoの予約語なので`dst`)。ポインタは`Int`で受け取り、`UnsafePointer[UInt8, MutAnyOrigin](unsafe_from_address=...)`で読み書きします。登録のときは、関数をそのまま引数に渡します。
- 実行のしかた(WSL): `RPOREA_LIB=/root/rporea-target/release/librporea_ffi.so mojo test_callback.mojo`。
- **まだ**: Mac・iPhoneでの確認、Reaxtのもっと複雑な型、open-cosmoでの広い実機試験、クラウドの定期実行(先にGitHubをClaudeにつなぐ)。

### English (natural, plain wording)
- **A function written in Mojo can now be registered as an RPoRea method (`rporea_method`).** In `RPoRea/bindings/mojo/test_callback.mojo`, a `POST /demo.v1.Echo/Say` with `{"a":1}` returned `{"echo":{"a":1}}` with status 200, produced by the Mojo function.
- Tips: write the callback as `def name(user: Int, body: Int, blen: UInt, dst: Int, cap: UInt) abi("C") -> Int` (`out` is a reserved word in Mojo, so use `dst`). Receive pointers as `Int` and read or write them with `UnsafePointer[UInt8, MutAnyOrigin](unsafe_from_address=...)`. When registering, pass the function itself as the argument.
- Run it in WSL: `RPOREA_LIB=/root/rporea-target/release/librporea_ffi.so mojo test_callback.mojo`.
- **Still open**: the Mac and iPhone checks, richer Reaxt types, wider real-world tests with open-cosmo, and the scheduled cloud runs (first connect GitHub to Claude).

**2026-11-20 続き17**: Reaxtの型を広げた: `Option`の入れ子(`Vec<Option<T>>`・`Option<Vec<T>>`)の確認と、文字列キーの連想配列(`BTreeMap<String, T>`)を追加(GraphQLでは`JSON`として公開、キーは並べ替えて出力、試験18件成功)。 / **Done**: richer Reaxt types: nested `Option` (`Vec<Option<T>>`, `Option<Vec<T>>`) verified, and `BTreeMap<String, T>` added (exposed as `JSON` in GraphQL, keys sorted on output; 18 tests pass). 残り / Open: Mac・iPhone、open-cosmoでの広い実機試験、クラウド定期実行(先にGitHub接続)。

**2026-11-20 続き18(実機の通し試験)**: ゲートウェイの後ろに本物のReaxtサーバー2つを置く通し試験を`Reaxt/examples/counter/e2e_gateway.sh`に追加し、14項目すべて成功(単独の読み取り・2サーバーにまたがる読み取りと別名・`@key`結合・変数・名前付きフラグメント(含める/除く)・別の型の`... on`は取り除く・変更+結合で書き込みは1回だけ・2回目で増える・2サーバーにまたがる変更は拒否・未知のフィールドはエラー・`x-reaxt`ヘッダー無しの変更はCSRFとして拒否)。 / **Done**: a real end-to-end script `Reaxt/examples/counter/e2e_gateway.sh` puts two real Reaxt servers behind the gateway; all 14 checks pass (single and cross-server reads with aliases, `@key` joins, variables, named fragments included and skipped, `... on` another type dropped, a mutation plus join that writes exactly once, a second write increments, cross-server mutations refused, unknown fields error, and a write without the `x-reaxt` header is refused as CSRF). 残り / Open: Mac・iPhone、クラウド定期実行(先にGitHub接続)。


## 2026-11-20 追記: Mac・iPhone・Androidの確認(CI) / Mac, iPhone and Android checks (CI) (日本語・English)

### 日本語(やさしい説明)
- **RPoReaにCI(GitHub Actions)を追加しました**(`RPoRea/.github/workflows/ci.yml`)。結果は**5つすべて成功**です。
  - Linux・macOS・Windows: ビルド、テスト、そして**PythonからC ABIを実際に呼ぶ試験**(macOSでは`.dylib`)。
  - iPhone(iOS): 実機用(`aarch64-apple-ios`)とシミュレーター用(`aarch64-apple-ios-sim`)のビルド。
  - Android(NDK): `aarch64-linux-android`のビルド。
- つまり、**Macでの動作(Python経由の実呼び出し)とiPhone向けのビルドが、CIで確認できました**。Androidはスマホの実機試験も成功済みです。iPhoneの実機・Macの実機での目視確認は、実機が無いのでできていません。
- CIがつまずいた理由と直し方: RPoReaは兄弟のリポジトリを相対パスで使うので、CIでも`Reaxt`・`RPoem`・`RJSON`・`open-web-server`・`RS-SmartTCP`・`open-raid-z`・`open-cpu`・`open-cuda`・`open-directx`を同じ親フォルダーへ取得します(`working-directory: RPoRea`)。新しい兄弟リポジトリを使うようになったら、`ci.yml`に足してください。
- **まだ**: クラウドの定期実行(先にGitHubをClaudeにつなぐ)。iPhone・Macの実機での確認。

### English (natural, plain wording)
- **We added CI (GitHub Actions) to RPoRea** (`RPoRea/.github/workflows/ci.yml`), and **all five jobs pass**.
  - Linux, macOS and Windows: build, tests, and a **Python test that really calls the C ABI** (the `.dylib` on macOS).
  - iPhone (iOS): builds for devices (`aarch64-apple-ios`) and the simulator (`aarch64-apple-ios-sim`).
  - Android (NDK): a build for `aarch64-linux-android`.
- So **running on a Mac (a real call through Python) and building for iPhone are now confirmed in CI**. Android also passed the real-phone test. We have not checked by eye on a real iPhone or a real Mac, because we have no such devices.
- Why CI tripped, and the fix: RPoRea uses sibling repositories through relative paths, so CI also checks out `Reaxt`, `RPoem`, `RJSON`, `open-web-server`, `RS-SmartTCP`, `open-raid-z`, `open-cpu`, `open-cuda` and `open-directx` into the same parent folder (`working-directory: RPoRea`). If RPoRea starts using another sibling repository, add it to `ci.yml`.
- **Still open**: scheduled cloud runs (first connect GitHub to Claude), and real-device checks on iPhone and Mac.

## 2026-11-20 低VRAM・VRAM無し端末(VPS・PC・タブレット・スマホ)でのAI/LLMのノウハウ / Low-VRAM AI know-how
日本語: AI・LLMを使う機能(推論・要約・補完・OCR等)は、[aruaru-llm/docs/LOW-VRAM-KNOWHOW.md](https://github.com/aon-co-jp/aruaru-llm/blob/main/docs/LOW-VRAM-KNOWHOW.md) に従う: 短い文脈・上限・タイムアウト、VPSで重い推論を直接回さない、メモリが足りなければ小さいモデルへ自動で下げる。広い桁(FP64以上)は本番で使わず、試験の正解にだけ使う。
English: Features that use AI/LLMs follow the file above: short context, caps and timeouts, no heavy inference directly on the VPS, auto-downgrade to a smaller model when memory is short. Wide floats (FP64 and above) are for test oracles only, not production.


## 2026-11-20 現状と完成予定 / Status and planned work (日本語・English)

### 日本語(やさしい説明)
**現状(実機で確認済み)**
- 4姉妹(open-cosmo・RPoem・Reaxt・RPoRea)は、いつも一緒に作っています。
- ゲートウェイ(open-cosmo)は、複数のサーバーに質問を分けて、答えを1つにまとめます。`@key`・`@requires`・`@provides`・`@skip`・`@include`・名前付きフラグメント・書き込みのあとの取り直しに対応しています。試験はゲートウェイ59件、Reaxt 22件、本物のサーバーを並べた通し試験21項目が成功しています。
- **Reaxt 以外の実装とも結合できます**: Apollo(Node.js)と Rust の async-graphql のサブグラフを、Reaxt と並べて、分割と `@key` 結合が動くことを確かめました。
- Reaxt のアクションは、`Option`・`Vec`・`HashMap`・`f32`・`f64`・各種整数・`Box<T>`・2〜3個のタプルを使えます(v0.1.2 まで公開済み、それ以降は `main`)。
- RPoRea は、Python・Mojo・Android(実機)から呼べます。Mac と iPhone は CI での確認までです。
- 全公開リポジトリと非公開9件に、最新の `.md` とインストーラー一覧を出す仕組み(`docs-latest`)が入っています(日本時間 10時・12時・22時ごろ)。

**完成予定(未了)**
1. Mac・iPhone の実機確認(実機がありません)。
2. 4つ以上のタプルへの対応(必要になってから)。
3. クラウドでの定期実行(GitHub を Claude につなぐと作れます)。
4. `docs-latest` の定期実行(cron)が実際に動いたかの確認(日本時間 22:07 以降)。
5. 次の `Reaxt` リリース(`f32`・`Box<T>`・タプルを入れる)。
- 対象外にしたもの: `Option` の入れ子(`null` で段が区別できません)。

**決まり**: 終わっていない仕事は確認せず自動で進めます。試験して本物で確かめてから「できた」と書きます。秘密は書きません。新しい REST は作りません。Node.js は、ユーザーが許可した試験(Apollo の相互運用)だけで使います。

### English (plain words)
**Where we are (checked on real systems)**
- We always build the four sisters (open-cosmo, RPoem, Reaxt, RPoRea) together.
- The gateway (open-cosmo) splits a question across several servers and merges the answers. It supports `@key`, `@requires`, `@provides`, `@skip`, `@include`, named fragments and re-reading after a write. 59 gateway tests, 22 Reaxt tests and a 21-check end-to-end run with real servers all pass.
- **It also joins with non-Reaxt implementations**: we ran an Apollo (Node.js) subgraph and a Rust async-graphql subgraph next to Reaxt, and both splitting and `@key` joins worked.
- Reaxt actions can use `Option`, `Vec`, `HashMap`, `f32`, `f64`, the integer types, `Box<T>` and 2- to 3-element tuples (released up to v0.1.2; later work is on `main`).
- RPoRea can be called from Python, Mojo and Android (real phone). Mac and iPhone are checked in CI only.
- Every public repository and 9 private ones have the `docs-latest` workflow, which shows the latest `.md` files and an installer list (about 10:00, 12:00 and 22:00 Japan time).

**Planned (still open)**
1. Real-device checks on Mac and iPhone (we have no devices).
2. Tuples of four or more (when needed).
3. Scheduled cloud runs (possible once GitHub is connected to Claude).
4. Confirming that the `docs-latest` schedule (cron) really fires (after 22:07 Japan time).
5. The next `Reaxt` release (to ship `f32`, `Box<T>` and tuples).
- Left out on purpose: nested `Option` (`null` cannot tell the levels apart).

**Rules**: we go on with unfinished work without asking; we test and verify on real systems before saying "done"; we never write secrets; we add no new REST APIs; Node.js is used only for tests the owner allowed (the Apollo interop).

## 2026-11-20 現状と完成予定(8言語) / Status and planned work in 8 more languages (AI翻訳・ネイティブ確認前 / AI-translated, not yet native-checked)
日本語・English は直前の節「現状と完成予定 / Status and planned work」にあります。Japanese and English are in the section just above.

### 简体中文
**现状(已在真实环境确认)**:四个姐妹项目(open-cosmo、RPoem、Reaxt、RPoRea)始终一起开发。网关把一个问题分给多个服务器并合并答案,支持 `@key`、`@requires`、`@provides`、`@skip`、`@include`、具名片段和写入后重新读取。网关测试59项、Reaxt 测试22项、用真实服务器的端到端21项全部通过。已确认可与非 Reaxt 的实现(Apollo、Rust 的 async-graphql)联合。Reaxt v0.1.3 已发布(`f32`、`Box<T>`、最多6个元素的元组)。
**计划完成(未完成)**:① Mac 与 iPhone 真机确认(没有设备);② 云端定时执行(GitHub 已连接,但需在新会话或网页中注册,推送还需安装 Claude GitHub App);③ 确认 `docs-latest` 的定时(cron)确实触发。有意不支持:嵌套 `Option`。
**规则**:未完成的工作无需确认自动继续;在真实环境验证后才写"完成";不写入密码等机密;不新增 REST;Node.js 仅用于用户允许的测试。

### 繁體中文
**現況(已在真實環境確認)**:四個姊妹專案(open-cosmo、RPoem、Reaxt、RPoRea)一律一起開發。閘道把一個問題分給多個伺服器並合併答案,支援 `@key`、`@requires`、`@provides`、`@skip`、`@include`、具名片段與寫入後重新讀取。閘道測試59項、Reaxt 測試22項、以真實伺服器進行的端到端21項皆通過。已確認可與非 Reaxt 的實作(Apollo、Rust 的 async-graphql)聯合。Reaxt v0.1.3 已發布(`f32`、`Box<T>`、最多6個元素的元組)。
**預計完成(未完成)**:① Mac 與 iPhone 實機確認(沒有裝置);② 雲端定時執行(GitHub 已連接,但需在新工作階段或網頁中登錄,推送還需安裝 Claude GitHub App);③ 確認 `docs-latest` 的排程(cron)確實觸發。刻意不支援:巢狀 `Option`。
**規則**:未完成的工作不需確認自動繼續;在真實環境驗證後才寫「完成」;不寫入密碼等機密;不新增 REST;Node.js 僅用於使用者允許的測試。

### 한국어
**현황(실제 환경에서 확인)**: 네 자매 프로젝트(open-cosmo, RPoem, Reaxt, RPoRea)는 항상 함께 개발합니다. 게이트웨이는 질문 하나를 여러 서버에 나눠 묻고 답을 합치며, `@key`, `@requires`, `@provides`, `@skip`, `@include`, 이름 있는 프래그먼트, 쓰기 뒤 다시 읽기를 지원합니다. 게이트웨이 시험 59건, Reaxt 시험 22건, 실제 서버로 한 종단 간 시험 21항목이 모두 통과했습니다. Reaxt 외의 구현(Apollo, Rust의 async-graphql)과도 결합됨을 확인했습니다. Reaxt v0.1.3을 공개했습니다(`f32`, `Box<T>`, 최대 6개 요소의 튜플).
**완성 예정(미완료)**: ① Mac·iPhone 실기기 확인(기기가 없음), ② 클라우드 정기 실행(GitHub는 연결했으나 새 세션이나 웹에서 등록해야 하고, push에는 Claude GitHub App 설치가 필요), ③ `docs-latest`의 정기 실행(cron)이 실제로 동작하는지 확인. 의도적으로 제외: 중첩 `Option`.
**규칙**: 끝나지 않은 일은 확인 없이 자동으로 계속합니다. 실제 환경에서 확인한 뒤에만 "완료"라고 씁니다. 비밀번호 같은 비밀은 쓰지 않고, 새 REST는 만들지 않으며, Node.js는 사용자가 허가한 시험에만 씁니다.

### Deutsch
**Stand (auf echten Systemen geprüft)**: Die vier Schwesterprojekte (open-cosmo, RPoem, Reaxt, RPoRea) entwickeln wir immer gemeinsam. Das Gateway verteilt eine Frage auf mehrere Server und fügt die Antworten zusammen; es unterstützt `@key`, `@requires`, `@provides`, `@skip`, `@include`, benannte Fragmente und das erneute Lesen nach einem Schreibvorgang. 59 Gateway-Tests, 22 Reaxt-Tests und ein End-to-End-Lauf mit 21 Prüfungen auf echten Servern bestehen. Die Zusammenarbeit mit Implementierungen außerhalb von Reaxt (Apollo, Rusts async-graphql) ist bestätigt. Reaxt v0.1.3 ist veröffentlicht (`f32`, `Box<T>`, Tupel mit bis zu 6 Elementen).
**Geplant (offen)**: ① Prüfung auf echten Mac- und iPhone-Geräten (keine Geräte vorhanden); ② zeitgesteuerte Cloud-Läufe (GitHub ist verbunden, muss aber in einer neuen Sitzung oder im Web angelegt werden; zum Pushen braucht es zudem die Claude GitHub App); ③ Bestätigung, dass der Zeitplan (cron) von `docs-latest` wirklich auslöst. Bewusst ausgelassen: verschachteltes `Option`.
**Regeln**: Unfertiges machen wir ohne Rückfrage weiter; „fertig“ schreiben wir erst nach der Prüfung auf echten Systemen; keine Geheimnisse (z. B. Passwörter); keine neuen REST-APIs; Node.js nur für vom Eigentümer erlaubte Tests.

### Français
**État (vérifié sur de vrais systèmes)** : nous développons toujours ensemble les quatre projets sœurs (open-cosmo, RPoem, Reaxt, RPoRea). La passerelle répartit une question sur plusieurs serveurs et assemble les réponses ; elle gère `@key`, `@requires`, `@provides`, `@skip`, `@include`, les fragments nommés et la relecture après écriture. 59 tests de la passerelle, 22 tests de Reaxt et un essai de bout en bout de 21 contrôles sur de vrais serveurs réussissent. La jonction avec des implémentations autres que Reaxt (Apollo, async-graphql en Rust) est confirmée. Reaxt v0.1.3 est publié (`f32`, `Box<T>`, tuples jusqu'à 6 éléments).
**Prévu (à faire)** : ① vérifier sur de vrais Mac et iPhone (nous n'avons pas d'appareils) ; ② exécutions planifiées dans le cloud (GitHub est connecté, mais il faut les créer dans une nouvelle session ou sur le web ; pour pousser, il faut aussi installer la Claude GitHub App) ; ③ confirmer que la planification (cron) de `docs-latest` se déclenche vraiment. Exclu volontairement : `Option` imbriqué.
**Règles** : ce qui n'est pas fini continue sans demander ; nous n'écrivons « terminé » qu'après vérification sur de vrais systèmes ; pas de secrets (mots de passe…) ; pas de nouvelle API REST ; Node.js seulement pour les essais autorisés par le propriétaire.

### Español
**Estado (comprobado en sistemas reales)**: los cuatro proyectos hermanos (open-cosmo, RPoem, Reaxt, RPoRea) se desarrollan siempre juntos. La pasarela reparte una pregunta entre varios servidores y junta las respuestas; admite `@key`, `@requires`, `@provides`, `@skip`, `@include`, fragmentos con nombre y volver a leer tras escribir. Pasan 59 pruebas de la pasarela, 22 de Reaxt y una prueba de extremo a extremo de 21 comprobaciones con servidores reales. Se confirmó la unión con implementaciones distintas de Reaxt (Apollo y async-graphql de Rust). Reaxt v0.1.3 está publicado (`f32`, `Box<T>`, tuplas de hasta 6 elementos).
**Previsto (pendiente)**: ① comprobar en Mac y iPhone reales (no tenemos dispositivos); ② ejecuciones programadas en la nube (GitHub está conectado, pero hay que crearlas en una sesión nueva o en la web; para hacer push también hace falta instalar la Claude GitHub App); ③ confirmar que la programación (cron) de `docs-latest` realmente se dispara. Excluido a propósito: `Option` anidado.
**Reglas**: lo que falta continúa sin pedir confirmación; solo escribimos «terminado» tras verificar en sistemas reales; sin secretos (contraseñas); sin nuevas APIs REST; Node.js solo para pruebas que el propietario permita.

### Português
**Situação (verificada em sistemas reais)**: os quatro projetos irmãos (open-cosmo, RPoem, Reaxt, RPoRea) são sempre desenvolvidos juntos. O gateway divide uma pergunta entre vários servidores e junta as respostas; aceita `@key`, `@requires`, `@provides`, `@skip`, `@include`, fragmentos nomeados e reler após uma escrita. Passam 59 testes do gateway, 22 do Reaxt e uma execução de ponta a ponta com 21 verificações em servidores reais. A junção com implementações que não são Reaxt (Apollo e o async-graphql do Rust) foi confirmada. O Reaxt v0.1.3 foi publicado (`f32`, `Box<T>`, tuplas de até 6 elementos).
**Planejado (pendente)**: ① verificar em Mac e iPhone reais (não temos dispositivos); ② execuções agendadas na nuvem (o GitHub está conectado, mas é preciso criá-las numa nova sessão ou na web; para fazer push também é preciso instalar o Claude GitHub App); ③ confirmar que o agendamento (cron) do `docs-latest` realmente dispara. Excluído de propósito: `Option` aninhado.
**Regras**: o que falta continua sem pedir confirmação; só escrevemos «concluído» após verificar em sistemas reais; sem segredos (senhas); sem novas APIs REST; Node.js apenas em testes permitidos pelo proprietário.

### Русский
**Состояние (проверено на реальных системах)**: четыре родственных проекта (open-cosmo, RPoem, Reaxt, RPoRea) мы всегда развиваем вместе. Шлюз делит один вопрос между несколькими серверами и собирает ответы; поддерживаются `@key`, `@requires`, `@provides`, `@skip`, `@include`, именованные фрагменты и повторное чтение после записи. Проходят 59 тестов шлюза, 22 теста Reaxt и сквозной прогон из 21 проверки на настоящих серверах. Подтверждено объединение с реализациями, не являющимися Reaxt (Apollo и async-graphql на Rust). Выпущен Reaxt v0.1.3 (`f32`, `Box<T>`, кортежи до 6 элементов).
**Планируется (не завершено)**: ① проверка на настоящих Mac и iPhone (устройств нет); ② запуск по расписанию в облаке (GitHub подключён, но задачу нужно создать в новой сессии или в вебе; для push также нужно установить Claude GitHub App); ③ подтверждение того, что расписание (cron) `docs-latest` действительно срабатывает. Намеренно исключено: вложенный `Option`.
**Правила**: незавершённое продолжаем без вопросов; «готово» пишем только после проверки на реальных системах; секреты (пароли) не пишем; новых REST-API не создаём; Node.js — только для тестов, разрешённых владельцем.


## 2026-11-20 الوضع الحالي والخطة (العربية) / Status in Arabic (ترجمة بالذكاء الاصطناعي، لم يراجعها ناطق أصلي بعد)

**الوضع الحالي (تم التحقق منه على أنظمة حقيقية):** نطوّر المشاريع الأربعة الشقيقة (open-cosmo وRPoem وReaxt وRPoRea) دائماً معاً. تقسّم البوابة سؤالاً واحداً على عدة خوادم ثم تدمج الإجابات، وتدعم `@key` و`@requires` و`@provides` و`@skip` و`@include` والأجزاء المسمّاة (fragments) وإعادة القراءة بعد الكتابة. نجح 59 اختباراً للبوابة و22 اختباراً لـ Reaxt، وكذلك اختبار شامل من 21 فحصاً على خوادم حقيقية. وتأكد الدمج مع تطبيقات غير Reaxt (Apollo وasync-graphql في Rust). صدر Reaxt v0.1.3 (يدعم `f32` و`Box<T>` والصفوف المرتبة (tuples) حتى 6 عناصر).

**المخطط له (لم يكتمل بعد):** (1) التحقق على أجهزة Mac وiPhone الحقيقية (لا نملك الأجهزة)؛ (2) التشغيل الدوري في السحابة: أُنشئ الروتين `4sisters-light-work-every-2h` (كل ساعتين)، ويبقى تثبيت Claude GitHub App للسماح بالدفع (push)؛ (3) التأكد من أن الجدولة (cron) الخاصة بـ `docs-latest` تعمل فعلاً (لم تظهر بعد عملية بحدث `schedule`). مستبعد عمداً: `Option` المتداخل.

**القواعد:** نواصل العمل غير المنجز دون طلب تأكيد؛ لا نكتب «تم» إلا بعد التحقق على أنظمة حقيقية؛ لا نكتب معلومات سرّية (مثل كلمات المرور)؛ لا نضيف واجهات REST جديدة؛ ولا نستخدم Node.js إلا في الاختبارات التي سمح بها المالك.


## ۲۰۲۶-۱۱-۲۰ وضعیت و برنامه (فارسی) / Status in Persian (ترجمهٔ هوش مصنوعی؛ هنوز توسط فارسی‌زبان بومی بررسی نشده است)

**وضعیت کنونی (روی سامانه‌های واقعی بررسی شده):** چهار پروژهٔ خواهر (open-cosmo، RPoem، Reaxt و RPoRea) را همیشه با هم توسعه می‌دهیم. دروازه یک پرسش را میان چند سرور پخش می‌کند و پاسخ‌ها را در یک پاسخ واحد ترکیب می‌کند؛ از `@key`، `@requires`، `@provides`، `@skip`، `@include`، فرگمنت‌های نام‌دار و خواندن دوبارهٔ مقدارها پس از نوشتن پشتیبانی می‌کند. ۵۹ آزمون دروازه، ۲۲ آزمون Reaxt و یک آزمون سرتاسری با ۲۱ بررسی روی سرورهای واقعی موفق بود. ترکیب با پیاده‌سازی‌هایی غیر از Reaxt (Apollo و async-graphql در Rust) نیز تأیید شد. Reaxt نسخهٔ v0.1.3 منتشر شد (با پشتیبانی از `f32`، `Box<T>` و چندتایی‌ها تا ۶ عنصر).

**برنامه (هنوز انجام نشده):** (۱) بررسی روی دستگاه‌های واقعی Mac و iPhone (دستگاه نداریم)؛ (۲) اجرای زمان‌بندی‌شده در ابر: روتین `4sisters-light-work-every-2h` (هر دو ساعت) ساخته شد و برای push باید Claude GitHub App نصب شود؛ (۳) اطمینان از اینکه زمان‌بندی (cron) برای `docs-latest` واقعاً اجرا می‌شود (هنوز اجرایی با رویداد `schedule` دیده نشده است). عمداً کنار گذاشته شد: `Option` تودرتو.

**قواعد:** کارهای نیمه‌تمام را بدون پرسیدن ادامه می‌دهیم؛ فقط پس از بررسی روی سامانهٔ واقعی می‌نویسیم «انجام شد»؛ اطلاعات محرمانه (مثل گذرواژه‌ها) را نمی‌نویسیم؛ REST تازه اضافه نمی‌کنیم؛ و Node.js فقط برای آزمون‌هایی که مالک اجازه داده به کار می‌رود.


## 2026-11-21 定期実行の確認結果 / Scheduled-run verification (12 languages; AI翻訳・ネイティブ確認前 / AI-translated, not native-checked)

### 日本語
`docs-latest` の定期実行(`schedule`)が UTC 21:00(日本時間 06:00)に成功しました。クラウドのルーチン(2時間ごと)も5回動き、push も通りました(Claude GitHub App が必要という見立ては外れ)。ただし、設定の時刻(日本時間 10:07・12:07・22:07)とは違う時刻に動いたので、次の実行(UTC 01:07)で再確認します。未了は Mac・iPhone の実機確認(実機なし)だけです。

### English
The scheduled run of `docs-latest` (`schedule` event) succeeded at 21:00 UTC (06:00 Japan time). The cloud routine (every two hours) also ran five times and its pushes went through, so the assumption that the Claude GitHub App was required was wrong. However, it fired at a different time from the configured slots (10:07, 12:07 and 22:07 Japan time), so we will check again at the next run (01:07 UTC). The only open item is the real-device check on Mac and iPhone (no devices).

### 简体中文
`docs-latest` 的定时运行(`schedule` 事件)在 UTC 21:00(日本时间 06:00)成功。云端例程(每两小时)也运行了五次,推送均已成功,因此"需要 Claude GitHub App"的判断是错误的。不过它触发的时间与设定的时间(日本时间 10:07、12:07、22:07)不同,所以将在下一次运行(UTC 01:07)再次确认。唯一未完成的是 Mac 与 iPhone 的真机确认(没有设备)。

### 繁體中文
`docs-latest` 的排程執行(`schedule` 事件)在 UTC 21:00(日本時間 06:00)成功。雲端例行程序(每兩小時)也執行了五次,推送皆已成功,因此「需要 Claude GitHub App」的判斷是錯的。不過它觸發的時間與設定的時間(日本時間 10:07、12:07、22:07)不同,所以會在下一次執行(UTC 01:07)再次確認。唯一未完成的是 Mac 與 iPhone 的實機確認(沒有裝置)。

### 한국어
`docs-latest`의 정기 실행(`schedule` 이벤트)이 UTC 21:00(일본 시간 06:00)에 성공했습니다. 클라우드 루틴(2시간마다)도 다섯 번 실행되었고 push도 통과해서, "Claude GitHub App이 필요하다"는 판단은 틀렸습니다. 다만 설정한 시각(일본 시간 10:07, 12:07, 22:07)과 다른 시각에 동작했으므로, 다음 실행(UTC 01:07)에서 다시 확인합니다. 남은 일은 Mac과 iPhone 실기기 확인(기기 없음)뿐입니다.

### Deutsch
Der geplante Lauf von `docs-latest` (Ereignis `schedule`) war um 21:00 UTC (06:00 japanischer Zeit) erfolgreich. Auch die Cloud-Routine (alle zwei Stunden) lief fünfmal, und ihre Pushes gingen durch; die Annahme, die Claude GitHub App sei nötig, war also falsch. Allerdings lief sie zu einer anderen Zeit als konfiguriert (10:07, 12:07 und 22:07 japanischer Zeit), deshalb prüfen wir beim nächsten Lauf (01:07 UTC) erneut. Offen bleibt nur die Prüfung auf echten Mac- und iPhone-Geräten (keine Geräte vorhanden).

### Français
L'exécution planifiée de `docs-latest` (événement `schedule`) a réussi à 21:00 UTC (06:00 heure du Japon). La routine cloud (toutes les deux heures) s'est aussi exécutée cinq fois et ses push sont passés ; l'hypothèse selon laquelle la Claude GitHub App était nécessaire était donc fausse. Toutefois, elle s'est déclenchée à une heure différente de celles configurées (10:07, 12:07 et 22:07 heure du Japon) ; nous vérifierons donc à la prochaine exécution (01:07 UTC). Il ne reste que la vérification sur de vrais Mac et iPhone (nous n'avons pas d'appareils).

### Español
La ejecución programada de `docs-latest` (evento `schedule`) tuvo éxito a las 21:00 UTC (06:00 hora de Japón). La rutina en la nube (cada dos horas) también se ejecutó cinco veces y sus push funcionaron, así que la suposición de que hacía falta la Claude GitHub App era errónea. Sin embargo, se disparó a una hora distinta de las configuradas (10:07, 12:07 y 22:07 hora de Japón), por lo que volveremos a comprobarlo en la próxima ejecución (01:07 UTC). Lo único pendiente es la comprobación en Mac y iPhone reales (no tenemos dispositivos).

### Português
A execução agendada do `docs-latest` (evento `schedule`) teve sucesso às 21:00 UTC (06:00 no horário do Japão). A rotina na nuvem (a cada duas horas) também rodou cinco vezes e seus push funcionaram, então a suposição de que o Claude GitHub App era necessário estava errada. Porém, ela disparou num horário diferente dos configurados (10:07, 12:07 e 22:07 no horário do Japão), por isso voltaremos a verificar na próxima execução (01:07 UTC). O único item pendente é a verificação em Mac e iPhone reais (não temos dispositivos).

### Русский
Запуск `docs-latest` по расписанию (событие `schedule`) успешно прошёл в 21:00 UTC (06:00 по японскому времени). Облачная рутина (каждые два часа) тоже выполнилась пять раз, и её push прошли, так что предположение о необходимости Claude GitHub App оказалось неверным. Однако она сработала не в настроенное время (10:07, 12:07 и 22:07 по японскому времени), поэтому мы проверим снова при следующем запуске (01:07 UTC). Не завершена только проверка на настоящих Mac и iPhone (устройств нет).

### العربية
نجح التشغيل المجدول لـ `docs-latest` (حدث `schedule`) في الساعة 21:00 بالتوقيت العالمي (06:00 بتوقيت اليابان). كما عمل الروتين السحابي (كل ساعتين) خمس مرات ونجحت عمليات الدفع (push)، فكان افتراض الحاجة إلى Claude GitHub App خاطئاً. غير أنه عمل في وقت مختلف عن الأوقات المضبوطة (10:07 و12:07 و22:07 بتوقيت اليابان)، لذا سنعيد التحقق في التشغيل التالي (01:07 بالتوقيت العالمي). والبند الوحيد المتبقي هو التحقق على أجهزة Mac وiPhone الحقيقية (لا نملك الأجهزة).

### فارسی
اجرای زمان‌بندی‌شدهٔ `docs-latest` (رویداد `schedule`) ساعت ۲۱:۰۰ به وقت UTC (۰۶:۰۰ به وقت ژاپن) موفق بود. روتین ابری (هر دو ساعت) هم پنج بار اجرا شد و push‌ها انجام شد؛ پس فرض لازم‌بودن Claude GitHub App نادرست بود. با این حال در زمانی متفاوت از زمان‌های تنظیم‌شده (۱۰:۰۷، ۱۲:۰۷ و ۲۲:۰۷ به وقت ژاپن) اجرا شد، بنابراین در اجرای بعدی (۰۱:۰۷ UTC) دوباره بررسی می‌کنیم. تنها کار باقی‌مانده بررسی روی دستگاه‌های واقعی Mac و iPhone است (دستگاه نداریم).


## 2026-11-21 現状と完成予定(12言語) / Status and what is left (12 languages)

### 日本語(原文)
**現状**: open-cosmo・RPoem・Reaxt・RPoRea の4つは、いつも一緒に作っています。ゲートウェイ(open-cosmo)は、1つの質問を複数のサーバーに分けて聞き、答えを1つにまとめます。`@key`・`@requires`・`@provides`・`@skip`・`@include`・名前付きフラグメント・書き込みのあとの取り直しに対応し、Apollo と async-graphql のサブグラフとも一緒に動くことを確かめました。Reaxt のアクションでは、`Option`・`Vec`・`HashMap`・小数・整数・`Box<T>`、そして **2〜12個組のタプル** が使えます(今回6個から12個へ広げ、試験26件がすべて成功)。RPoRea は Python と Mojo から、また Android の実機で呼べます。Mac は CI で Python からの呼び出しまで、iPhone は CI でビルドまで確かめています。クラウドの定期実行が、2時間ごとに小さな仕事を1つずつ進めています。
**残り**: Mac と iPhone の実機での確認だけです(ここには実機がありません)。入れ子の `Option` は、`null` では段の区別がつかないため、あえて対象外にしています。
**決まり**: 確認を取らずに進める/本物で確かめてから「完了」と書く/秘密は書かない/新しい REST は作らない。
*翻訳について: 日本語が原文です。ほかの言語は AI が翻訳し、ネイティブに近い自然さかを AI が確認しました。人間のネイティブによる確認はまだです。*

### English
**Where things stand**: We always build the four projects (open-cosmo, RPoem, Reaxt and RPoRea) together. The gateway (open-cosmo) splits one query across several servers and merges the answers into one. It supports `@key`, `@requires`, `@provides`, `@skip`, `@include`, named fragments and re-reading after a write, and we have confirmed that it works alongside Apollo and async-graphql subgraphs. Reaxt actions can use `Option`, `Vec`, `HashMap`, decimals, integers, `Box<T>` and **tuples of 2 to 12 elements** (raised from 6 to 12 this time; all 26 tests pass). RPoRea can be called from Python and Mojo, and on a real Android phone. For Mac, CI checks calls from Python; for iPhone, CI checks the build. A scheduled cloud run moves one small task forward every two hours.
**What is left**: only checks on a real Mac and a real iPhone (we have no such devices here). Nested `Option` is left out on purpose, because `null` cannot tell the levels apart.
**Rules**: keep going without asking; write "done" only after checking on real systems; never write secrets; add no new REST APIs.
*About the translations: Japanese is the original. The other languages were translated by AI, and AI checked that they read naturally, close to a native speaker's writing. No human native speaker has checked them yet.*

### 简体中文
**现状**：open-cosmo、RPoem、Reaxt、RPoRea 这四个项目始终一起开发。网关（open-cosmo）会把一个查询拆分给多台服务器，再把结果合并成一个。它支持 `@key`、`@requires`、`@provides`、`@skip`、`@include`、具名片段以及写入后重新读取，并已确认能与 Apollo 和 async-graphql 的子图协同工作。Reaxt 的动作可以使用 `Option`、`Vec`、`HashMap`、小数、整数、`Box<T>`，以及 **2 到 12 个元素的元组**（这次从 6 个扩展到 12 个，26 项测试全部通过）。RPoRea 可以从 Python 和 Mojo 调用，也能在真实的 Android 手机上调用。Mac 由 CI 验证了从 Python 的调用，iPhone 由 CI 验证了构建。云端定时任务每两小时推进一项小工作。
**剩余工作**：只剩在真实的 Mac 和 iPhone 上验证（这里没有这些设备）。嵌套的 `Option` 被有意排除在外，因为 `null` 无法区分层级。
**规则**：无需确认，自动继续；只有在真实系统上验证后才写“完成”；绝不写入机密；不新增 REST API。
*关于翻译：日文为原文。其他语言由 AI 翻译，并由 AI 检查读起来是否接近母语者的自然程度；尚未经过人工母语者审校。*

### 繁體中文
**現況**：open-cosmo、RPoem、Reaxt、RPoRea 這四個專案一律一起開發。閘道（open-cosmo）會把一個查詢拆給多台伺服器，再把結果合併成一個。它支援 `@key`、`@requires`、`@provides`、`@skip`、`@include`、具名片段以及寫入後重新讀取，也已確認能與 Apollo 和 async-graphql 的子圖搭配運作。Reaxt 的動作可以使用 `Option`、`Vec`、`HashMap`、小數、整數、`Box<T>`，以及 **2 到 12 個元素的元組**（這次從 6 個擴充到 12 個，26 項測試全部通過）。RPoRea 可以從 Python 和 Mojo 呼叫，也能在實體 Android 手機上呼叫。Mac 由 CI 驗證了從 Python 的呼叫，iPhone 由 CI 驗證了建置。雲端排程每兩小時推進一項小工作。
**尚待完成**：只剩在實體 Mac 和 iPhone 上確認（這裡沒有這些裝置）。巢狀 `Option` 刻意不支援，因為 `null` 無法區分層級。
**規則**：不需確認，自動繼續；只有在真實系統上確認後才寫「完成」；絕不寫入機密；不新增 REST API。
*關於翻譯：日文為原文。其他語言由 AI 翻譯，並由 AI 檢查讀起來是否接近母語人士的自然程度；尚未經過真人母語人士審閱。*

### 한국어
**현재 상황**: open-cosmo, RPoem, Reaxt, RPoRea 네 프로젝트는 항상 함께 개발합니다. 게이트웨이(open-cosmo)는 하나의 쿼리를 여러 서버로 나누어 보내고, 받은 답을 하나로 합칩니다. `@key`, `@requires`, `@provides`, `@skip`, `@include`, 이름 있는 프래그먼트, 쓰기 후 다시 읽기를 지원하며, Apollo와 async-graphql 서브그래프와도 함께 동작하는 것을 확인했습니다. Reaxt 액션에서는 `Option`, `Vec`, `HashMap`, 소수, 정수, `Box<T>`, 그리고 **2~12개 요소의 튜플**을 쓸 수 있습니다(이번에 6개에서 12개로 늘렸고, 테스트 26건이 모두 통과했습니다). RPoRea는 Python과 Mojo에서 호출할 수 있고, 실제 Android 휴대폰에서도 호출할 수 있습니다. Mac은 CI에서 Python 호출까지, iPhone은 CI에서 빌드까지 확인했습니다. 클라우드 정기 실행이 2시간마다 작은 작업을 하나씩 진행합니다.
**남은 일**: 실제 Mac과 iPhone에서 확인하는 일만 남았습니다(여기에는 해당 기기가 없습니다). 중첩된 `Option`은 `null`로는 단계를 구분할 수 없어서 일부러 지원하지 않습니다.
**규칙**: 확인을 묻지 않고 계속 진행합니다. 실제 환경에서 확인한 뒤에만 "완료"라고 씁니다. 비밀 정보는 절대 쓰지 않습니다. 새 REST API는 만들지 않습니다.
*번역 안내: 일본어가 원문입니다. 다른 언어는 AI가 번역하고, 원어민이 쓴 것처럼 자연스러운지 AI가 확인했습니다. 사람 원어민의 검토는 아직 받지 않았습니다.*

### Deutsch
**Aktueller Stand**: Die vier Projekte open-cosmo, RPoem, Reaxt und RPoRea entwickeln wir immer gemeinsam. Das Gateway (open-cosmo) verteilt eine Abfrage auf mehrere Server und führt die Antworten zu einer einzigen zusammen. Es unterstützt `@key`, `@requires`, `@provides`, `@skip`, `@include`, benannte Fragmente und das erneute Lesen nach einem Schreibvorgang; auch das Zusammenspiel mit Subgraphen von Apollo und async-graphql ist bestätigt. Reaxt-Aktionen können `Option`, `Vec`, `HashMap`, Dezimalzahlen, Ganzzahlen, `Box<T>` und **Tupel mit 2 bis 12 Elementen** verwenden (diesmal von 6 auf 12 erweitert; alle 26 Tests bestehen). RPoRea lässt sich aus Python und Mojo sowie auf einem echten Android-Smartphone aufrufen. Für den Mac prüft die CI Aufrufe aus Python, für das iPhone den Build. Ein geplanter Cloud-Lauf bringt alle zwei Stunden eine kleine Aufgabe voran.
**Was noch fehlt**: nur die Prüfung auf einem echten Mac und einem echten iPhone (solche Geräte haben wir hier nicht). Verschachteltes `Option` ist bewusst ausgenommen, weil sich die Ebenen an `null` nicht unterscheiden lassen.
**Regeln**: ohne Rückfrage weitermachen; „fertig“ erst nach der Prüfung auf echten Systemen schreiben; niemals Geheimnisse aufschreiben; keine neuen REST-APIs.
*Zur Übersetzung: Das Japanische ist das Original. Die anderen Sprachen hat eine KI übersetzt und anschließend geprüft, ob sie so natürlich klingen, wie ein Muttersprachler schreiben würde. Eine Prüfung durch menschliche Muttersprachler steht noch aus.*

### Français
**Où en est-on** : nous développons toujours ensemble les quatre projets open-cosmo, RPoem, Reaxt et RPoRea. La passerelle (open-cosmo) répartit une requête entre plusieurs serveurs et fusionne les réponses en une seule. Elle prend en charge `@key`, `@requires`, `@provides`, `@skip`, `@include`, les fragments nommés et la relecture après une écriture ; nous avons aussi vérifié qu'elle fonctionne avec des sous-graphes Apollo et async-graphql. Les actions Reaxt peuvent utiliser `Option`, `Vec`, `HashMap`, les nombres décimaux, les entiers, `Box<T>` et **les tuples de 2 à 12 éléments** (étendus cette fois de 6 à 12 ; les 26 tests passent). RPoRea peut être appelé depuis Python et Mojo, ainsi que sur un vrai téléphone Android. Sur Mac, la CI vérifie les appels depuis Python ; pour l'iPhone, elle vérifie la compilation. Une exécution planifiée dans le cloud fait avancer une petite tâche toutes les deux heures.
**Ce qui reste** : uniquement les vérifications sur un vrai Mac et un vrai iPhone (nous n'avons pas ces appareils ici). Les `Option` imbriqués sont volontairement exclus, car `null` ne permet pas de distinguer les niveaux.
**Règles** : continuer sans demander de confirmation ; n'écrire « terminé » qu'après vérification sur de vrais systèmes ; ne jamais écrire de secrets ; ne pas ajouter de nouvelle API REST.
*À propos de la traduction : le japonais est l'original. Les autres langues ont été traduites par une IA, qui a ensuite vérifié qu'elles se lisent aussi naturellement qu'un texte écrit par un locuteur natif. Aucun locuteur natif humain ne les a encore relues.*

### Español
**Situación actual**: los cuatro proyectos open-cosmo, RPoem, Reaxt y RPoRea se desarrollan siempre juntos. La pasarela (open-cosmo) reparte una consulta entre varios servidores y une las respuestas en una sola. Admite `@key`, `@requires`, `@provides`, `@skip`, `@include`, fragmentos con nombre y la relectura tras una escritura, y comprobamos que también funciona junto a subgrafos de Apollo y async-graphql. Las acciones de Reaxt pueden usar `Option`, `Vec`, `HashMap`, números decimales, enteros, `Box<T>` y **tuplas de 2 a 12 elementos** (esta vez ampliadas de 6 a 12; pasan las 26 pruebas). RPoRea se puede llamar desde Python y Mojo, y también en un teléfono Android real. En Mac, la CI comprueba las llamadas desde Python; en iPhone, comprueba la compilación. Una ejecución programada en la nube hace avanzar una tarea pequeña cada dos horas.
**Lo que falta**: solo las comprobaciones en un Mac y un iPhone reales (aquí no tenemos esos dispositivos). Los `Option` anidados quedan fuera a propósito, porque con `null` no se pueden distinguir los niveles.
**Reglas**: seguir sin pedir confirmación; escribir «terminado» solo después de comprobarlo en sistemas reales; no escribir nunca secretos; no añadir nuevas API REST.
*Sobre la traducción: el japonés es el original. Los demás idiomas los tradujo una IA, que después comprobó que suenen tan naturales como si los hubiera escrito un hablante nativo. Todavía no los ha revisado ningún hablante nativo humano.*

### Português
**Situação atual**: os quatro projetos open-cosmo, RPoem, Reaxt e RPoRea são sempre desenvolvidos juntos. O gateway (open-cosmo) divide uma consulta entre vários servidores e junta as respostas em uma só. Ele suporta `@key`, `@requires`, `@provides`, `@skip`, `@include`, fragmentos nomeados e a releitura após uma escrita, e confirmamos que também funciona junto com subgrafos do Apollo e do async-graphql. As ações do Reaxt podem usar `Option`, `Vec`, `HashMap`, números decimais, inteiros, `Box<T>` e **tuplas de 2 a 12 elementos** (desta vez ampliadas de 6 para 12; os 26 testes passam). O RPoRea pode ser chamado a partir de Python e Mojo, e também em um celular Android de verdade. No Mac, a CI verifica as chamadas a partir de Python; no iPhone, verifica a compilação. Uma execução agendada na nuvem faz avançar uma pequena tarefa a cada duas horas.
**O que falta**: apenas as verificações em um Mac e um iPhone de verdade (não temos esses aparelhos aqui). `Option` aninhado fica de fora de propósito, porque com `null` não dá para distinguir os níveis.
**Regras**: seguir sem pedir confirmação; escrever “concluído” só depois de verificar em sistemas reais; nunca escrever segredos; não criar novas APIs REST.
*Sobre a tradução: o japonês é o original. Os outros idiomas foram traduzidos por uma IA, que depois verificou se soam tão naturais quanto um texto escrito por um falante nativo. Nenhum falante nativo humano os revisou ainda.*

### Русский
**Текущее состояние**: четыре проекта — open-cosmo, RPoem, Reaxt и RPoRea — мы всегда развиваем вместе. Шлюз (open-cosmo) распределяет один запрос между несколькими серверами и объединяет ответы в один. Он поддерживает `@key`, `@requires`, `@provides`, `@skip`, `@include`, именованные фрагменты и повторное чтение после записи; совместная работа с подграфами Apollo и async-graphql тоже подтверждена. В действиях Reaxt можно использовать `Option`, `Vec`, `HashMap`, дробные и целые числа, `Box<T>`, а также **кортежи из 2–12 элементов** (на этот раз предел поднят с 6 до 12; все 26 тестов проходят). RPoRea можно вызывать из Python и Mojo, а также на настоящем Android-смартфоне. Для Mac CI проверяет вызовы из Python, для iPhone — сборку. Облачный запуск по расписанию каждые два часа выполняет одну небольшую задачу.
**Что осталось**: только проверка на настоящих Mac и iPhone (таких устройств у нас здесь нет). Вложенный `Option` намеренно не поддерживается: по `null` нельзя различить уровни вложенности.
**Правила**: продолжаем без вопросов; пишем «готово» только после проверки на реальных системах; никогда не записываем секреты; не добавляем новых REST API.
*О переводе: оригинал написан на японском. Остальные языки перевёл ИИ, а затем проверил, звучат ли они так же естественно, как текст носителя языка. Живые носители языка их пока не проверяли.*

### العربية
**الوضع الحالي:** نطوّر المشاريع الأربعة open-cosmo وRPoem وReaxt وRPoRea معًا دائمًا. تقسّم البوابة (open-cosmo) الاستعلام الواحد على عدة خوادم، ثم تدمج الإجابات في إجابة واحدة. وهي تدعم `@key` و`@requires` و`@provides` و`@skip` و`@include` والأجزاء المسمّاة (fragments) وإعادة القراءة بعد الكتابة، وتأكّدنا كذلك من أنها تعمل جنبًا إلى جنب مع الرسوم البيانية الفرعية (subgraphs) المبنية بـ Apollo وasync-graphql. ويمكن لإجراءات Reaxt استخدام `Option` و`Vec` و`HashMap` والأعداد العشرية والصحيحة و`Box<T>`، إضافةً إلى **الصفوف المرتّبة (tuples) التي تضم من عنصرين إلى 12 عنصرًا** (وسّعنا الحد هذه المرة من 6 إلى 12، ونجحت الاختبارات الـ26 كلها). ويمكن استدعاء RPoRea من Python وMojo، وكذلك على هاتف Android حقيقي. أما على Mac فيتحقق نظام التكامل المستمر (CI) من الاستدعاء من Python، وعلى iPhone يتحقق من البناء. ويُنجز تشغيلٌ سحابي مجدول مهمةً صغيرة واحدة كل ساعتين.
**ما تبقّى:** التحقق على جهازَي Mac وiPhone حقيقيين فقط (لا تتوفر لدينا هذه الأجهزة هنا). واستبعدنا `Option` المتداخل عمدًا، لأن `null` لا يتيح التمييز بين المستويات.
**القواعد:** نواصل العمل دون طلب تأكيد؛ ولا نكتب «تمّ» إلا بعد التحقق على أنظمة حقيقية؛ ولا نكتب أي معلومات سرّية أبدًا؛ ولا نضيف واجهات REST جديدة.
*عن الترجمة: النص الياباني هو الأصل. ترجم الذكاء الاصطناعي اللغات الأخرى، ثم تحقّق من أنها تُقرأ بسلاسة قريبة مما يكتبه متحدث أصلي. ولم يراجعها بعدُ أي متحدث أصلي من البشر.*

### فارسی
**وضعیت کنونی:** چهار پروژهٔ open-cosmo، RPoem، Reaxt و RPoRea را همیشه با هم توسعه می‌دهیم. دروازه (open-cosmo) یک پرس‌وجو را میان چند سرور پخش می‌کند و پاسخ‌ها را در یک پاسخ واحد ترکیب می‌کند. این دروازه از `@key`، `@requires`، `@provides`، `@skip`، `@include`، فرگمنت‌های نام‌دار و خواندن دوباره پس از نوشتن پشتیبانی می‌کند و تأیید کرده‌ایم که در کنار زیرگراف‌های Apollo و async-graphql هم درست کار می‌کند. اکشن‌های Reaxt می‌توانند از `Option`، `Vec`، `HashMap`، اعداد اعشاری و صحیح، `Box<T>` و **چندتایی‌های (tuple) ۲ تا ۱۲ عضوی** استفاده کنند (این بار سقف را از ۶ به ۱۲ رساندیم و هر ۲۶ آزمون موفق بود). RPoRea را می‌توان از Python و Mojo و همچنین روی یک گوشی واقعی Android فراخوانی کرد. برای Mac، سامانهٔ CI فراخوانی از Python را بررسی می‌کند و برای iPhone، ساخت (build) را. یک اجرای زمان‌بندی‌شدهٔ ابری هر دو ساعت یک کار کوچک را پیش می‌برد.
**آنچه مانده است:** فقط بررسی روی Mac و iPhone واقعی (این دستگاه‌ها را اینجا نداریم). `Option` تودرتو عمداً کنار گذاشته شده است، چون با `null` نمی‌توان سطح‌ها را از هم تشخیص داد.
**قواعد:** بدون پرسیدن ادامه می‌دهیم؛ فقط پس از بررسی روی سامانه‌های واقعی می‌نویسیم «انجام شد»؛ هرگز اطلاعات محرمانه نمی‌نویسیم؛ REST API تازه اضافه نمی‌کنیم.
*دربارهٔ ترجمه: متن ژاپنی متن اصلی است. زبان‌های دیگر را هوش مصنوعی ترجمه کرده و سپس بررسی کرده است که به همان اندازهٔ نوشتهٔ یک گویشور بومی روان و طبیعی باشند. هنوز هیچ گویشور بومیِ انسانی آن‌ها را بازبینی نکرده است.*


## 2026-11-21 追記: CI の品質チェックを通るように直した(12言語) / CI quality gate fixed (12 languages)
*日本語が原文です。ほかの言語は AI が翻訳し、ネイティブに近い自然さかを AI が確認しました。人間のネイティブ確認はまだです。 / Japanese is the original. The other languages were translated by AI and checked by AI for native-like fluency; no human native speaker has checked them yet.*

### 日本語(原文)
**やったこと**: RPoem と open-cosmo の CI(GitHub の自動チェック)は、60回以上続けて失敗していました。原因はプログラムの不具合ではなく、書き方の決まり(`rustfmt` の整形と `clippy` の警告)を守れていない箇所でした。整形をそろえ、警告を1つずつ直し、CI が通ることを確かめました。試験は RPoem が589件、open-cosmo が495件で、どちらもすべて成功です。動作は変えていません。CI の Rust(1.100)はこの PC の版(1.98)より新しく、新しい警告が1件出たため、同じ版を手元に入れて確かめました。試験で使うダミーサーバーを先に作る手順も、CI に足しました。open-cosmo の `clippy.toml` は、対応する Rust の版(1.88)と「試験の中では `unwrap` を許す」設定を RPoem にそろえました。
**残り**: Mac と iPhone の実機での確認だけです(ここには実機がありません)。

### English
**What we did**: CI (GitHub's automatic checks) for RPoem and open-cosmo had failed more than 60 times in a row. The cause was not a bug in the program but code that did not follow the style rules (`rustfmt` formatting and `clippy` warnings). We formatted the code, fixed the warnings one by one, and confirmed that CI now passes. All tests pass: 589 in RPoem and 495 in open-cosmo. Behavior is unchanged. CI uses a newer Rust (1.100) than this PC (1.98), and it raised one new warning, so we installed the same version locally to check. We also added a CI step that builds the dummy servers the tests use before the tests run. In open-cosmo, `clippy.toml` now matches RPoem: the supported Rust version (1.88) and the setting that allows `unwrap` inside tests.
**What is left**: only checks on a real Mac and a real iPhone (we have no such devices here).

### 简体中文
**完成的工作**：RPoem 和 open-cosmo 的 CI（GitHub 的自动检查）连续 60 多次运行都失败了。原因不是程序有缺陷，而是代码没有遵守规范（`rustfmt` 格式化和 `clippy` 警告）。我们统一了格式，逐一修正了警告，并确认 CI 现已通过。测试全部通过：RPoem 589 项，open-cosmo 495 项。程序行为没有改变。CI 使用的 Rust（1.100）比这台电脑上的版本（1.98）新，因此多出了一条新警告；我们在本地安装了相同版本进行确认。我们还在 CI 中加了一步：在运行测试前，先构建测试要用的模拟服务器。open-cosmo 的 `clippy.toml` 已与 RPoem 保持一致：支持的 Rust 版本（1.88），以及“允许在测试中使用 `unwrap`”的设置。
**剩余工作**：只剩在真实的 Mac 和 iPhone 上验证（这里没有这些设备）。

### 繁體中文
**完成的工作**：RPoem 和 open-cosmo 的 CI（GitHub 的自動檢查）連續 60 多次執行都失敗。原因不是程式有缺陷，而是程式碼沒有遵守規範（`rustfmt` 格式化和 `clippy` 警告）。我們統一了格式，逐一修正警告，並確認 CI 現在已經通過。測試全部通過：RPoem 589 項，open-cosmo 495 項。程式行為沒有改變。CI 使用的 Rust（1.100）比這台電腦上的版本（1.98）新，因此多出一則新警告；我們在本機安裝了相同版本來確認。我們也在 CI 加了一個步驟：執行測試前，先建置測試要用的模擬伺服器。open-cosmo 的 `clippy.toml` 已與 RPoem 一致：支援的 Rust 版本（1.88），以及「允許在測試中使用 `unwrap`」的設定。
**尚待完成**：只剩在實體 Mac 和 iPhone 上確認（這裡沒有這些裝置）。

### 한국어
**한 일**: RPoem과 open-cosmo의 CI(GitHub 자동 검사)는 60번 넘게 연속으로 실패하고 있었습니다. 원인은 프로그램의 버그가 아니라, 코드 작성 규칙(`rustfmt` 서식과 `clippy` 경고)을 지키지 않은 부분이었습니다. 서식을 맞추고 경고를 하나씩 고친 뒤, 이제 CI가 통과하는 것을 확인했습니다. 테스트는 RPoem 589건, open-cosmo 495건이 모두 통과했습니다. 동작은 바뀌지 않았습니다. CI의 Rust(1.100)가 이 PC의 버전(1.98)보다 새로워서 새 경고가 하나 나왔기 때문에, 같은 버전을 로컬에 설치해 확인했습니다. 또한 테스트에 쓰는 더미 서버를 테스트 전에 먼저 빌드하는 단계를 CI에 추가했습니다. open-cosmo의 `clippy.toml`은 지원하는 Rust 버전(1.88)과 "테스트 안에서는 `unwrap`을 허용"하는 설정을 RPoem과 같게 맞췄습니다.
**남은 일**: 실제 Mac과 iPhone에서 확인하는 일만 남았습니다(여기에는 해당 기기가 없습니다).

### Deutsch
**Was wir getan haben**: Die CI (die automatischen Prüfungen auf GitHub) von RPoem und open-cosmo war mehr als 60-mal in Folge fehlgeschlagen. Ursache war kein Fehler im Programm, sondern Code, der die Stilregeln nicht einhielt (Formatierung mit `rustfmt` und Warnungen von `clippy`). Wir haben den Code formatiert, die Warnungen einzeln behoben und bestätigt, dass die CI jetzt durchläuft. Alle Tests bestehen: 589 in RPoem und 495 in open-cosmo. Das Verhalten ist unverändert. Die CI nutzt eine neuere Rust-Version (1.100) als dieser PC (1.98) und meldete deshalb eine neue Warnung; wir haben dieselbe Version lokal installiert, um sie zu prüfen. Außerdem baut die CI jetzt vor den Tests die dafür nötigen Dummy-Server. In open-cosmo entspricht `clippy.toml` jetzt RPoem: die unterstützte Rust-Version (1.88) und die Einstellung, die `unwrap` in Tests erlaubt.
**Was noch fehlt**: nur die Prüfung auf einem echten Mac und einem echten iPhone (solche Geräte haben wir hier nicht).

### Français
**Ce que nous avons fait** : la CI (les vérifications automatiques de GitHub) de RPoem et d'open-cosmo échouait depuis plus de 60 exécutions consécutives. La cause n'était pas un bogue du programme, mais du code qui ne respectait pas les règles de style (mise en forme `rustfmt` et avertissements `clippy`). Nous avons mis le code en forme, corrigé les avertissements un par un, puis vérifié que la CI passe désormais. Tous les tests passent : 589 dans RPoem et 495 dans open-cosmo. Le comportement n'a pas changé. La CI utilise une version de Rust plus récente (1.100) que ce PC (1.98), ce qui a fait apparaître un nouvel avertissement ; nous avons installé la même version en local pour vérifier. Nous avons aussi ajouté à la CI une étape qui compile, avant les tests, les serveurs factices dont ils ont besoin. Dans open-cosmo, `clippy.toml` est désormais aligné sur RPoem : la version de Rust prise en charge (1.88) et le réglage qui autorise `unwrap` dans les tests.
**Ce qui reste** : uniquement les vérifications sur un vrai Mac et un vrai iPhone (nous n'avons pas ces appareils ici).

### Español
**Qué hicimos**: la CI (las comprobaciones automáticas de GitHub) de RPoem y open-cosmo llevaba más de 60 ejecuciones seguidas fallando. La causa no era un error del programa, sino código que no seguía las reglas de estilo (el formato de `rustfmt` y las advertencias de `clippy`). Dimos formato al código, corregimos las advertencias una por una y comprobamos que la CI ya pasa. Pasan todas las pruebas: 589 en RPoem y 495 en open-cosmo. El comportamiento no ha cambiado. La CI usa una versión de Rust más reciente (1.100) que este PC (1.98) y por eso apareció una advertencia nueva; instalamos la misma versión en local para comprobarlo. También añadimos a la CI un paso que compila, antes de las pruebas, los servidores de prueba que estas necesitan. En open-cosmo, `clippy.toml` ahora coincide con el de RPoem: la versión de Rust admitida (1.88) y el ajuste que permite `unwrap` dentro de las pruebas.
**Lo que falta**: solo las comprobaciones en un Mac y un iPhone reales (aquí no tenemos esos dispositivos).

### Português
**O que fizemos**: a CI (as verificações automáticas do GitHub) do RPoem e do open-cosmo vinha falhando havia mais de 60 execuções seguidas. A causa não era um defeito no programa, e sim código que não seguia as regras de estilo (a formatação do `rustfmt` e os avisos do `clippy`). Formatamos o código, corrigimos os avisos um a um e confirmamos que a CI agora passa. Todos os testes passam: 589 no RPoem e 495 no open-cosmo. O comportamento não mudou. A CI usa uma versão do Rust mais nova (1.100) que a deste PC (1.98), por isso apareceu um aviso novo; instalamos a mesma versão localmente para conferir. Também adicionamos à CI uma etapa que compila, antes dos testes, os servidores de teste de que eles precisam. No open-cosmo, o `clippy.toml` agora segue o do RPoem: a versão do Rust suportada (1.88) e a configuração que permite `unwrap` dentro dos testes.
**O que falta**: apenas as verificações em um Mac e um iPhone de verdade (não temos esses aparelhos aqui).

### Русский
**Что сделано**: CI (автоматические проверки на GitHub) у RPoem и open-cosmo падала более 60 запусков подряд. Причина была не в ошибке программы, а в коде, который не соответствовал правилам оформления (форматирование `rustfmt` и предупреждения `clippy`). Мы отформатировали код, по одному исправили предупреждения и убедились, что теперь CI проходит. Все тесты проходят: 589 в RPoem и 495 в open-cosmo. Поведение программ не изменилось. В CI используется более новая версия Rust (1.100), чем на этом ПК (1.98), поэтому появилось одно новое предупреждение; мы установили ту же версию локально, чтобы проверить. Кроме того, в CI добавлен шаг, который перед тестами собирает нужные им фиктивные серверы. В open-cosmo файл `clippy.toml` теперь совпадает с RPoem: поддерживаемая версия Rust (1.88) и настройка, разрешающая `unwrap` внутри тестов.
**Что осталось**: только проверка на настоящих Mac и iPhone (таких устройств у нас здесь нет).

### العربية
**ما أنجزناه:** ظلّ نظام التكامل المستمر (CI)، أي الفحوص التلقائية على GitHub، في مشروعَي RPoem وopen-cosmo يفشل في أكثر من 60 تشغيلًا متتاليًا. ولم يكن السبب خللًا في البرنامج، بل شيفرةً لا تلتزم بقواعد الأسلوب (تنسيق `rustfmt` وتحذيرات `clippy`). نسّقنا الشيفرة، وأصلحنا التحذيرات واحدًا تلو الآخر، وتأكّدنا من أن فحوص CI تنجح الآن. ونجحت الاختبارات كلها: 589 اختبارًا في RPoem و495 اختبارًا في open-cosmo. ولم يتغيّر سلوك البرنامج. ويستخدم نظام CI إصدارًا أحدث من Rust ‏(1.100) مما على هذا الحاسوب (1.98)، فظهر تحذير جديد واحد؛ لذلك ثبّتنا الإصدار نفسه محليًا للتحقق. وأضفنا كذلك إلى CI خطوة تبني الخوادم التجريبية التي تحتاجها الاختبارات قبل تشغيلها. وأصبح ملف `clippy.toml` في open-cosmo مطابقًا لما في RPoem: إصدار Rust المدعوم (1.88)، والإعداد الذي يسمح باستخدام `unwrap` داخل الاختبارات.
**ما تبقّى:** التحقق على جهازَي Mac وiPhone حقيقيين فقط (لا تتوفر لدينا هذه الأجهزة هنا).

### فارسی
**کاری که انجام دادیم:** CI (بررسی‌های خودکار GitHub) در RPoem و open-cosmo در بیش از ۶۰ اجرای پیاپی شکست خورده بود. علت، خطا در برنامه نبود؛ بخش‌هایی از کد قواعد نگارش (قالب‌بندی `rustfmt` و هشدارهای `clippy`) را رعایت نمی‌کردند. کد را قالب‌بندی کردیم، هشدارها را یکی‌یکی رفع کردیم و مطمئن شدیم که CI اکنون موفق است. همهٔ آزمون‌ها موفق‌اند: ۵۸۹ آزمون در RPoem و ۴۹۵ آزمون در open-cosmo. رفتار برنامه تغییری نکرده است. CI از نسخهٔ جدیدتری از Rust (۱.۱۰۰) نسبت به این رایانه (۱.۹۸) استفاده می‌کند و به همین دلیل یک هشدار تازه نشان داد؛ برای بررسی، همان نسخه را روی رایانهٔ خودمان نصب کردیم. همچنین گامی به CI افزودیم که پیش از اجرای آزمون‌ها، سرورهای آزمایشیِ موردنیاز آن‌ها را می‌سازد. فایل `clippy.toml` در open-cosmo اکنون با RPoem یکسان است: نسخهٔ پشتیبانی‌شدهٔ Rust (۱.۸۸) و تنظیمی که استفاده از `unwrap` را درون آزمون‌ها مجاز می‌کند.
**آنچه مانده است:** فقط بررسی روی Mac و iPhone واقعی (این دستگاه‌ها را اینجا نداریم).


## 2026-11-23 追記: Tomcat相当の層・Apache/nginxの背後での運用 / Tomcat-like layer and running behind Apache/nginx
**日本語**: open-web-server(Apache相当)とRPoRea(Tomcat相当)をセットで使いつつ、本物のApache・nginxの背後にも置けるようにした。`rporea::behind_proxy`(`Cidr`・`resolve`・`strip_prefix`)が、信頼プロキシからの `X-Forwarded-*` だけを信じて本当のクライアントIP・https・ホスト・URL接頭辞を解決する(単体試験6件成功、なりすまし・不正値・`..` の拒否を含む)。設定例は [`docs/BEHIND-APACHE-NGINX.md`](docs/BEHIND-APACHE-NGINX.md)。**未了**: `serve` への自動組み込み、実Apache/nginxでの通し試験、WebSocket/h2c、`open-runo-appserver` との接続。
**English**: open-web-server (Apache-like) and RPoRea (Tomcat-like) work as a set and RPoRea can also run behind a real Apache or nginx. `rporea::behind_proxy` (`Cidr`, `resolve`, `strip_prefix`) trusts `X-Forwarded-*` only from trusted proxies to resolve the real client IP, https, host and URL prefix (6 unit tests pass, including spoofing, malformed values and `..`). Examples: [`docs/BEHIND-APACHE-NGINX.md`](docs/BEHIND-APACHE-NGINX.md). **Open**: automatic wiring into `serve`, an end-to-end run with real Apache/nginx, WebSocket/h2c, and linking with `open-runo-appserver`.

## 2026-11-24 追記: behind_proxy の境界試験(自動の小さな保守) / behind_proxy edge-case tests (small automated maintenance)
- **日本語**: `rporea::behind_proxy` に、IPv6 のクライアント、全ホップが信頼プロキシのとき最左がクライアントになること、`X-Forwarded-Proto: https, http` は先頭を採用、空の `X-Forwarded-Host` は `Host` へ戻ること、危険な接頭辞(空白・`\`・`..`・タブ・`/` のみ)が捨てられることの試験を足しました(コードの動作は変更なし)。兄弟リポジトリが欠けた環境のため、このモジュールだけを `rustc --test` で単独実行し7件成功を確認しました(`cargo test --workspace` は未実行)。未了: `serve` への自動組み込み、実 Apache/nginx での通し試験。日本語と英語のみ書き、ほかの言語の訳は作っていません(ネイティブ確認前の扱いのまま)。
- **English**: I added tests to `rporea::behind_proxy` for an IPv6 client, the leftmost entry being the client when every hop is trusted, `X-Forwarded-Proto: https, http` using the first value, an empty `X-Forwarded-Host` falling back to `Host`, and unsafe prefixes (spaces, `\`, `..`, tab, bare `/`) being dropped. No behavior changed. Because sibling repos were missing here, I ran only this module with `rustc --test` (7 pass); `cargo test --workspace` was not run. Still open: wiring into `serve` and an end-to-end run with real Apache/nginx. Only Japanese and English were written; no other translations were produced (they remain not native-checked).

## 2026-11-24 追記: Cidr の解析と接頭辞の境界試験(自動の小さな保守) / Cidr parsing and prefix edge tests (small automated maintenance)
- **日本語**: `rporea::behind_proxy` に、IPv6 の CIDR の一致/不一致、`0.0.0.0/0` が IPv6 を含まないこと、不正な入力(空・`abc`・`/x`・`::1/129`・`/-1`)の拒否、前後の空白の許容、`strip_prefix` の末尾スラッシュと共有接頭辞の試験を足しました(コードの動作は変更なし)。兄弟リポジトリが欠けた環境のため、このモジュールだけを `rustc --test` で単独実行し8件成功を確認しました(`cargo test --workspace` は未実行)。未了: `serve` への自動組み込み、実 Apache/nginx での通し試験。日本語と英語のみ書き、ほかの言語の訳は作っていません(ネイティブ確認前の扱いのまま)。
- **English**: I added tests to `rporea::behind_proxy` for IPv6 CIDR match and mismatch, `0.0.0.0/0` not covering IPv6, rejection of bad input (empty, `abc`, `/x`, `::1/129`, `/-1`), tolerance of surrounding spaces, and `strip_prefix` with a trailing slash and a merely shared prefix. No behavior changed. Because sibling repos were missing here, I ran only this module with `rustc --test` (8 pass); `cargo test --workspace` was not run. Still open: wiring into `serve` and an end-to-end run with real Apache/nginx. Only Japanese and English were written; no other translations were produced (they remain not native-checked).

## 2026-11-24 追記: behind_proxy の信頼境界の試験(自動の小さな保守) / behind_proxy trust-boundary test (small automated maintenance)
- **日本語**: `rporea::behind_proxy` に、信頼できない接続元では `X-Forwarded-*` がすべて無視されること、`X-Forwarded-For` は右から辿って最初の信頼できない転送元で止まること、`X-Forwarded-Proto: HTTPS` の大文字小文字を区別しないこと、入れ子の接頭辞(`/a/b/`→`/a/b`)が保たれることの試験を足しました(コードの動作は変更なし。`cargo test -p rporea behind_proxy` 9件成功)。未了: `serve` への自動組み込み、実 Apache/nginx での通し試験。
- **English**: I added a test to `rporea::behind_proxy` showing that an untrusted peer has every `X-Forwarded-*` header ignored, that `X-Forwarded-For` is walked from the right and stops at the first untrusted hop, that `X-Forwarded-Proto: HTTPS` is case-insensitive, and that a nested prefix (`/a/b/` becomes `/a/b`) is kept. No behavior changed. `cargo test -p rporea behind_proxy`: 9 pass. Still open: wiring into `serve` and an end-to-end run with real Apache/nginx.
- AI-translated and AI-reviewed for native fluency (English); not yet checked by a human native speaker.

## 2026-11-25 現況・未了 / Status and open items

### 日本語

現状: RPoem と Reaxt を合わせたもの(Rust 基本、C ABI あり)。最近は behind_proxy(信頼するプロキシの X-Forwarded-* とパス接頭辞)と Apache・nginx の手引きを追加し、信頼しない接続元・IPv6・プロトコルの大文字小文字・入れ子の接頭辞などの試験を足した。残り: Mac・iPhone の実機での確認(ここには実機がありません)。翻訳: AI 翻訳(ja/en 以外)、ネイティブの確認はまだです。

### English

Status: RPoem and Reaxt combined (Rust first, with a C ABI). Recently behind_proxy (trusted X-Forwarded-* headers and path prefix) and an Apache/nginx guide were added, with tests for untrusted peers, IPv6, protocol case and nested prefixes. Open: checks on a real Mac and iPhone (no such devices here). Translations: AI-translated (other than ja/en), not yet checked by native speakers.

## 2026-11-25 追記: behind_proxy のヘッダー無し・不正ホップの試験(自動の小さな保守) / behind_proxy no-header and garbage-hop test (small automated maintenance)
- **日本語**: `rporea::behind_proxy` に、信頼プロキシでも転送ヘッダーが無ければ接続元自身がクライアント(http・`Host` 維持)になること、`X-Forwarded-For` の不正な値が左にあっても良い転送元に届かないこと、右隣が不正なら接続元を保つこと、`strip_prefix` が語の途中で切らないことの試験を足しました(動作変更なし)。兄弟リポジトリが欠けた環境のため `rustc --test` で単独実行し10件成功(`cargo test --workspace` は未実行)。日本語と英語のみ書き、ほかの言語の訳は作っていません(ネイティブ確認前の扱いのまま)。
- **English**: I added tests to `rporea::behind_proxy`: a trusted peer with no forwarded headers is itself the client (http, `Host` kept); a garbage `X-Forwarded-For` entry left of a good hop is never reached; a garbage entry right next to the proxy keeps the peer; and `strip_prefix` does not cut inside a path segment. No behavior changed. Sibling repos are missing here, so I ran the module alone with `rustc --test` (10 pass); `cargo test --workspace` was not run. Only Japanese and English were written; no other translations were produced (they remain not native-checked).
<!-- directive-20261125-1130 -->
## 2026-11-25 指示(11:30 まで確認不要) / Directive (no confirmation until 11:30)
**日本語**: 2026-11-25 11:30 まで、未了は確認なしで完成まで自動で進める。需要が少ない・必要性が低いと判断される、あるいは1から大規模に作り直す必要があっても、別の方式で済ませず、正面から作り直す。同時に開発する対象: COBOL_to・Java_to・RFastAPI・2RFastAPI(他の言語・フレームワークから RFastAPI 互換へ。Node.js・TypeScript は例外的に選べ、選ばない選択も可能)・RMojo・RPoRea(RPoem と Reaxt の統合)・2RPoRea(他の言語・フレームワークから RPoRea へ)・Reaxt(React+Next.js+ Nest.js の統合)。1つ変えたら他を確認し、README・CLAUDE・PORTING・POLICY を日英で同じ日に更新する。
**English**: Until 2026-11-25 11:30, carry unfinished work through to completion automatically without asking. Even if demand looks low or a large from-scratch rewrite is needed, do not substitute another approach; do the real work. Developed together: COBOL_to, Java_to, RFastAPI, 2RFastAPI (converts other languages and frameworks to RFastAPI-compatible code; Node.js and TypeScript are an optional exception and choosing neither is allowed), RMojo, RPoRea (RPoem and Reaxt integrated), 2RPoRea (converts other languages and frameworks to RPoRea) and Reaxt (React + Next.js + Nest.js integrated). When one changes, check the others and update README, CLAUDE, PORTING and POLICY in Japanese and English the same day.

<!-- directive-20261125-mojo -->
## 2026-11-25 追記: RFastAPI は Mojo から使えること / Addendum: RFastAPI must be usable from Mojo
**日本語**: RFastAPI は **Mojo から使用できる仕様**を保つ(Python 構文・Rust 実装・Mojo 対応、Windows では RMojo の `compat/wsl-bridge` 経由で WSL 上の Mojo を使う)。2RFastAPI の変換結果も Mojo から使えること。現状: `mojo/` は参照実装で、段階B・Cのサーバーは実験的。Mojo からの呼び出しの実機確認は、確認済みの範囲だけを「確認済み」と書く。11:30 まで確認なしで自動で進める。
**English**: RFastAPI keeps the **specification of being usable from Mojo** (Python syntax, Rust core, Mojo support; on Windows the real Mojo in WSL is driven through RMojo's `compat/wsl-bridge`). Output of 2RFastAPI must be usable from Mojo too. Current state: `mojo/` is a reference implementation and its stage B/C servers are experimental. Only what was actually run is called "verified". Continue automatically without asking until 11:30.

## 2026-11-25 追記: behind_proxy の多段転送とホスト一覧の試験(自動の小さな保守) / behind_proxy multi-hop and host-list test (small automated maintenance)
- **日本語**: `rporea::behind_proxy` に、`X-Forwarded-For` に信頼できる中継が複数並ぶとき右から読み飛ばして最初の信頼できない転送元をクライアントとすること、`X-Forwarded-Host` に複数の値があれば先頭を使うこと、`strip_prefix` で接頭辞と同じパスが `/` になることの試験を足しました(動作変更なし。`cargo test -p rporea behind_proxy` 11件成功)。未了: `serve` への自動組み込み、実 Apache/nginx での通し試験。
- **English**: I added a test to `rporea::behind_proxy`: when several trusted relays sit in `X-Forwarded-For`, they are skipped from the right and the first untrusted hop is the client; with several `X-Forwarded-Host` values the first is used; and `strip_prefix` turns a path equal to the prefix into `/`. No behavior changed. `cargo test -p rporea behind_proxy`: 11 pass. Still open: wiring into `serve` and an end-to-end run with real Apache/nginx.
- English: AI-translated and AI-reviewed for native fluency; not yet checked by a human native speaker.
## 2026-11-25 追記: 実際の nginx と Apache を前に置いた試験 / Real nginx and Apache in front of RPoRea
**日本語**: WSL(Ubuntu-24.04)に nginx と Apache(mod_proxy)を入れ、127.0.0.1 だけで待ち受けて RPoRea の `hello` と、ヘッダーを返す試験用サーバーの前に置きました(`scripts-proxy-test.sh`)。両方とも `/app/` が 200 で「Hello from RPoRea」、`/echo/x/y` ではパスが `/x/y` に切り取られ、`X-Forwarded-For` が「元の値, 127.0.0.1」と追記され、`X-Forwarded-Prefix` が付き、Host が保たれることを確認しました(nginx は `$host`、Apache は `ProxyPreserveHost On`)。未了: `behind_proxy` を `serve` へ組み込む、WebSocket・h2c の転送試験、https 終端の `X-Forwarded-Proto` の実確認。
**English**: nginx and Apache (mod_proxy) were installed in WSL (Ubuntu-24.04), bound to 127.0.0.1 only, in front of RPoRea's `hello` and a header-echo test backend (`scripts-proxy-test.sh`). On both, `/app/` returns 200 with "Hello from RPoRea"; on `/echo/x/y` the path is stripped to `/x/y`, `X-Forwarded-For` is appended ("original, 127.0.0.1"), `X-Forwarded-Prefix` is set and Host is preserved (nginx `$host`, Apache `ProxyPreserveHost On`). Open: wire `behind_proxy` into `serve`, WebSocket/h2c forwarding tests, and a real `X-Forwarded-Proto` check behind TLS termination.

## Versionless API の方針 / Versionless API policy (2026-11-25)
**日本語**: このリポジトリのAPIは **Versionless**(URL・パッケージ名に `v1` 等を付けず、互換性を壊さず足すだけで進化させる)。欄は足すだけ・足す欄は省略可能・知らない欄は無視・名前変更は新名を足して旧を非推奨に(期限は既定で6か月以上、使用0を確認してから削除)・enumは未知の値を許容・安全上の緊急修正は例外。既存の `.v1` は呼び出し側を壊さないよう当面残し、版なしの別名を追加して段階的に畳む。詳細・出典は [`runo/API-POLICY.md`](https://github.com/aon-co-jp/runo/blob/main/API-POLICY.md) 末尾。適用はこれから順に行う。
**English**: This repository's APIs are **Versionless**: no `v1` in URLs or package names; evolve by adding only, without breaking compatibility. Only add fields, new fields are optional, ignore unknown fields, rename by adding the new name and deprecating the old (default deadline 6 months or more, remove only after confirming zero use), tolerate unknown enum values, emergency security fixes are the exception. Existing `.v1` names stay for now so callers do not break; a versionless alias is added and `.v1` is retired in stages. Details and sources: the end of [`runo/API-POLICY.md`](https://github.com/aon-co-jp/runo/blob/main/API-POLICY.md). Rollout is step by step.

## API 方針: REST 全廃・gRPC / Connect へ
**日本語**: このリポジトリでは **REST API を新規に作らない**。ブラウザ・`curl` から呼ぶ API は **Connect の単純呼び出し**(`POST /<パッケージ>.<Service>/<Method>`、`content-type: application/json`)、サービス間は **gRPC / gRPC-web**。GraphQL は読み取り専用。既存の REST は触るときに移し、移したら旧経路は消す。JSON は RJSON(`from_str_secure` / `parse_secure`)で読む。例外は相手の規格が形を決めるもの(ACME、OAuth/OIDC のコールバック、第三者の Webhook、ヘルスチェック、静的ファイル、OTLP)のみ。迷ったら Connect。正本は [`runo/API-POLICY.md`](https://github.com/aon-co-jp/runo/blob/main/API-POLICY.md)。
**English**: This repository **does not add new REST APIs**. APIs called from browsers or `curl` use **Connect unary calls** (`POST /<package>.<Service>/<Method>`, `content-type: application/json`); service-to-service calls use **gRPC / gRPC-web**. GraphQL is read-only. Existing REST is migrated when touched and the old route is removed. Read JSON with RJSON (`from_str_secure` / `parse_secure`). Exceptions are only shapes dictated by someone else's standard (ACME, OAuth/OIDC callbacks, third-party webhooks, health checks, static files, OTLP). When in doubt, use Connect. Source of truth: the link above.

## 2026-11-25 追記: IPv4射影IPv6の信頼プロキシ判定を修正(自動の小さな保守) / IPv4-mapped IPv6 peer fix (small automated maintenance)
- **日本語**: `rporea::behind_proxy::Cidr::contains` が、デュアルスタックのソケットが報告する `::ffff:127.0.0.1` を IPv4 の信頼CIDR(`127.0.0.1`・`10.0.0.0/8`)と照合できず、信頼プロキシ配下でも `X-Forwarded-*` が無視される不具合を、`to_canonical()` で直しました(`::ffff:127.0.0.2` は拒否のまま)。試験を1件足し、兄弟リポジトリ(open-web-server)が欠けた環境のためこのモジュールだけを `rustc --test` で単独実行して12件成功(`cargo test --workspace` は未実行)。未了: `serve` への自動組み込み、WebSocket/h2c の転送試験。今回は日本語と英語のみ書き、ほかの言語の訳は作っていません(ネイティブ確認前の扱いのまま)。
- **English**: `Cidr::contains` in `rporea::behind_proxy` could not match `::ffff:127.0.0.1`, which a dual-stack socket reports for an IPv4 peer, against IPv4 trusted CIDRs (`127.0.0.1`, `10.0.0.0/8`), so `X-Forwarded-*` was ignored even behind a trusted proxy. Fixed with `to_canonical()` (`::ffff:127.0.0.2` is still rejected). One test added; because the sibling repo open-web-server is missing here, I ran only this module with `rustc --test` (12 pass); `cargo test --workspace` was not run. Still open: wiring into `serve` and WebSocket/h2c forwarding tests. Only Japanese and English were written this time; no other translations were produced (they remain not native-checked).

## 2026-11-25 追記: behind_proxy の IPv4射影ホップと http の試験(自動の小さな保守) / Mapped-hop and plain-http test (small automated maintenance)
- **日本語**: `rporea::behind_proxy` に、`X-Forwarded-For` 内の IPv4射影IPv6(`::ffff:10.0.0.5`)の信頼ホップを読み飛ばして左のクライアントを採ること、`X-Forwarded-Proto: http` は https にならないこと、空の `X-Forwarded-For` は接続元を保つことの試験を足しました(動作変更なし)。兄弟リポジトリが欠けた環境のため `rustc --test` で単独実行し13件成功(`cargo test --workspace` は未実行)。日本語と英語のみ書き、ほかの言語の訳は作っていません(ネイティブ確認前の扱いのまま)。
- **English**: Added a `behind_proxy` test: a trusted IPv4-mapped IPv6 hop (`::ffff:10.0.0.5`) in `X-Forwarded-For` is skipped and the client to its left is used; `X-Forwarded-Proto: http` stays non-https; an empty `X-Forwarded-For` keeps the peer. No behavior changed. Sibling repos are missing here, so I ran the module with `rustc --test` (13 pass); `cargo test --workspace` was not run. Only Japanese and English were written; no other translations (still not native-checked).

## 2026-11-25 追記: behind_proxy の空の信頼リストと空白ヘッダーの試験(自動の小さな保守) / Empty trust list and blank-header test (small automated maintenance)
- **日本語**: `rporea::behind_proxy` に、信頼プロキシが空ならループバックの接続元でも通常のクライアント扱い(`X-Forwarded-*` を無視)になること、空白だけの `X-Forwarded-Host` は `Host` に戻ること、空白だけの接頭辞は空のままであることの試験を足しました(動作変更なし。`cargo test -p rporea behind_proxy` 14件成功)。未了: `serve` への自動組み込み、WebSocket/h2c の転送試験。日本語と英語のみ書き、ほかの言語の訳は作っていません(ネイティブ確認前の扱いのまま)。
- **English**: I added a test to `rporea::behind_proxy`: with an empty trust list even a loopback peer is an ordinary client (`X-Forwarded-*` ignored); a blank `X-Forwarded-Host` falls back to `Host`; a blank prefix stays empty. No behavior changed. `cargo test -p rporea behind_proxy`: 14 pass. Still open: wiring into `serve` and WebSocket/h2c forwarding tests. Only Japanese and English were written; no other translations were produced (they remain not native-checked).

## 2026-11-25 追記: behind_proxy のCIDR境界・接頭辞境界の試験(自動の小さな保守) / CIDR and prefix boundary test (small automated maintenance)
- **日本語**: `rporea::behind_proxy` に、`/33` の拒否、`/32` の完全一致、`::/0` が IPv6 全体に一致すること、`strip_prefix` の空パス・末尾スラッシュ・語途中の非切断の試験を足しました(動作変更なし)。兄弟リポジトリが欠けた環境のため `rustc --test` で単独実行し15件成功(`cargo test --workspace` は未実行)。日本語と英語のみ書き、ほかの言語の訳は作っていません(ネイティブ確認前の扱いのまま)。
- **English**: Added a `behind_proxy` test: `/33` rejected, `/32` exact match, `::/0` matches all IPv6, and `strip_prefix` for an empty path, a trailing slash, and no cut inside a segment. No behavior changed. Sibling repos are missing here, so I ran the module with `rustc --test` (15 pass); `cargo test --workspace` was not run. Only Japanese and English were written; no other translations (still not native-checked).
## 2026-11-25 追記: behind_proxy のホスト無し・角括弧IPv6の試験(自動の小さな保守) / No-host and bracketed-IPv6 test (small automated maintenance)
- **日本語**: `rporea::behind_proxy` に、`Host` も `X-Forwarded-Host` も無いとき `host` が `None` になること、`X-Forwarded-For` の角括弧つきIPv6(`[2001:db8::1]`)は不正値として扱い接続元を保つことの試験を足しました(動作変更なし。`cargo test -p rporea behind_proxy` 16件成功)。未了: `serve` への自動組み込み、WebSocket/h2c の転送試験。
- **English**: I added a test to `rporea::behind_proxy`: with neither `Host` nor `X-Forwarded-Host`, `host` is `None`; a bracketed IPv6 literal (`[2001:db8::1]`) in `X-Forwarded-For` is treated as invalid and the peer is kept. No behavior changed. `cargo test -p rporea behind_proxy`: 16 pass. Still open: wiring into `serve` and WebSocket/h2c forwarding tests.
- English: AI-translated and AI-reviewed for native fluency; not yet checked by a human native speaker.

## 2026-11-25 追記: behind_proxy の末尾カンマ・重複スラッシュの試験(自動の小さな保守) / Trailing-comma and repeated-slash test (small automated maintenance)
- **日本語**: `rporea::behind_proxy` に、`X-Forwarded-For` の末尾カンマ(空の最後のホップ)は不正値として接続元を保つこと、前後の空白は許容されること、`X-Forwarded-Prefix` の `//app//` が `/app` になることの試験を足しました(動作変更なし)。兄弟リポジトリが欠けた環境のため `rustc --test` で単独実行し17件成功(`cargo test --workspace` は未実行)。日本語と英語のみ書き、ほかの言語の訳は作っていません(ネイティブ確認前の扱いのまま)。
- **English**: Added a `behind_proxy` test: a trailing comma in `X-Forwarded-For` (an empty last hop) is garbage and keeps the peer, surrounding spaces are tolerated, and `//app//` in `X-Forwarded-Prefix` becomes `/app`. No behavior changed. Sibling repos are missing here, so I ran the module with `rustc --test` (17 pass); `cargo test --workspace` was not run. Only Japanese and English were written; no other translations (still not native-checked).

## 2026-11-25 追記: behind_proxy のホスト(ポート付き)の試験(自動の小さな保守) / Host-with-port test (small automated maintenance)
- **日本語**: `rporea::behind_proxy` に、`X-Forwarded-Host` のポート付きの値が `Host` より優先されてそのまま保たれること、無ければ `Host`(ポート付き)を使うこと、信頼できない接続元では転送ホストを使わないことの試験を足しました(動作変更なし)。兄弟リポジトリが欠けた環境のため `rustc --test` で単独実行し18件成功(`cargo test --workspace` は未実行)。日本語と英語のみ書き、ほかの言語の訳は作っていません(ネイティブ確認前の扱いのまま)。
- **English**: Added a `behind_proxy` test: a port in `X-Forwarded-Host` is kept verbatim and wins over `Host`; without it `Host` (with port) is used; an untrusted peer never gets the forwarded host. No behavior changed. Sibling repos are missing here, so I ran the module with `rustc --test` (18 pass); `cargo test --workspace` was not run. Only Japanese and English were written; no other translations (still not native-checked).

## 2026-11-25 追記: behind_proxy の https・接頭辞の信頼境界の試験(自動の小さな保守) / https and prefix trust-boundary test (small automated maintenance)
- **日本語**: `rporea::behind_proxy` に、信頼できない接続元は `X-Forwarded-Proto: https` や `X-Forwarded-Prefix` を名乗れないこと、信頼プロキシでも空の `X-Forwarded-Proto` は http になることの試験を足しました(動作変更なし)。兄弟リポジトリが欠けた環境のため `rustc --test` で単独実行し19件成功(`cargo test --workspace` は未実行)。日本語と英語のみ書き、ほかの言語の訳は作っていません(ネイティブ確認前の扱いのまま)。
- **English**: Added a `behind_proxy` test: an untrusted peer cannot claim https or a mount prefix, and a trusted proxy with an empty `X-Forwarded-Proto` is plain http. No behavior changed. Sibling repos are missing here, so I ran the module with `rustc --test` (19 pass); `cargo test --workspace` was not run. Only Japanese and English were written; no other translations (still not native-checked).

## 2026-11-25 追記: behind_proxy の X-Forwarded-Proto の試験(自動の小さな保守) / X-Forwarded-Proto test (small automated maintenance)
- **日本語**: `rporea::behind_proxy` に、`X-Forwarded-Proto` は先頭の値だけを見ること(`http, https` は https にならない)、前後の空白と大文字小文字は許容すること、`wss` や空の値は https として扱わないことの試験を足しました(動作変更なし。`cargo test -p rporea behind_proxy` 19件成功)。未了: `serve` への自動組み込み、WebSocket/h2c の転送試験。
- **English**: I added a test to `rporea::behind_proxy`: only the first `X-Forwarded-Proto` value counts (`http, https` is not https), surrounding spaces and letter case are tolerated, and `wss` or an empty value is never treated as https. No behavior changed. `cargo test -p rporea behind_proxy`: 19 pass. Still open: wiring into `serve` and WebSocket/h2c forwarding tests.
- English: AI-translated and AI-reviewed for native fluency; not yet checked by a human native speaker.

## 2026-11-25 追記: behind_proxy の IPv6 CIDR 境界と接頭辞のドットの試験(自動の小さな保守) / IPv6 CIDR boundary and dotted-prefix test (small automated maintenance)
- **日本語**: `rporea::behind_proxy` に、`/64` の IPv6 CIDR の境界(内側の端は一致、次の /64 は不一致)、IPv6 の信頼プロキシ配下で IPv6 のクライアントを採ること、接頭辞の単独のドット(`/app.v1/`)は許容し `..` だけ拒否することの試験を足しました(動作変更なし)。兄弟リポジトリが欠けた環境のため `rustc --test` で単独実行し22件成功(`cargo test --workspace` は未実行)。日本語と英語のみ書き、ほかの言語の訳は作っていません(ネイティブ確認前の扱いのまま)。
- **English**: Added a `behind_proxy` test: the edges of a `/64` IPv6 CIDR (last address inside matches, next /64 does not), an IPv6 client taken behind an IPv6 trusted proxy, and a single dot in a prefix (`/app.v1/`) kept while only `..` is rejected. No behavior changed. Sibling repos are missing here, so I ran the module alone with `rustc --test` (21 pass); `cargo test --workspace` was not run. Only Japanese and English were written; no other translations (still not native-checked).
## 2026-11-25 追記: behind_proxy の接頭辞リストとCIDR空白の試験(自動の小さな保守) / Prefix-list and CIDR-space test (small automated maintenance)
- **日本語**: `rporea::behind_proxy` に、`X-Forwarded-Prefix` が空白つきのカンマ区切り(`/a, /b`)なら捨てられること、大文字小文字は保たれること、CIDR の前後・スラッシュ周りの空白は許容され、空白だけ・`10.0.0.0/` は不正になることの試験を足しました(動作変更なし。`cargo test -p rporea behind_proxy` 22件成功)。未了: `serve` への自動組み込み、WebSocket/h2c の転送試験。
- **English**: I added a test to `rporea::behind_proxy`: an `X-Forwarded-Prefix` that is a comma list with a space (`/a, /b`) is dropped, letter case is kept, spaces around a CIDR and around its slash are tolerated, and a blank string or `10.0.0.0/` is invalid. No behavior changed. `cargo test -p rporea behind_proxy`: 22 pass. Still open: wiring into `serve` and WebSocket/h2c forwarding tests.
- English: AI-translated and AI-reviewed for native fluency; not yet checked by a human native speaker.

## 2026-11-25 追記: behind_proxy の左側の偽装エントリと射影IPv6クライアントの試験(自動の小さな保守) / Forged left entry and mapped-client test (small automated maintenance)
- **日本語**: `rporea::behind_proxy` に、`X-Forwarded-For` の左側に利用者が付けた偽の値(`9.9.9.9, 1.2.3.4`)があっても本当のクライアント(`1.2.3.4`)が採られること、信頼できない IPv4射影IPv6(`::ffff:203.0.113.7`)のクライアントはそのまま返ることの試験を足しました(動作変更なし)。兄弟リポジトリが欠けた環境のため `rustc --test` で単独実行し23件成功(`cargo test --workspace` は未実行)。日本語と英語のみ書き、ほかの言語の訳は作っていません(ネイティブ確認前の扱いのまま)。
- **English**: Added a `behind_proxy` test: a forged entry to the left of the real client in `X-Forwarded-For` (`9.9.9.9, 1.2.3.4`) does not win, and an untrusted IPv4-mapped IPv6 client is returned as sent. No behavior changed. Sibling repos are missing here, so I ran the module with `rustc --test` (23 pass); `cargo test --workspace` was not run. Only Japanese and English were written; no other translations (still not native-checked).
## 2026-11-25 追記: behind_proxy の IPv4射影IPv6 CIDR を正規化(自動の小さな保守) / IPv4-mapped IPv6 CIDR normalised (small automated maintenance)
- **日本語**: 信頼プロキシの設定に `::ffff:10.0.0.0/104` のような IPv4射影IPv6の CIDR を書いても、IPv4 の `10.0.0.0/8` と同じに扱うようにしました(`Cidr::parse`)。これまでは接続元の側だけ正規化していたため、この書き方では一致しませんでした。試験を1件足し `cargo test -p rporea behind_proxy` 24件成功。未了: `serve` への自動組み込み、WebSocket/h2c の転送試験。
- **English**: A trusted-proxy CIDR written as IPv4-mapped IPv6 (such as `::ffff:10.0.0.0/104`) is now treated the same as the plain IPv4 `10.0.0.0/8` (`Cidr::parse`). Before, only the peer address was normalised, so this spelling never matched. One test added; `cargo test -p rporea behind_proxy`: 24 pass. Still open: wiring into `serve` and WebSocket/h2c forwarding tests.
- AI-translated and AI-reviewed for native fluency (English); not yet checked by a human native speaker.

## 2026-11-25 追記: behind_proxy の IPv4射影IPv6 CIDR(/96・/128)の試験(自動の小さな保守) / Mapped CIDR /96 and /128 test (small automated maintenance)
- **日本語**: `rporea::behind_proxy` に、`::ffff:0.0.0.0/96` が全IPv4に一致しIPv6には一致しないこと、`::ffff:10.0.0.5/128` が単一のIPv4ホストに一致することの試験を足しました(動作変更なし)。兄弟リポジトリが欠けた環境のため `rustc --test` で単独実行し25件成功(`cargo test --workspace` は未実行)。日本語と英語のみ書き、ほかの言語の訳は作っていません(ネイティブ確認前の扱いのまま)。
- **English**: Added a `behind_proxy` test: `::ffff:0.0.0.0/96` matches every IPv4 address but no IPv6, and `::ffff:10.0.0.5/128` matches a single IPv4 host. No behavior changed. Sibling repos are missing here, so I ran the module with `rustc --test` (25 pass); `cargo test --workspace` was not run. Only Japanese and English were written; no other translations (still not native-checked).

## 2026-11-26 追記: behind_proxy のポート付き・ゾーン付きの転送元の試験(自動の小さな保守) / Port-and-zone XFF entry test (small automated maintenance)
- **日本語**: `rporea::behind_proxy` に、`X-Forwarded-For` のポート付き(`1.2.3.4:5678`)・ゾーン付きIPv6(`fe80::1%eth0`)・`unknown`・空白だけの値は不正として接続元を保つこと、左に良い値があっても不正な右側で止まることの試験を足しました(動作変更なし)。兄弟リポジトリが欠けた環境のため `rustc --test` で単独実行し26件成功(`cargo test --workspace` は未実行)。日本語と英語のみ書き、ほかの言語の訳は作っていません(ネイティブ確認前の扱いのまま)。
- **English**: Added a `behind_proxy` test: an `X-Forwarded-For` entry with a port (`1.2.3.4:5678`), a zoned IPv6 (`fe80::1%eth0`), `unknown` or only spaces is garbage and keeps the peer, and a good entry to the left of a bad one is never reached. No behavior changed. Sibling repos are missing here, so I ran the module alone with `rustc --test` (26 pass); `cargo test --workspace` was not run. Only Japanese and English were written; no other translations (still not native-checked).

## 2026-11-26 追記: behind_proxy のデュアルスタック接続元の通し試験(自動の小さな保守) / Dual-stack peer end-to-end test (small automated maintenance)
- **日本語**: `rporea::behind_proxy::resolve` に、デュアルスタックのソケットが報告する `::ffff:127.0.0.1` の接続元が、信頼プロキシとして通しで認められ `X-Forwarded-*` が使われること、信頼されない射影接続元ではヘッダーが無視されることの試験を足しました(動作変更なし。`cargo test -p rporea behind_proxy` 27件成功)。未了: `serve` への自動組み込み、WebSocket/h2c の転送試験。
- **English**: I added a test to `rporea::behind_proxy::resolve`: a peer reported as `::ffff:127.0.0.1` by a dual-stack socket is trusted end to end and its `X-Forwarded-*` headers are used, while an untrusted mapped peer has them ignored. No behavior changed. `cargo test -p rporea behind_proxy`: 27 pass. Still open: wiring into `serve` and WebSocket/h2c forwarding tests.
- AI-written English, re-read as a careful editor; not yet checked by a human native speaker.

## 2026-11-26 追記: behind_proxy のIPv6表記ゆれと /0 CIDR の試験(自動の小さな保守) / IPv6 spelling and /0 CIDR test (small automated maintenance)
- **日本語**: `rporea::behind_proxy` に、`X-Forwarded-For` の大文字・ゼロ展開形のIPv6が圧縮形と同じアドレスとして読まれること、`0.0.0.0/0` が全IPv4に一致しIPv6には一致しないこと、`::1` の /128 が自分だけに一致することの試験を足しました(動作変更なし)。兄弟の open-web-server が欠けた環境のため `rustc --test` で単独実行し28件成功(`cargo test --workspace` は未実行)。日本語と英語のみ書き、ほかの言語の訳は作っていません(ネイティブ確認前の扱いのまま)。
- **English**: Added a `behind_proxy` test: uppercase and zero-expanded IPv6 in `X-Forwarded-For` parse to the same address as the compressed form, `0.0.0.0/0` matches every IPv4 but no IPv6, and the `::1` /128 matches only itself. No behavior changed. The sibling open-web-server is missing here, so I ran the module alone with `rustc --test` (28 pass); `cargo test --workspace` was not run. Only Japanese and English were written; no other translations (still not native-checked).
## 2026-11-26 追記: behind_proxy の短い射影IPv6 CIDR の試験(自動の小さな保守) / Short mapped-CIDR test (small automated maintenance)
- **日本語**: `rporea::behind_proxy` に、`::ffff:10.0.0.0/64` のように射影接頭辞(96ビット)より短い CIDR は通常のIPv6範囲のままで、IPv4 の接続元には一致しないことの試験を足しました(動作変更なし。`cargo test -p rporea behind_proxy` 28件成功)。未了: `serve` への自動組み込み、WebSocket/h2c の転送試験。
- **English**: I added a test to `rporea::behind_proxy`: a CIDR shorter than the 96-bit mapped prefix, such as `::ffff:10.0.0.0/64`, stays a plain IPv6 range and never matches an IPv4 peer. No behavior changed. `cargo test -p rporea behind_proxy`: 28 pass. Still open: wiring into `serve` and WebSocket/h2c forwarding tests.
- AI-translated and AI-reviewed for native fluency (English); not yet checked by a human native speaker.

## 2026-11-26 追記: behind_proxy の非ASCII接頭辞と全角空白・NULの試験(自動の小さな保守) / Non-ASCII prefix, wide-space and NUL test (small automated maintenance)
- **日本語**: `rporea::behind_proxy` に、`X-Forwarded-Prefix` の日本語など非ASCIIの接頭辞(`/アプリ/` → `/アプリ`)は保たれ、全角空白(U+3000)とNUL文字を含む接頭辞は捨てられることの試験を足しました(動作変更なし)。兄弟リポジトリが欠けた環境のため `rustc --test` で単独実行し30件成功(`cargo test --workspace` は未実行)。未了: `serve` への自動組み込み、WebSocket/h2c の転送試験。
- **English**: I added a test to `rporea::behind_proxy`: a non-ASCII `X-Forwarded-Prefix` (`/アプリ/` becomes `/アプリ`) is kept, while a prefix containing a full-width space (U+3000) or a NUL character is dropped. No behavior changed. Sibling repos are missing here, so I ran the module alone with `rustc --test` (30 pass); `cargo test --workspace` was not run. Still open: wiring into `serve` and WebSocket/h2c forwarding tests.
- English: AI-translated and AI-reviewed for native fluency; not yet checked by a human native speaker.

## 2026-11-26 追記: strip_prefix のクエリ・パーセント符号化接頭辞の試験(自動の小さな保守) / strip_prefix query and percent-encoded prefix test (small automated maintenance)
- **日本語**: `rporea::behind_proxy` に、接頭辞の直後が `?` のとき(`/app?x=1`)は切り取らないこと、`/app/?x=1` は `/?x=1` になること、パーセント符号化された `..`(`/%2e%2e`)は復号されず通常の区間として扱うことの試験を足しました(動作変更なし)。兄弟リポジトリが欠けた環境のため `rustc --test` で単独実行し31件成功(`cargo test --workspace` は未実行)。日本語と英語のみ書き、ほかの言語の訳は作っていません(ネイティブ確認前の扱いのまま)。
- **English**: Added a `behind_proxy` test: a `?` right after the prefix (`/app?x=1`) is not a path boundary so nothing is stripped, `/app/?x=1` becomes `/?x=1`, and a percent-encoded `..` (`/%2e%2e`) is not decoded and stays an ordinary segment. No behavior changed. Sibling repos are missing here, so I ran the module alone with `rustc --test` (31 pass); `cargo test --workspace` was not run. Only Japanese and English were written; no other translations (still not native-checked).
## 2026-11-26 追記: behind_proxy の異なるアドレス族の連鎖とタブ区切りの試験(自動の小さな保守) / Mixed-family chain and tab-separator test (small automated maintenance)
- **日本語**: `rporea::behind_proxy` に、IPv6 の信頼プロキシ配下で IPv4 のクライアントを採ること、IPv4・IPv6 が混ざった信頼ホップを右から読み飛ばすこと、転送元の前後のタブを許容することの試験を足しました(動作変更なし。`cargo test -p rporea behind_proxy` 31件成功)。未了: `serve` への自動組み込み、WebSocket/h2c の転送試験。
- **English**: I added a test to `rporea::behind_proxy`: an IPv4 client is taken behind an IPv6 trusted proxy, trusted hops of mixed IPv4 and IPv6 are skipped from the right, and tabs around entries are tolerated. No behavior changed. `cargo test -p rporea behind_proxy`: 31 pass. Still open: wiring into `serve` and WebSocket/h2c forwarding tests.
- AI-translated and AI-reviewed for native fluency (English); not yet checked by a human native speaker.

## 2026-11-26 追記: `Cidr::parse_list` を追加(自動の小さな保守) / `Cidr::parse_list` added (small automated maintenance)
- **日本語**: `rporea::behind_proxy::Cidr::parse_list` を追加しました。カンマ区切りの信頼プロキシ一覧(例: `127.0.0.1, 10.0.0.0/8`)を読み、空の項目は飛ばし、最初の不正な項目をエラーで返します。環境変数から信頼プロキシを設定し、`serve` へ組み込むための下準備です。試験を1件足し `cargo test -p rporea behind_proxy` 33件成功。未了: `serve` への自動組み込み、WebSocket/h2c の転送試験。
- **English**: Added `Cidr::parse_list` to `rporea::behind_proxy`. It reads a comma-separated trusted-proxy list (for example `127.0.0.1, 10.0.0.0/8`), skips blank entries and returns the first invalid entry as the error. This is groundwork for configuring trusted proxies from an environment variable and wiring them into `serve`. One test added; `cargo test -p rporea behind_proxy`: 33 pass. Still open: wiring into `serve` and WebSocket/h2c forwarding tests.
- English: AI-translated and AI-reviewed for native fluency; not yet checked by a human native speaker.

## 2026-11-26 引っ越し用の再開メッセージ / Resume message for moving accounts
**日本語**: 到達点=nginx・Apache の後ろでの動作確認済み(`scripts-proxy-test.sh`)、`behind_proxy.rs`(信頼するプロキシの判定、単体テスト6件)。未了=`behind_proxy` の `serve` への組み込み、WebSocket・h2c 転送試験、TLS 終端の `X-Forwarded-Proto` 実確認、RPoem `open-runo-appserver` との連携。再開用: 「前の続きです。`F:\RPoRea` の `PORTING.md` 末尾を読み、`behind_proxy` を `serve` に組み込んで `scripts-proxy-test.sh`(WSL Ubuntu-24.04)を再実行してください。確認なしで進め、本物で確かめてから完了、秘密は書かず、新しいRESTは作らず(Connectのみ)、音の試験はせず、返答は日本語のみ。」
**English**: Reached: verified behind nginx and Apache (`scripts-proxy-test.sh`), `behind_proxy.rs` (trusted-proxy resolution, 6 unit tests). Open: wire `behind_proxy` into `serve`, WebSocket/h2c forwarding tests, a real `X-Forwarded-Proto` check behind TLS termination, linking with RPoem's `open-runo-appserver`. Resume: "Continuing from before. Read the end of `PORTING.md` in `F:\RPoRea`, wire `behind_proxy` into `serve` and re-run `scripts-proxy-test.sh` (WSL Ubuntu-24.04). Go on without asking, verify on real systems before done, never write secrets, no new REST (Connect only), no sound tests, reply in Japanese only."

## 2026-11-26 追記: behind_proxy を serve に組み込み、実 nginx・Apache で確認 / behind_proxy wired into serve, verified with real nginx and Apache
- **日本語**: `rporea::start`/`serve` が、環境変数 `RPOREA_TRUSTED_PROXIES`(例 `127.0.0.1, 10.0.0.0/8`)を読み、すべての要求に `behind_proxy::apply` をかけるようにしました。信頼するプロキシからの `X-Forwarded-*` だけを信じ、結果を `x-rporea-client-ip`・`x-rporea-proto`・`x-rporea-prefix` と `Host` に入れ、`X-Forwarded-*`(Apache が足す `X-Forwarded-Server` も)と `Forwarded` は必ず消します(なりすまし防止)。値が不正なら起動しません。独自の `Route` 用に `start_route` も足しました。接続元アドレスは RPoem の `hyper_compat` が `PeerAddr` として要求に入れます(RPoem 側の変更)。確認: `cargo test -p rporea` 36件成功(実TCPで、信頼しない接続元は偽装できず、信頼プロキシ経由は `9.9.9.9`・https・ホスト・接頭辞が解決される試験を含む)、RPoem `open-runo-router` 176件成功、`scripts-proxy-test.sh`(WSL Ubuntu-24.04、127.0.0.1のみ)で nginx・Apache の両方から `whoami` 例に `client=9.9.9.9 prefix=/who xff_leaked=false` を確認。**未了**: WebSocket・h2c の転送試験、TLS 終端の背後での `X-Forwarded-Proto: https` の実確認、RPoem `open-runo-appserver` との連携。
- **English**: `rporea::start`/`serve` now read `RPOREA_TRUSTED_PROXIES` (for example `127.0.0.1, 10.0.0.0/8`) and run `behind_proxy::apply` on every request. Only trusted proxies' `X-Forwarded-*` are believed; the result goes into `x-rporea-client-ip`, `x-rporea-proto`, `x-rporea-prefix` and `Host`, and every `X-Forwarded-*` (including Apache's `X-Forwarded-Server`) and `Forwarded` is always removed, so clients cannot spoof them. An invalid value stops startup. `start_route` was added for custom routes. RPoem's `hyper_compat` now puts the TCP peer into each request as `PeerAddr` (a change in RPoem). Verified: `cargo test -p rporea` 36 pass (real-TCP tests: an untrusted peer cannot spoof; through a trusted proxy `9.9.9.9`, https, host and prefix resolve), RPoem `open-runo-router` 176 pass, and `scripts-proxy-test.sh` (WSL Ubuntu-24.04, 127.0.0.1 only) showed `client=9.9.9.9 prefix=/who xff_leaked=false` through both nginx and Apache to the `whoami` example. **Open**: WebSocket/h2c forwarding tests, a real `X-Forwarded-Proto: https` check behind TLS termination, and linking with RPoem's `open-runo-appserver`.

## 2026-11-26 再開用メッセージ(behind_proxy 組み込み後) / Resume message (after wiring behind_proxy)
**日本語**: 到達点=`behind_proxy` を `serve` に組み込み済み(`RPOREA_TRUSTED_PROXIES`、`start_route`、RPoem `PeerAddr`)、実 nginx・Apache で確認済み、`cargo test -p rporea` 36件成功(commit bff30ee、RPoem 4ea2e8b)。未了=①WebSocket・h2c の転送試験 ②TLS 終端の背後での `X-Forwarded-Proto: https` 実確認 ③RPoem `open-runo-appserver` との連携 ④`cargo test --workspace` の実行。再開用:「前の続きです。`F:\RPoRea` の `PORTING.md` 末尾を読み、未了①〜④を `scripts-proxy-test.sh`(WSL Ubuntu-24.04、127.0.0.1のみ)で確認しながら進めてください。確認なしで進め、本物で確かめてから完了、秘密は書かず、新しいRESTは作らず(Connectのみ)、返答は日本語のみ。」
**English**: Reached: `behind_proxy` is wired into `serve` (`RPOREA_TRUSTED_PROXIES`, `start_route`, RPoem `PeerAddr`), verified behind real nginx and Apache, `cargo test -p rporea` 36 pass (commit bff30ee, RPoem 4ea2e8b). Open: (1) WebSocket/h2c forwarding tests, (2) a real `X-Forwarded-Proto: https` check behind TLS termination, (3) linking with RPoem's `open-runo-appserver`, (4) running `cargo test --workspace`. Resume: "Continuing from before. Read the end of `PORTING.md` in `F:\RPoRea` and work through open items 1-4, checking with `scripts-proxy-test.sh` (WSL Ubuntu-24.04, 127.0.0.1 only). Go on without asking, verify on real systems before done, never write secrets, no new REST (Connect only), reply in Japanese only."

## 2026-11-26 追記: `Cidr::parse_list` の区切り文字の試験(自動の小さな保守) / `parse_list` separator test (small automated maintenance)
- **日本語**: `Cidr::parse_list` が、区切りはカンマだけであること(`;` や空白区切りは1つの不正項目としてエラー)、重複項目はそのまま保たれること、環境変数名が `RPOREA_TRUSTED_PROXIES` であることの試験を足しました(動作変更なし)。兄弟の open-web-server が無い環境のため、hyper に依存する部分を除いた複製で純粋なロジックだけ `cargo test` を実行し34件成功(`cargo test --workspace` は未実行)。日本語と英語のみ書き、ほかの言語の訳は作っていません(ネイティブ確認前の扱いのまま)。
- **English**: Added a test that `Cidr::parse_list` separates only on commas (a semicolon- or space-separated list is one invalid entry), keeps duplicates as given, and that the env name is `RPOREA_TRUSTED_PROXIES`. No behavior changed. open-web-server is missing here, so I ran `cargo test` on a copy without the hyper-dependent part (34 pass); `cargo test --workspace` was not run. Only Japanese and English were written; no other translations were produced (they remain not native-checked).

## 2026-11-26 追記: trusted_from_env の試験(自動の小さな保守) / trusted_from_env test (small automated maintenance)
- **日本語**: `behind_proxy::trusted_from_env` に、未設定・空白だけは信頼プロキシなし、正しい値は一覧になり、不正な項目があれば最初の不正値をエラーで返す試験を足しました(動作変更なし。`cargo test -p rporea behind_proxy` 34件成功)。未了: WebSocket/h2c の転送試験、TLS 終端の背後での `X-Forwarded-Proto: https` の実確認、RPoem `open-runo-appserver` との連携。
- **English**: I added a test for `behind_proxy::trusted_from_env`: unset or blank means no trusted proxy, a valid value becomes a list, and an invalid entry returns the first bad value as the error. No behavior changed. `cargo test -p rporea behind_proxy`: 34 pass. Still open: WebSocket/h2c forwarding tests, a real `X-Forwarded-Proto: https` check behind TLS termination, and linking with RPoem's `open-runo-appserver`.
- AI-translated and AI-reviewed for native fluency (English); not yet checked by a human native speaker.

## 2026-11-27 追記: RPoem の open-runo-appserver との連携を実測 / Linking with RPoem's open-runo-appserver measured
**日本語**: RPoRea のアプリ(`whoami` 例)を、RPoem の `open-runo-appserver`(第二のTomcat)の `Supervisor` の子プロセスとして動かす結合試験 `rporea/tests/appserver_supervised.rs` を追加。`Stack::Custom("rporea")` のプロファイル(`RPOREA_TRUSTED_PROXIES` を環境変数で渡す)で起動 → HTTP 200 と `xff_leaked=false` を確認 → プロセスを強制終了(`kill -9`)→ Supervisor がクラッシュを検知して自動再起動 → 再び 200 → `stop()` で停止、まで WSL(Ubuntu-24.04、127.0.0.1:19771)で成功。`cargo test -p rporea` は 38 件+この1件が成功。RPoem 側のコードは変更していない(`open-runo-appserver` を開発用の依存に足しただけ)。**限界**: Supervisor との連携は子プロセスの起動・監視までで、`open-web-server` の `Dispatcher`(ホスト名ごとの振り分け)経由の通し、複数アプリの同時運用、`fleet` 機能は未確認。ポートは固定(19771)。**未確認**: WebSocket(実装なし)、nginx 経由の h2c(対象外と判断)。
**English**: Added the integration test `rporea/tests/appserver_supervised.rs`, which runs an RPoRea app (the `whoami` example) as a child process of the `Supervisor` in RPoem's `open-runo-appserver` (the "second Tomcat"). With a `Stack::Custom("rporea")` profile (passing `RPOREA_TRUSTED_PROXIES` in the environment) it starts the app, checks HTTP 200 and `xff_leaked=false`, force-kills the process (`kill -9`), sees the Supervisor detect the crash and restart it automatically, gets 200 again, and stops it with `stop()` — all passing in WSL (Ubuntu-24.04, 127.0.0.1:19771). `cargo test -p rporea`: 38 tests plus this one pass. RPoem's own code is unchanged (`open-runo-appserver` was only added as a dev-dependency). **Limits**: the link covers starting and supervising the child process; the full path through `open-web-server`'s `Dispatcher` (per-host routing), running several apps at once and the `fleet` feature are unverified. The port is fixed (19771). **Not verified**: WebSocket (not implemented); h2c through nginx (judged out of scope).

## 完成まで作り切る方針 / Finish everything policy (2026-11-27)
**日本語**: 全リポジトリで、**未確認は自動で確認し、未実施は実施し、未了は完成させる**(確認を求めず進める)。使用頻度が低いと判断される機能や、**1から作り直す大規模開発になる内容でも、やめずに最後まで開発・TEST・DEBUGする**(別の方式で済ませない、後回しにしない)。進め方: 調査(英語・日本語の検索とGitHub) → 設計 → 実装 → 実機/実データで確認 → 失敗は原因を直して再試験 → README・CLAUDE・PORTING・POLICY を日英で更新 → push。「できた」と書くのは実測した範囲だけ、確認できなかった所は「未確認」と正直に書く。例外(確認を取る): 元に戻せない削除、秘密の公開、所有者の認証・決済・実機操作が要るもの、利用者のシステム設定の変更。
**English**: In every repository, **verify what is unverified, do what is not yet done, and finish what is unfinished** automatically, without asking. Even features that look rarely used, or work that means **a large rewrite from scratch, are developed, tested and debugged to the end** (no substituting another approach, no postponing). Method: research (English and Japanese search plus GitHub) -> design -> implement -> verify on real devices or data -> fix causes and retest on failure -> update README, CLAUDE, PORTING and POLICY in Japanese and English -> push. Write "done" only for what was measured, and say "unverified" honestly for the rest. Exceptions that still need confirmation: irreversible deletions, publishing secrets, anything needing the owner's authentication, payment or real-device actions, and changes to the user's system settings.
## 2026-11-27 追記: TLS 終端の背後の確認と `cargo test --workspace` / TLS termination check and `cargo test --workspace`
- **日本語**: `scripts-proxy-test.sh` に、nginx が https(自己署名証明書、127.0.0.1:18443)を終端して RPoRea へ http で渡す経路を足し、`whoami` 例が `proto=https` と `xff_leaked=false` を返すことを WSL(Ubuntu-24.04)で確認しました。同じ回で nginx・Apache の http 経路も成功しました(1回目は起動の競合で Apache 側が失敗し、2回目で成功)。`cargo test --workspace` も WSL で全件成功(39+1+2件)。これで再開メッセージの未了4つ(WebSocket は b45351a、open-runo-appserver は bef4938 で別セッションが完了)はすべて済みました。**未確認**: nginx 経由の h2c、Apache での TLS 終端、試験スクリプトの起動待ちの固定待ち時間(競合の余地あり)。
- **English**: `scripts-proxy-test.sh` now also has nginx terminate https (self-signed certificate, 127.0.0.1:18443) and pass plain http to RPoRea; the `whoami` example returned `proto=https` and `xff_leaked=false` in WSL (Ubuntu-24.04). In the same run the nginx and Apache http paths passed too (the first run failed on Apache because of a startup race; the second run passed). `cargo test --workspace` also passes in WSL (39+1+2 tests). With this, all four open items from the resume message are done (WebSocket in b45351a and open-runo-appserver in bef4938 were finished by other sessions). **Unverified**: h2c through nginx, TLS termination on Apache, and the script's fixed startup wait (a race is still possible).

## 2026-11-28 追記: Apache の TLS 終端・h2c・起動待ちの確認 / Apache TLS termination, h2c and startup wait verified
- **日本語**: `scripts-proxy-test.sh` に、Apache(mod_ssl、127.0.0.1:18444)が https を終端して RPoRea へ渡す経路を足し、`whoami` 例が `client=9.9.9.9 proto=https xff_leaked=false` を返すことを WSL(Ubuntu-24.04)で確認しました。RPoRea へ h2c(HTTP/2 平文、`curl --http2-prior-knowledge`)で直接つなぎ、HTTP/2 で応答することも確認しました。固定の待ち時間をやめ、各サーバーが応答するまで待つようにしたので、起動の競合は起きません(1回で全項目成功)。証明書は systemd の PrivateTmp で `/tmp` が見えないため `/etc/ssl/rporea-test/` に置き、Apache の `Listen 443` は試験中は無効にして 127.0.0.1 だけで待ち受けます。**未確認**: nginx を経由した h2c(nginx は h2c の上流へは `grpc_pass` でしか送れないため対象外)。
- **English**: `scripts-proxy-test.sh` now also has Apache (mod_ssl, 127.0.0.1:18444) terminate https in front of RPoRea; the `whoami` example returned `client=9.9.9.9 proto=https xff_leaked=false` in WSL (Ubuntu-24.04). A direct h2c connection to RPoRea (cleartext HTTP/2, `curl --http2-prior-knowledge`) also answered over HTTP/2. Fixed sleeps were replaced by waiting until each server answers, so the startup race is gone (every check passed on the first run). The certificate lives in `/etc/ssl/rporea-test/` because systemd's PrivateTmp hides `/tmp` from Apache, and Apache's `Listen 443` is disabled during the test so it binds 127.0.0.1 only. **Unverified**: h2c through nginx (out of scope: nginx sends to an h2c upstream only via `grpc_pass`).

## 2026-12-01 追記: Forwarded ヘッダー(RFC 7239)を信用しない試験(自動の小さな保守) / Test that RFC 7239 `Forwarded` is not trusted (small automated maintenance)
- **日本語**: `rporea::behind_proxy::resolve` が、信頼プロキシからでも標準の `Forwarded` ヘッダー(`for=`・`proto=`・`host=`)を読まず、接続元・http・`Host` をそのまま使うことの試験を足しました(動作変更なし。`cargo test -p rporea --lib behind_proxy` 36件成功)。未了: `Forwarded` 自体の対応は未実装(必要になってから)。
- **English**: I added a test that `rporea::behind_proxy::resolve` ignores the standard `Forwarded` header (`for=`, `proto=`, `host=`) even from a trusted proxy and keeps the peer, plain http and the `Host` header. No behavior changed. `cargo test -p rporea --lib behind_proxy`: 36 pass. Still open: reading `Forwarded` itself is not implemented (add it when needed).
- English was AI-translated and AI-reviewed for native fluency; not yet checked by a human native speaker.

## 2026-12-01 追記: 偽装された `x-rporea-*` ヘッダーの試験(自動の小さな保守) / Spoofed `x-rporea-*` header test (small automated maintenance)
- **日本語**: クライアントが自分で付けた `x-rporea-client-ip`・`x-rporea-proto`・`x-rporea-prefix`・`Forwarded` が、信頼プロキシの有無にかかわらず信じられず、実際の接続元(`127.0.0.1`)・http・接頭辞なしになることの、実TCPでの試験を `rporea/src/lib.rs` に足しました(動作変更なし。`cargo test -p rporea --lib proxy_tests` 3件成功)。未了: WebSocket と組み合わせた転送の通し確認の拡張は未着手。
- **English**: I added a real-TCP test in `rporea/src/lib.rs` showing that a client-sent `x-rporea-client-ip`, `x-rporea-proto`, `x-rporea-prefix` or `Forwarded` header is never believed, whether or not the peer is a trusted proxy; the app still sees the real peer (`127.0.0.1`), plain http and no prefix. No behavior changed. `cargo test -p rporea --lib proxy_tests`: 3 pass. Still open: wider forwarding checks combined with WebSocket are not started.
- AI-translated and AI-reviewed for native fluency (English); not yet checked by a human native speaker.

## 2026-12-01 追記: behind_proxy の単独の信頼ホップと先頭の空要素の試験(自動の小さな保守) / Single trusted hop and leading empty entry test (small automated maintenance)
- **日本語**: `rporea::behind_proxy::resolve` に、`X-Forwarded-For` が信頼プロキシ1つだけならそのアドレスをクライアントとすること、先頭が空の `, 9.9.9.9` でも右側の本当のクライアントが採られることの試験を足しました(動作変更なし。`cargo test -p rporea --lib behind_proxy` 37件成功)。未了: `Forwarded`(RFC 7239)自体の対応は未実装。
- **English**: I added a test to `rporea::behind_proxy::resolve`: when `X-Forwarded-For` holds only one trusted proxy, that address becomes the client, and a leading empty entry (`, 9.9.9.9`) does not hide the real client on its right. No behavior changed. `cargo test -p rporea --lib behind_proxy`: 37 pass. Still open: reading `Forwarded` (RFC 7239) is not implemented.
- English: AI-translated and AI-reviewed for native fluency; not yet checked by a human native speaker.

## 2026-12-01 追記: CIDR のホストビット付き指定の試験(自動の小さな保守) / CIDR with host bits set test (small automated maintenance)
- **日本語**: `Cidr` が `10.1.2.3/8` や `2001:db8::ffff/32` のようにホストビット付きで書かれても、ネットワーク全体に一致し範囲外には一致しないことの試験を足しました(動作変更なし)。兄弟リポジトリが欠けた環境のため、hyper 依存部を除いた純粋なロジックを `rustc --test` で単独実行し38件成功(`cargo test --workspace` は未実行)。日本語と英語のみ書き、ほかの言語の訳は作っていません(ネイティブ確認前の扱いのまま)。
- **English**: Added a test that a `Cidr` written with host bits set (`10.1.2.3/8`, `2001:db8::ffff/32`) still matches the whole network and nothing outside it. No behavior changed. Sibling repos are missing here, so I ran the pure-logic part (without the hyper-dependent code) alone with `rustc --test` (38 pass); `cargo test --workspace` was not run. Only Japanese and English were written; no other translations were produced (they remain not native-checked).
## 2026-12-01 追記: behind_proxy のホスト整形と斜線のみの接頭辞の試験(自動の小さな保守) / Host trimming and slash-only prefix test (small automated maintenance)
- **日本語**: `rporea::behind_proxy::resolve` に、`X-Forwarded-Host` の前後の空白を除いて先頭の値を使うこと、斜線だけの接頭辞(`///`)は空になること、前後に空白のある `/app` は `/app` に整うことの試験を足しました(動作変更なし。`cargo test -p rporea --lib behind_proxy` 38件成功)。未了: `Forwarded`(RFC 7239)自体の対応は未実装。
- **English**: I added a test to `rporea::behind_proxy::resolve`: the first `X-Forwarded-Host` value is used with surrounding spaces removed, a slash-only prefix (`///`) becomes empty, and ` /app ` is tidied to `/app`. No behavior changed. `cargo test -p rporea --lib behind_proxy`: 38 pass. Still open: reading `Forwarded` (RFC 7239) is not implemented.
- English: AI-translated and AI-reviewed for native fluency; not yet checked by a human native speaker.

## 2026-12-01 追記: ルート接頭辞 `/` と空接頭辞の strip_prefix の試験(自動の小さな保守) / Root prefix `/` and empty-prefix strip_prefix test (small automated maintenance)
- **日本語**: `rporea::behind_proxy` に、`X-Forwarded-Prefix: /` はルート(接頭辞なし)になること、空の接頭辞では `strip_prefix` がパス(`/`・クエリ付き)を変えないことの試験を足しました(動作変更なし)。兄弟リポジトリが欠けた環境のため、hyper 依存部を除いた純粋なロジックを `rustc --test` で単独実行し40件成功(`cargo test --workspace` は未実行)。日本語と英語のみ書き、ほかの言語の訳は作っていません(ネイティブ確認前の扱いのまま)。
- **English**: Added a `behind_proxy` test: `X-Forwarded-Prefix: /` resolves to no prefix, and `strip_prefix` with an empty prefix leaves paths (`/`, and one with a query) untouched. No behavior changed. Sibling repos are missing here, so I ran the pure-logic part alone with `rustc --test` (40 pass); `cargo test --workspace` was not run. Only Japanese and English were written; no other translations were produced (they remain not native-checked).
## 2026-12-01 追記: strip_prefix の無関係パス・入れ子接頭辞の試験(自動の小さな保守) / strip_prefix unrelated-path and nested-prefix test (small automated maintenance)
- **日本語**: `rporea::behind_proxy::strip_prefix` に、接頭辞で始まらないパスはそのまま返ること、入れ子の接頭辞(`/a/b`)は語の境界でだけ切り取ること(`/a/bc` は切らない)、二度適用しても同じ区間を余分に削らないことの試験を足しました(動作変更なし。`cargo test -p rporea --lib behind_proxy` 40件成功)。未了: `Forwarded`(RFC 7239)自体の対応は未実装。
- **English**: I added a test to `rporea::behind_proxy::strip_prefix`: a path that does not start with the prefix is returned unchanged, a nested prefix (`/a/b`) is stripped only at a segment boundary (`/a/bc` is left alone), and applying it twice does not remove an extra identical segment by accident. No behavior changed. `cargo test -p rporea --lib behind_proxy`: 40 pass. Still open: reading `Forwarded` (RFC 7239) is not implemented.
- English: AI-translated and AI-reviewed for native fluency; not yet checked by a human native speaker.

## 2026-12-02 追記: behind_proxy の接頭辞の不正文字の試験(自動の小さな保守) / Unsafe prefix characters test (small automated maintenance)
- **日本語**: `X-Forwarded-Prefix` の途中に空白・円記号・改行・`..` を含む値は捨て、`/a.b` は保たれることの試験を足しました(動作変更なし)。兄弟リポジトリが欠けた環境のため、hyper 依存部を除いた純粋なロジックを `rustc --test` で単独実行し42件成功(`cargo test --workspace` は未実行)。日本語と英語のみ書き、ほかの言語の訳は作っていません(ネイティブ確認前の扱いのまま)。
- **English**: Added a test that an `X-Forwarded-Prefix` containing an inner space, backslash, newline or `..` is dropped while `/a.b` is kept. No behavior changed. Sibling repos are missing here, so I ran the pure-logic part alone with `rustc --test` (42 pass); `cargo test --workspace` was not run. Only Japanese and English were written; no other translations were produced (they remain not native-checked).

## 2026-12-02 追記: 信頼できない接続元の Host と IPv6 クライアントの試験(自動の小さな保守) / Untrusted-peer Host and IPv6 client test (small automated maintenance)
- **日本語**: `rporea::behind_proxy::resolve` に、信頼できない接続元は自分の `Host` が保たれ `X-Forwarded-Host`・`X-Forwarded-For` は無視されること、信頼プロキシ配下で IPv6 のクライアントが採られることの試験を足しました(動作変更なし)。兄弟リポジトリが欠けた環境のため、hyper 依存部を除いた純粋なロジックを `rustc --test` で単独実行し43件成功(`cargo test --workspace` は未実行)。日本語と英語のみ書き、ほかの言語の訳は作っていません(ネイティブ確認前の扱いのまま)。
- **English**: I added a test to `rporea::behind_proxy::resolve`: an untrusted peer keeps its own `Host` and has `X-Forwarded-Host` and `X-Forwarded-For` ignored, and an IPv6 client is taken behind a trusted proxy. No behavior changed. Sibling repos are missing here, so I ran the pure-logic part alone with `rustc --test` (43 pass); `cargo test --workspace` was not run. Only Japanese and English were written; no other translations were produced (they remain not native-checked).

## 2026-12-02 追記: CIDR の長さは数字だけ(自動の小さな保守) / CIDR length must be digits only (small automated maintenance)
- **日本語**: `Cidr::parse` が `10.0.0.0/+8` のように `+` 付きの長さを受け入れていた(Rust の `u8::from_str` の仕様)ため、数字だけを許すよう直し、試験を足しました(`cargo test -p rporea --lib behind_proxy` 43件成功)。未了: `Forwarded`(RFC 7239)自体の対応は未実装。
- **English**: `Cidr::parse` accepted a length with a leading `+` such as `10.0.0.0/+8` (how Rust's `u8::from_str` works). It now allows digits only, with a test added. `cargo test -p rporea --lib behind_proxy`: 43 pass. Still open: reading `Forwarded` (RFC 7239) is not implemented.
- English: AI-translated and AI-reviewed for native fluency; not yet checked by a human native speaker.

## 2026-12-02 追記: IPv6 ループバックの信頼と `::/0` の範囲の試験(自動の小さな保守) / IPv6 loopback trust and `::/0` scope test (small automated maintenance)
- **日本語**: `rporea::behind_proxy` に、信頼プロキシとして `::1` を指定したとき、その接続元の転送ヘッダー(クライアント・https)が採られること、`::/0` は IPv6 全体だけに一致し IPv4(射影形含む)の接続元は含まないことの試験を足しました(動作変更なし)。兄弟の open-web-server が無い環境のため、hyper 依存部を除いた純粋なロジックを `rustc --test` で単独実行し成功を確認(`cargo test --workspace` は未実行)。日本語と英語のみ書き、ほかの言語の訳は作っていません(ネイティブ確認前の扱いのまま)。
- **English**: I added a test to `rporea::behind_proxy`: with `::1` as a trusted proxy its forwarded client and https are honoured, and `::/0` covers only IPv6 and never an IPv4 peer (plain or mapped). No behavior changed. open-web-server is missing here, so I ran the pure-logic part alone with `rustc --test` (passes); `cargo test --workspace` was not run. Only Japanese and English were written; no other translations were produced (they remain not native-checked).

## 2026-12-02 追記: CIDR の長さ(先頭ゼロ・範囲外)の試験(自動の小さな保守) / CIDR length edge test (small automated maintenance)
- **日本語**: `Cidr::parse` が、先頭ゼロの長さ(`/08` は `/8` と同じ)を受け入れ、`/256`・`/999`・`::1/129` を拒否することの試験を足しました(動作変更なし。`cargo test -p rporea --lib behind_proxy` 46件成功)。未了: `Forwarded`(RFC 7239)自体の対応は未実装。
- **English**: I added a test that `Cidr::parse` accepts a leading-zero length (`/08` equals `/8`) and rejects `/256`, `/999` and `::1/129`. No behavior changed. `cargo test -p rporea --lib behind_proxy`: 46 pass. Still open: reading `Forwarded` (RFC 7239) is not implemented.
- English: AI-translated and AI-reviewed for native fluency; not yet checked by a human native speaker.

## 2026-12-02 追記: Apache の X-Forwarded-Server 等が届かない試験(自動の小さな保守) / Apache `X-Forwarded-Server` is dropped test (small automated maintenance)
- **日本語**: 信頼プロキシ経由でも、Apache が足す `X-Forwarded-Server` や未知の `x-forwarded-port` がアプリに届かず、正しいクライアント・https・ホスト・接頭辞だけが解決されることを、実TCPの試験で確認しました(動作変更なし。`cargo test -p rporea --lib proxy_tests` 4件成功)。未了: `Forwarded`(RFC 7239)自体の対応は未実装。
- **English**: A real-TCP test shows that, even through a trusted proxy, Apache's `X-Forwarded-Server` and an unknown `x-forwarded-port` never reach the app, while the client, https, host and prefix are still resolved correctly. No behavior changed. `cargo test -p rporea --lib proxy_tests`: 4 pass. Still open: reading `Forwarded` (RFC 7239) is not implemented.
- English: AI-translated and AI-reviewed for native fluency; not yet checked by a human native speaker.

## 2026-12-02 追記: 全ホップが信頼プロキシのときと空の信頼リストの試験(自動の小さな保守) / All-trusted-hops and empty trust-list test (small automated maintenance)
- **日本語**: `rporea::behind_proxy` に、`X-Forwarded-For` の全ホップが信頼プロキシなら最左がクライアントになること、`Cidr::parse_list` が空文字・カンマだけで空の一覧を返すことの試験を足しました(動作変更なし)。兄弟の open-web-server が無い環境のため、hyper 依存部を除いた純粋なロジックを `rustc --test` で単独実行し47件成功(`cargo test --workspace` は未実行)。日本語と英語のみ書き、ほかの言語の訳は作っていません(ネイティブ確認前の扱いのまま)。
- **English**: I added a test to `rporea::behind_proxy`: when every hop in `X-Forwarded-For` is a trusted proxy the leftmost entry is the client, and `Cidr::parse_list` returns an empty list for an empty or comma-only string. No behavior changed. open-web-server is missing here, so I ran the pure-logic part alone with `rustc --test` (47 pass); `cargo test --workspace` was not run. Only Japanese and English were written; no other translations were produced (they remain not native-checked).

## 2026-12-02 追記: 右から最初の信頼できないホップで止まる試験(自動の小さな保守) / Stops at first untrusted hop test (small automated maintenance)
- **日本語**: `rporea::behind_proxy::resolve` に、`X-Forwarded-For` の左に信頼ホップがあっても、右から読んで最初の信頼できないホップ(`8.8.8.8`)がクライアントになる試験を足しました(動作変更なし)。兄弟の open-web-server が無い環境のため、hyper 依存部を除いた純粋なロジックを `rustc --test` で単独実行し48件成功(`cargo test --workspace` は未実行)。日本語と英語のみ書き、ほかの言語の訳は作っていません(ネイティブ確認前の扱いのまま)。
- **English**: I added a test to `rporea::behind_proxy::resolve`: even with trusted hops further left in `X-Forwarded-For`, the first untrusted hop read from the right (`8.8.8.8`) is the client. No behavior changed. open-web-server is missing here, so I ran the pure-logic part alone with `rustc --test` (48 pass); `cargo test --workspace` was not run. Only Japanese and English were written; no other translations were produced (they remain not native-checked).
## 2026-12-02 追記: IPv4 CIDR と素のIPv6、空の先頭 X-Forwarded-Host の試験(自動の小さな保守) / IPv4 CIDR vs native IPv6 and empty-first forwarded host test (small automated maintenance)
- **日本語**: `rporea::behind_proxy` に、IPv4 の CIDR は素の IPv6 アドレスに一致しないこと、プレフィックス長なしの IPv6 は /128 の完全一致になること、`X-Forwarded-Host` の先頭の値が空(`, evil.example`)のときは後ろの値を使わず `Host` に戻ることの試験を足しました(動作変更なし。`cargo test -p rporea --lib behind_proxy` 48件成功)。未了: `Forwarded`(RFC 7239)自体の対応は未実装。
- **English**: I added a test to `rporea::behind_proxy`: an IPv4 CIDR never matches a native IPv6 address, an IPv6 address without a length is an exact /128, and an empty first `X-Forwarded-Host` value (`, evil.example`) does not fall through to later values but falls back to `Host`. No behavior changed. `cargo test -p rporea --lib behind_proxy`: 48 pass. Still open: reading `Forwarded` (RFC 7239) is not implemented.
- English: AI-translated and AI-reviewed for native fluency; not yet checked by a human native speaker.

## 2026-12-02 追記: CIDR の二重スラッシュ・空アドレスの試験(自動の小さな保守) / CIDR double-slash and empty-address test (small automated maintenance)
- **日本語**: `Cidr::parse` が `10.0.0.0/8/9` と `/8` を不正として拒否し、`parse_list` が不正項目を含む一覧をエラーにする試験を足しました(動作変更なし。`cargo test -p rporea --lib behind_proxy` 50件成功)。未了: `Forwarded`(RFC 7239)自体の対応は未実装。日本語と英語のみ書き、ほかの言語の訳は作っていません。
- **English**: I added a test that `Cidr::parse` rejects `10.0.0.0/8/9` and `/8`, and that `parse_list` errors on a list containing such an entry. No behavior changed. `cargo test -p rporea --lib behind_proxy`: 50 pass. Still open: reading `Forwarded` (RFC 7239) is not implemented. Only Japanese and English were written. English is AI-translated and AI-reviewed for native fluency; not yet checked by a human native speaker.

## 2026-12-02 追記: 信頼プロキシ+proto のみ(X-Forwarded-For なし)の試験(自動の小さな保守) / Trusted peer with proto but no XFF test (small automated maintenance)
- **日本語**: `rporea::behind_proxy::resolve` に、信頼プロキシから `X-Forwarded-Proto: https` だけが来て `X-Forwarded-For` が無いとき、接続元自身がクライアントのまま https になり、`Host` と空の接頭辞が保たれることの試験を足しました(動作変更なし)。兄弟の open-web-server が無い環境のため、hyper 依存部を除いた純粋なロジックを `rustc --test` で単独実行し51件成功(`cargo test --workspace` は未実行)。日本語と英語のみ書き、ほかの言語の訳は作っていません(ネイティブ確認前の扱いのまま)。
- **English**: I added a test to `rporea::behind_proxy::resolve`: when a trusted proxy sends only `X-Forwarded-Proto: https` and no `X-Forwarded-For`, the peer stays the client, the request is https, and `Host` and an empty prefix are kept. No behavior changed. open-web-server is missing here, so I ran the pure-logic part alone with `rustc --test` (51 pass); `cargo test --workspace` was not run. Only Japanese and English were written; no other translations were produced (they remain not native-checked).

## 2026-12-02 追記: 未指定アドレスのクライアントと Host の大文字小文字の試験(自動の小さな保守) / Unspecified-address client and Host case test (small automated maintenance)
- **日本語**: `rporea::behind_proxy::resolve` に、`X-Forwarded-For: ::`(未指定アドレス)も有効な信頼できないクライアントとして採られること、`X-Forwarded-Proto: HTTPS` が https になること、`X-Forwarded-Host` の大文字小文字がそのまま保たれることの試験を足しました(動作変更なし)。兄弟の open-web-server が無い環境のため、hyper 依存部を除いた純粋なロジックを `rustc --test` で単独実行し52件成功(`cargo test --workspace` は未実行)。日本語と英語のみ書き、ほかの言語の訳は作っていません(ネイティブ確認前の扱いのまま)。
- **English**: I added a test to `rporea::behind_proxy::resolve`: `X-Forwarded-For: ::` is a valid untrusted client, `X-Forwarded-Proto: HTTPS` is https, and the letter case of `X-Forwarded-Host` is kept. No behavior changed. open-web-server is missing here, so I ran the pure-logic part alone with `rustc --test` (52 pass); `cargo test --workspace` was not run. Only Japanese and English were written; no other translations were produced (they remain not native-checked).

## 2026-12-02 追記: 信頼できない接続元の Host なし・接頭辞内の二重スラッシュ・空の先頭 proto の試験(自動の小さな保守) / Untrusted-peer no-Host, inner double slash and empty-first proto test (small automated maintenance)
- **日本語**: `rporea::behind_proxy::resolve` に、信頼できない接続元で `Host` が無ければ `host` は `None`(`X-Forwarded-Host` は無視)、接頭辞内の `//`(`/a//b`)は保たれること、`X-Forwarded-Proto` の先頭が空(`, https`)なら https にならないことの試験を足しました(動作変更なし。`cargo test -p rporea --lib behind_proxy` 52件成功)。未了: `Forwarded`(RFC 7239)自体の対応は未実装。
- **English**: I added a test to `rporea::behind_proxy::resolve`: an untrusted peer with no `Host` gets `host = None` (`X-Forwarded-Host` is ignored), a `//` inside a prefix (`/a//b`) is kept, and an empty first `X-Forwarded-Proto` value (`, https`) is not https. No behavior changed. `cargo test -p rporea --lib behind_proxy`: 52 pass. Still open: reading `Forwarded` (RFC 7239) is not implemented.
- English: AI-translated and AI-reviewed for native fluency; not yet checked by a human native speaker.

## 2026-12-03 追記: CIDR /31 の境界の試験(自動の小さな保守) / CIDR /31 boundary test (small automated maintenance)
- **日本語**: `Cidr` の `10.0.0.4/31` がちょうど2アドレス(.4・.5)に一致し、.3 と .6 には一致しないことの試験を足しました(動作変更なし)。兄弟の open-web-server が無い環境のため、hyper 依存部を除いた純粋なロジックを `rustc --test` で単独実行し54件成功(`cargo test --workspace` は未実行)。日本語と英語のみ書き、ほかの言語の訳は作っていません(ネイティブ確認前の扱いのまま)。
- **English**: Added a test that `10.0.0.4/31` matches exactly two addresses (.4 and .5) and not .3 or .6. No behavior changed. open-web-server is missing here, so I ran the pure-logic part alone with `rustc --test` (54 pass); `cargo test --workspace` was not run. Only Japanese and English were written; no other translations were produced (they remain not native-checked).
## 2026-12-03 追記: behind_proxy の IPv4 CIDR 境界の試験(自動の小さな保守) / IPv4 CIDR edge test (small automated maintenance)
- **日本語**: `Cidr` の `10.0.0.0/8` が `10.0.0.0`・`10.255.255.255` に一致し、`9.255.255.255`・`11.0.0.0` には一致しないこと、信頼できない接続元は `X-Forwarded-Proto: https` を名乗れないことの試験を足しました(動作変更なし。`cargo test -p rporea --lib behind_proxy` 54件成功)。未了: `Forwarded`(RFC 7239)自体の対応は未実装。
- **English**: I added a test that `10.0.0.0/8` matches `10.0.0.0` and `10.255.255.255` but not `9.255.255.255` or `11.0.0.0`, and that an untrusted peer cannot claim `X-Forwarded-Proto: https`. No behavior changed. `cargo test -p rporea --lib behind_proxy`: 54 pass. Still open: reading `Forwarded` (RFC 7239) is not implemented.
- English: AI-translated and AI-reviewed for native fluency; not yet checked by a human native speaker.

## 2026-12-03 追記: CIDR /30・IPv6 /127 の境界の試験(自動の小さな保守) / CIDR /30 and IPv6 /127 boundary test (small automated maintenance)
- **日本語**: `Cidr` の `10.0.0.8/30` が4アドレス(.8〜.11)、`2001:db8::2/127` が2アドレス(::2・::3)にだけ一致し、境界の外には一致しないことの試験を足しました(動作変更なし)。兄弟リポジトリが欠けた環境のため、hyper 依存部を除いた純粋なロジックを `rustc --test` で単独実行し56件成功(`cargo test --workspace` は未実行)。日本語と英語のみ書き、ほかの言語の訳は作っていません(ネイティブ確認前の扱いのまま)。
- **English**: Added a test that `10.0.0.8/30` matches exactly four addresses (.8 to .11) and `2001:db8::2/127` exactly two (::2 and ::3), nothing outside. No behavior changed. Sibling repos are missing here, so I ran the pure-logic part alone with `rustc --test` (56 pass); `cargo test --workspace` was not run. Only Japanese and English were written; no other translations were produced (they remain not native-checked).

## 2026-12-03 追記: CIDR の空白の扱いの試験(自動の小さな保守) / CIDR whitespace test (small automated maintenance)
- **日本語**: `Cidr::parse` がスラッシュ前後の空白(`10.0.0.0 / 8`)を許容し、`parse_list` が各項目の前後の空白・タブを取り除くことの試験を足しました(動作変更なし)。兄弟リポジトリが欠けた環境のため、hyper 依存部を除いた純粋なロジックを `rustc --test` で単独実行し58件成功(`cargo test --workspace` は未実行)。日本語と英語のみ書き、ほかの言語の訳は作っていません(ネイティブ確認前の扱いのまま)。
- **English**: Added a test that `Cidr::parse` tolerates spaces around the slash (`10.0.0.0 / 8`) and `parse_list` trims spaces and tabs around each entry. No behavior changed. Sibling repos are missing here, so I ran the pure-logic part alone with `rustc --test` (58 pass); `cargo test --workspace` was not run. Only Japanese and English were written; no other translations were produced (they remain not native-checked).
## 2026-12-03 追記: behind_proxy の接頭辞の記号の試験(自動の小さな保守) / Prefix punctuation test (small automated maintenance)
- **日本語**: `X-Forwarded-Prefix` の `:`・`%20`・`~` はそのまま保たれ、途中のタブを含む値は捨てられることの試験を足しました(動作変更なし。`cargo test -p rporea --lib behind_proxy` 58件成功)。未了: `Forwarded`(RFC 7239)自体の対応は未実装。
- **English**: I added a test that `:`, `%20` and `~` in `X-Forwarded-Prefix` are kept as they are, and that a value with an inner tab is dropped. No behavior changed. `cargo test -p rporea --lib behind_proxy`: 58 pass. Still open: reading `Forwarded` (RFC 7239) is not implemented.
- English: AI-translated and AI-reviewed for native fluency; not yet checked by a human native speaker.

## 2026-12-03 追記: 信頼リストの異なるアドレス族の混在の試験(自動の小さな保守) / Mixed-family trust list test (small automated maintenance)
- **日本語**: `Cidr::parse_list` で IPv4・IPv6 を混ぜた信頼一覧を読み、`X-Forwarded-For` の右から信頼ホップ(IPv6 と IPv4)を飛ばして IPv6 のクライアントが採られることの試験を足しました(動作変更なし。`cargo test -p rporea --lib behind_proxy` 59件成功)。未了: `Forwarded`(RFC 7239)自体の対応は未実装。
- **English**: I added a test that `Cidr::parse_list` reads a trust list mixing IPv4 and IPv6, and that trusted hops of both families are skipped from the right in `X-Forwarded-For` so an IPv6 client is chosen. No behavior changed. `cargo test -p rporea --lib behind_proxy`: 59 pass. Still open: reading `Forwarded` (RFC 7239) is not implemented.
- English: AI-translated and AI-reviewed for native fluency; not yet checked by a human native speaker.

## 2026-12-08 追記: IPv4射影IPv6の接続元と信頼リストの試験(自動の小さな保守) / Mapped peer vs IPv4 trust list test (small automated maintenance)
- **日本語**: `rporea::behind_proxy::resolve` に、`::ffff:192.168.1.1` の接続元が IPv4 の信頼一覧(`192.168.0.0/16`)で信頼され転送ヘッダーが採られること、範囲外の射影接続元では転送ヘッダー・接頭辞が無視されることの試験を足しました(動作変更なし)。兄弟の open-web-server が無い環境のため、hyper 依存部を除いた純粋なロジックを `rustc --test` で単独実行し60件成功(`cargo test --workspace` は未実行)。日本語のみ記載、翻訳文書は更新していないため、訳はネイティブ確認前の扱いのままです。
- **English**: Added a test to `rporea::behind_proxy::resolve`: a `::ffff:192.168.1.1` peer is trusted by an IPv4 list (`192.168.0.0/16`) and its forwarded headers are used, while an out-of-range mapped peer has forwarded headers and prefix ignored. No behavior changed. open-web-server is missing here, so I ran the pure-logic part alone with `rustc --test` (60 pass); `cargo test --workspace` was not run. No translated documents were updated, so translations remain not native-checked.

## 2026-12-08 追記: 射影IPv6の単独アドレスと /95 の試験(自動の小さな保守) / Bare mapped address and /95 test (small automated maintenance)
- **日本語**: `rporea::behind_proxy::Cidr` に、長さなしの `::ffff:10.0.0.5` が IPv4 の単一ホスト 10.0.0.5 として扱われること、射影接頭辞(96ビット)より1ビット短い `::ffff:0.0.0.0/95` は通常のIPv6範囲のままで IPv4 の接続元に一致しないことの試験を足しました(動作変更なし。`cargo test -p rporea --lib behind_proxy` 60件成功)。未了: `Forwarded`(RFC 7239)自体の対応は未実装。
- **English**: I added a test to `rporea::behind_proxy::Cidr`: a bare `::ffff:10.0.0.5` is treated as the single IPv4 host 10.0.0.5, and `::ffff:0.0.0.0/95`, one bit shorter than the 96-bit mapped prefix, stays a plain IPv6 range and never matches an IPv4 peer. No behavior changed. `cargo test -p rporea --lib behind_proxy`: 60 pass. Still open: reading `Forwarded` (RFC 7239) is not implemented.
- English: AI-translated and AI-reviewed for native fluency; not yet checked by a human native speaker.

## 2026-12-08 追記: 不正な X-Forwarded-For でも proto・host・接頭辞は有効の試験(自動の小さな保守) / Garbage XFF keeps proto/host/prefix test (small automated maintenance)
- **日本語**: `rporea::behind_proxy::resolve` に、信頼プロキシからの `X-Forwarded-For` が不正でもクライアントは接続元のまま、`X-Forwarded-Proto: https`・`X-Forwarded-Host`・`X-Forwarded-Prefix` は採られることの試験を足しました(動作変更なし)。兄弟の open-web-server が無い環境のため、hyper 依存部を除いた純粋なロジックを `rustc --test` で単独実行し62件成功(`cargo test --workspace` は未実行)。日本語と英語のみ書き、翻訳文書は更新していないため、ほかの言語はネイティブ確認前の扱いのままです。
- **English**: Added a test to `rporea::behind_proxy::resolve`: with a garbage `X-Forwarded-For` from a trusted proxy the peer stays the client, while `X-Forwarded-Proto: https`, `X-Forwarded-Host` and `X-Forwarded-Prefix` are still honoured. No behavior changed. open-web-server is missing here, so I ran the pure-logic part alone with `rustc --test` (62 pass); `cargo test --workspace` was not run. Only Japanese and English were written; no translated documents were updated, so other languages remain not native-checked.
## 2026-12-08 追記: 接頭辞の「.」「...」・DEL文字の試験(自動の小さな保守) / Prefix dot and DEL test (small automated maintenance)
- **日本語**: `rporea::behind_proxy` に、`X-Forwarded-Prefix` の単独の `.`(`/a/./b`)は保たれ、`...` を含む値と DEL(0x7f)を含む値は捨てられることの試験を足しました(動作変更なし。`cargo test -p rporea --lib behind_proxy` 62件成功)。未了: `Forwarded`(RFC 7239)自体の対応は未実装。
- **English**: I added a test to `rporea::behind_proxy`: a single `.` segment in `X-Forwarded-Prefix` (`/a/./b`) is kept, while a value containing `...` or a DEL character (0x7f) is dropped. No behavior changed. `cargo test -p rporea --lib behind_proxy`: 62 pass. Still open: reading `Forwarded` (RFC 7239) is not implemented.
- English: AI-translated and AI-reviewed for native fluency; not yet checked by a human native speaker.

## 2026-12-08 追記: CIDR /1 の境界の試験(自動の小さな保守) / CIDR /1 boundary test (small automated maintenance)
- **日本語**: `Cidr` の `128.0.0.0/1` が IPv4 空間の後半(128.0.0.0〜255.255.255.255)にだけ一致し、127.255.255.255 と 0.0.0.0 には一致しないことの試験を足しました(動作変更なし)。兄弟の open-web-server が無い環境のため、hyper 依存部を除いた純粋なロジックを `rustc --test` で単独実行し64件成功(`cargo test --workspace` は未実行)。今回は文書の翻訳を更新していないため、他言語の訳はネイティブ確認前の扱いのままです。
- **English**: Added a test that `128.0.0.0/1` matches only the upper half of IPv4 (128.0.0.0 to 255.255.255.255) and not 127.255.255.255 or 0.0.0.0. No behavior changed. open-web-server is missing here, so I ran the pure-logic part alone with `rustc --test` (64 pass); `cargo test --workspace` was not run. No translated documents were updated, so other languages remain not native-checked.

## 2026-12-08 追記: strip_prefix の先頭スラッシュ無しと単独ドット接頭辞の試験(自動の小さな保守) / strip_prefix without leading slash and lone-dot prefix test (small automated maintenance)
- **日本語**: `rporea::behind_proxy` に、先頭が `/` でないパス(`app/x`)は接頭辞 `/app` で切り取られず元のままになること、接頭辞 `/./` は `/.` に整えられ `strip_prefix` で `/./x` が `/x` になることの試験を足しました(動作変更なし。`cargo test -p rporea --lib behind_proxy` 64件成功)。未了: `Forwarded`(RFC 7239)自体の対応は未実装。`cargo fmt -p rporea --check` は `examples/hello.rs` など既存の差分を示します(今回は未整形)。
- **English**: I added a test to `rporea::behind_proxy`: a path with no leading slash (`app/x`) is not stripped by the prefix `/app` and is returned unchanged, and a prefix of `/./` is tidied to `/.` so `strip_prefix` turns `/./x` into `/x`. No behavior changed. `cargo test -p rporea --lib behind_proxy`: 64 pass. Still open: reading `Forwarded` (RFC 7239) is not implemented. `cargo fmt -p rporea --check` reports existing differences such as `examples/hello.rs` (not reformatted this time).
- English: AI-translated and AI-reviewed for native fluency; not yet checked by a human native speaker.

## 2026-12-09 追記: 射影IPv6の /120 CIDR の試験(自動の小さな保守) / Mapped /120 CIDR test (small automated maintenance)
- **日本語**: `rporea::behind_proxy::Cidr` に、`::ffff:10.0.0.0/120` が IPv4 の `10.0.0.0/24` と同じ範囲(10.0.0.0〜10.0.0.255)に一致し、10.0.1.0 などには一致しないことの試験を足しました(動作変更なし)。兄弟の open-web-server が無い環境のため、hyper 依存部を除いた純粋なロジックを `rustc --test` で単独実行し66件成功(`cargo test --workspace` は未実行)。今回は文書の翻訳を更新していないため、他言語はネイティブ確認前の扱いのままです。
- **English**: I added a test that `::ffff:10.0.0.0/120` covers the same range as IPv4 `10.0.0.0/24` (10.0.0.0 to 10.0.0.255) and not 10.0.1.0 or others. No behavior changed. open-web-server is missing here, so I ran the pure-logic part alone with `rustc --test` (66 pass); `cargo test --workspace` was not run. No translated documents were updated, so other languages remain not native-checked.
## 2026-12-09 追記: 大文字の射影IPv6ホップの試験(自動の小さな保守) / Upper-case mapped hop test (small automated maintenance)
- **日本語**: `rporea::behind_proxy::resolve` に、`X-Forwarded-For` の大文字の IPv4射影IPv6ホップ(`::FFFF:10.0.0.5`)が信頼範囲なら飛ばされること、全ホップが射影の信頼アドレスなら最左がクライアントになることの試験を足しました(動作変更なし。`cargo test -p rporea --lib behind_proxy` 67件成功)。未了: `Forwarded`(RFC 7239)自体の対応は未実装。
- **English**: I added a test to `rporea::behind_proxy::resolve`: an upper-case IPv4-mapped IPv6 hop (`::FFFF:10.0.0.5`) inside the trusted range is skipped in `X-Forwarded-For`, and when every hop is a trusted mapped address the leftmost one is the client. No behavior changed. `cargo test -p rporea --lib behind_proxy`: 67 pass. Still open: reading `Forwarded` (RFC 7239) is not implemented.
- English: AI-translated and AI-reviewed for native fluency; not yet checked by a human native speaker.

## 2026-12-09 追記: X-Forwarded-For の重複・偽装の左側エントリの試験(自動の小さな保守) / Repeated and forged left XFF entries test (small automated maintenance)
- **日本語**: `rporea::behind_proxy::resolve` に、同じ信頼できないアドレスが重複していても、偽の左側エントリ(`6.6.6.6`)があっても、右から最初の信頼できないホップがクライアントになる試験を足しました(動作変更なし)。兄弟の open-web-server が無い環境のため、hyper 依存部を除いた純粋なロジックを `rustc --test` で単独実行し68件成功(`cargo test --workspace` は未実行)。日本語と英語のみ書き、翻訳文書は更新していないため、他言語はネイティブ確認前の扱いのままです。
- **English**: Added a test to `rporea::behind_proxy::resolve`: whether the same untrusted address is repeated or a forged left entry (`6.6.6.6`) is present, the first untrusted hop from the right is the client. No behavior changed. open-web-server is missing here, so I ran the pure-logic part alone with `rustc --test` (68 pass); `cargo test --workspace` was not run. Only Japanese and English were written; no translated documents were updated, so other languages remain not native-checked.
## 2026-12-09 追記: CIDR /32・/128 の試験(自動の小さな保守) / CIDR /32 and /128 test (small automated maintenance)
- **日本語**: `rporea::behind_proxy::Cidr` に、`0.0.0.0/32` と `::/128` がちょうど1アドレスにだけ一致し、`/128` は IPv4 に一致しないことの試験を足しました(動作変更なし。`cargo test -p rporea --lib behind_proxy` 69件成功)。未了: `Forwarded`(RFC 7239)自体の対応は未実装。
- **English**: I added a test to `rporea::behind_proxy::Cidr`: `0.0.0.0/32` and `::/128` each match exactly one address, and a `/128` never matches an IPv4 address. No behavior changed. `cargo test -p rporea --lib behind_proxy`: 69 pass. Still open: reading `Forwarded` (RFC 7239) is not implemented.
- English: AI-translated and AI-reviewed for native fluency; not yet checked by a human native speaker.

## 2026-12-09 追記: parse_list の空項目の試験(自動の小さな保守) / parse_list blank-entry test (small automated maintenance)
- **日本語**: `Cidr::parse_list` が、空・空白・タブだけの項目は飛ばし、その後ろの不正項目はエラーにすることの試験を足しました(動作変更なし)。兄弟の open-web-server が無い環境のため、hyper 依存部を除いた純粋なロジックを `rustc --test` で単独実行し70件成功(`cargo test --workspace` は未実行)。日本語と英語のみ書き、翻訳文書は更新していないため、他言語はネイティブ確認前の扱いのままです。
- **English**: Added a test that `Cidr::parse_list` skips blank, space-only and tab-only entries and still errors on a bad entry after them. No behavior changed. open-web-server is missing here, so I ran the pure-logic part alone with `rustc --test` (70 pass); `cargo test --workspace` was not run. Only Japanese and English were written; no translated documents were updated, so other languages remain not native-checked.
## 2026-12-09 追記: 空白だけの proto・接頭辞の試験(自動の小さな保守) / Whitespace-only proto and prefix test (small automated maintenance)
- **日本語**: `rporea::behind_proxy::resolve` に、信頼プロキシからの `X-Forwarded-Proto`・`X-Forwarded-Prefix` が空白だけのとき、http・接頭辞なしとなり `Host` と接続元が保たれることの試験を足しました(動作変更なし。`cargo test -p rporea --lib behind_proxy` 70件成功)。未了: `Forwarded`(RFC 7239)自体の対応は未実装。
- **English**: I added a test to `rporea::behind_proxy::resolve`: when a trusted proxy sends whitespace-only `X-Forwarded-Proto` and `X-Forwarded-Prefix`, the request is plain http with no prefix, and `Host` and the peer are kept. No behavior changed. `cargo test -p rporea --lib behind_proxy`: 70 pass. Still open: reading `Forwarded` (RFC 7239) is not implemented.
- English: AI-translated and AI-reviewed for native fluency; not yet checked by a human native speaker.

## 2026-12-09 追記: X-Forwarded-Host の末尾カンマと IPv6 ループバック信頼の試験(自動の小さな保守) / Trailing-comma host and IPv6 loopback trust test (small automated maintenance)
- **日本語**: `rporea::behind_proxy::resolve` に、`::1` を信頼プロキシとしたとき、`X-Forwarded-Host` の末尾カンマ(`app.example,`)でも先頭の値が使われ、`X-Forwarded-For` の前後の空白・大文字16進の IPv6(` 2001:DB8::7 `)が同じアドレスとして読まれることの試験を足しました(動作変更なし)。兄弟の open-web-server が無い環境のため、hyper 依存部を除いた純粋なロジックを `rustc --test` で単独実行し72件成功(`cargo test --workspace` は未実行)。翻訳文書は更新していないため、他言語はネイティブ確認前の扱いのままです。
- **English**: I added a test to `rporea::behind_proxy::resolve`: with `::1` as a trusted proxy, a trailing comma in `X-Forwarded-Host` (`app.example,`) still yields the first value, and an `X-Forwarded-For` entry with surrounding spaces and upper-case hex (` 2001:DB8::7 `) reads as the same IPv6 client. No behavior changed. open-web-server is missing here, so I ran the pure-logic part alone with `rustc --test` (72 pass); `cargo test --workspace` was not run. No translated documents were updated, so other languages remain not native-checked.

## 2026-12-09 追記: IPv6 /48 CIDR の境界の試験(自動の小さな保守) / IPv6 /48 CIDR boundary test (small automated maintenance)
- **日本語**: `rporea::behind_proxy::Cidr` に、`2001:db8:1::/48` が自分のネットワーク全体(先頭〜末尾)にだけ一致し、隣の /48 や IPv4 には一致しないことの試験を足しました(動作変更なし)。兄弟の open-web-server が無い環境のため、hyper 依存部を除いた純粋なロジックを `rustc --test` で単独実行し73件成功(`cargo test --workspace` は未実行)。未了: `Forwarded`(RFC 7239)自体の対応は未実装。
- **English**: I added a test that `2001:db8:1::/48` matches exactly its own network (first to last address) and neither the neighbouring /48 nor any IPv4 address. No behavior changed. open-web-server is missing here, so I ran the pure-logic part alone with `rustc --test` (73 pass); `cargo test --workspace` was not run. Still open: reading `Forwarded` (RFC 7239) is not implemented.
- English: AI-translated and AI-reviewed for native fluency; not yet checked by a human native speaker.

## 2026-12-09 追記: 信頼できない中間ホップがクライアントになる試験(自動の小さな保守) / Untrusted middle hop test (small automated maintenance)
- **日本語**: `rporea::behind_proxy::resolve` に、`X-Forwarded-For: 1.1.1.1, 2.2.2.2, 10.0.0.9` のように右端が信頼プロキシでも、右から最初の信頼できない中間ホップ(`2.2.2.2`)がクライアントになることの試験を足しました(動作変更なし)。兄弟リポジトリが無い環境のため、hyper 依存部を除いた純粋なロジックを `rustc --test` で単独実行し74件成功(`cargo test --workspace` は未実行)。翻訳文書は更新していないため、他言語はネイティブ確認前の扱いのままです。
- **English**: Added a test to `rporea::behind_proxy::resolve`: with `X-Forwarded-For: 1.1.1.1, 2.2.2.2, 10.0.0.9`, even though the rightmost hop is a trusted proxy, the first untrusted hop from the right (`2.2.2.2`) is the client. No behavior changed. Sibling repos are missing here, so I ran the pure-logic part alone with `rustc --test` (74 pass); `cargo test --workspace` was not run. No translated documents were updated, so other languages remain not native-checked.
## 2026-12-09 追記: 繰り返された X-Forwarded-* 行を結合して読む(自動の小さな保守) / Repeated X-Forwarded-* lines are joined (small automated maintenance)
- **日本語**: `rporea::behind_proxy::apply` が、同じ名前のヘッダーが複数行あるとき最初の1行しか読んでいなかったため、クライアントが先に付けた偽の行が、プロキシが追記した本物の行を隠せる不具合を直しました。RFC 9110 のとおり全行をカンマで結合して読みます(`joined_header`)。試験を1件足し `cargo test -p rporea --lib behind_proxy` 66件、`proxy_tests` 4件成功。未了: `Forwarded`(RFC 7239)自体の対応は未実装、実 nginx/Apache での複数行ヘッダーの通し確認は未実施。
- **English**: `rporea::behind_proxy::apply` read only the first line when a header was repeated, so a forged line sent by the client could hide the real line a proxy appended. It now joins all lines with a comma, as RFC 9110 allows (`joined_header`). One test added; `cargo test -p rporea --lib behind_proxy`: 66 pass, `proxy_tests`: 4 pass. Still open: reading `Forwarded` (RFC 7239) is not implemented, and a repeated-line check through real nginx/Apache has not been run.
- English: AI-translated and AI-reviewed for native fluency; not yet checked by a human native speaker.

## 2026-12-12 追記: Mojo から Reaxt のページ(rporea_page) / Reaxt SSR pages from Mojo

**日本語**
- RMojo の試験を最新の `origin/main`(別の作業コピー)で再実行: Rust 16件成功、変換器 `test_py2mojo.py` は WSL で13件(1件は飛ばし)成功。F:\RMojo 本体は別セッションが編集中のため触っていません。
- RPoRea の C ABI に `rporea_page(builder, path, tree_json)` を追加。Mojo・Python・C から、Reaxt のサーバー側描画のページを登録できる。木は文字列=テキスト、`["tag",{属性},子…]`=要素。テキストと属性値はエスケープされ、`on*` 属性と不正な名前は出力しない。JSON は RJSON の軽量版(serde_json 不使用、1MiB・深さ64・重複キー拒否)。不正な入力は `RPOREA_E_ARG`(-5)。
- 実測(WSL Ubuntu-24.04、Mojo 1.2.0): `rporea-ffi` の Rust 試験3件成功。Mojo の `test_page.mojo`(`<Mojo>` が `&lt;Mojo&gt;` で返り200)、`test_rporea.mojo`、`test_callback.mojo` すべて ALL OK。
- 未了: RMojo(Python 構文)から `rporea_page` を呼ぶ見本、状態を持つ部品、COBOL・C・C#・F#・Perl・PHP・Ruby などとの相互変換の拡充(各変換器の PORTING.md の「次」を参照)。

**English**
- Re-ran RMojo's tests on a fresh copy of `origin/main`: 16 Rust tests pass and the converter's `test_py2mojo.py` passes 13 tests on WSL (1 skipped). F:\RMojo itself is being edited by another session and was not touched.
- RPoRea's C ABI gained `rporea_page(builder, path, tree_json)`: Mojo, Python and C can register Reaxt server-side-rendered pages. A tree is a string (text) or `["tag",{attrs},children…]` (element). Text and attribute values are escaped; `on*` attributes and invalid names are not emitted. JSON is read with RJSON's light parser (no serde_json; 1 MiB, depth 64, duplicate keys rejected). Bad input returns `RPOREA_E_ARG` (-5).
- Measured (WSL Ubuntu-24.04, Mojo 1.2.0): 3 Rust tests of `rporea-ffi` pass; Mojo `test_page.mojo` (`<Mojo>` comes back as `&lt;Mojo&gt;`, 200), `test_rporea.mojo` and `test_callback.mojo` all print ALL OK.
- Open: a sample calling `rporea_page` from RMojo (Python syntax), stateful components, and wider conversions among COBOL, C, C#, F#, Perl, PHP, Ruby and others (see the "next" items in each converter's PORTING.md).

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`F:\runo\PORTING.md` 末尾「Mojo から Reaxt のページ」を読み、RMojo から `rporea_page` を呼ぶ見本と、各変換器(RMojo・pl2pl・2RPoRea・2RFastAPI・RKintone)の「次」を確認なしで進めてください。F:\RMojo は別セッションが編集中なので、`git status` が汚れていれば触らず別の作業コピーで。実測してから完了、秘密は書かない、新RESTなし、返答は日本語のみ。
- English: Continuing. Read "Reaxt SSR pages from Mojo" at the end of `F:\runo\PORTING.md`; do a sample calling `rporea_page` from RMojo and the "next" items of each converter without asking. F:\RMojo may be edited by another session: if `git status` is dirty, use a separate working copy. Verify before done, no secrets, no new REST, reply in Japanese.

## RPoRea — shared review / 共通レビュー

Keep request data on the native host and load the browser runtime only where needed.

リクエスト固有のデータ処理はネイティブ側に置き、必要な箇所だけブラウザー実行環境を読み込みます。

Use the checks in [AGENTS.md](AGENTS.md) for Claude, ChatGPT and Codex. / Claude、ChatGPT、Codex で同じ確認手順を使います。

## RPoRea — proposal review / 設計案の確認

Test two simultaneous sessions for isolation and check callback lifetime through shutdown.

同時に2セッションを用意して状態の分離を調べ、終了時までコールバックの寿命を確認します。

Check [PORTING.md](PORTING.md) and [POLICY.md](POLICY.md). Keep proposals separate from measured results. / 設計案と実測結果を区別します。 [AGENTS.md](AGENTS.md)

## Open choice / 未決の選択肢

Compare a single approach with a hybrid and selective reuse. Explain the added maintenance cost for solo and team projects. Keep the following trial provisional. / 単独採用、併用、長所だけを取り入れる案を比較し、個人・チーム別に保守負担を示します。以下は未決の試行案です。

Try file paths for pages and typed modules for authorization. Reject duplicate routes and test guard coverage.

ページはファイル、認可は型付きモジュールで試し、重複経路を拒否してガードの適用漏れを調べます。
