# RPoRea お引越し・再開

## RGraphQL の移植と検証 / Porting and testing RGraphQL

`rporea::RGraphQL` と `rporea::persisted_queries` は RPoem と同じ実装です。アプリケーションが登録処理を呼び出す必要があります。

`rporea::RGraphQL` and `rporea::persisted_queries` refer to RPoem’s implementation. Applications must invoke registration explicitly.

以下のリポジトリを同じ親ディレクトリに配置し、`RPoRea` のルートで実行します。

Check out the following repositories as siblings and run the commands from `RPoRea`.

`RPoRea, Reaxt, RPoem, RJSON, open-web-server, RS-SmartTCP, open-raid-z, open-cpu, open-cuda, open-directx`

```sh
cargo test -p rporea -p rporea-ffi
```

移植時は旧関数と新しい入口で同じ Query と Mutation を比較します。Subscription の構文は新しい入口で検証します。同梱版の更新では `crates/rgraphql/SOURCE` の参照先とソースを照合してください。両方の保存処理で未定義変数や構文エラーを拒否し、ハッシュから旧文書を復元できることを確認します。

Compare query and mutation results through both APIs. Test subscription parsing through the new facade. For bundled builds, compare sources against `crates/rgraphql/SOURCE`. Verify rejection of undefined variables and syntax errors on both write paths and confirm retrieval by existing hashes.

パーサー比較は正常7例の操作数とフラグメント数、不正3例の拒否を対象とします。実行結果の完全一致や通信性能を保証する試験ではありません。

Parser comparison covers operation and fragment counts for seven valid inputs and rejection of three malformed inputs. It does not establish execution parity or throughput.

兄弟ディレクトリに `Reaxt` `RPoem` `open-cosmo` `open-web-server`(RPoem が依存)を clone してから始める。

## 日本語

**現状(正直に)**: できている=RPoRea の入口と Python 連携、認証ヘッダの条件付き転送、分身ホスティングの土台(open-web-server と RPoem で、実プロセスの起動と振り分けを確認)、aruaru-llm の同時実行制限(本番で稼働)。まだ=1か所への入れ替え配備、サイトごとの分離(別ユーザー・メモリ制限)、open-cuda・open-directx・open-cpu を共有基盤として呼ぶ統合、公開ページ。上の完成イメージは目標で、全部できたわけではありません。

1. ビルド: `cargo build -p rporea-ffi`
2. 試験: `py -3 bindings/python/test_rporea.py`(`python binding OK` が出れば成功)
3. 次の作業: open-cosmo のルーターに Reaxt のサブグラフを合成して確認する。

## English

**Where we are (honestly)**: done: the RPoRea entry point and Python support, conditional forwarding of credentials, the base of shadow-clone hosting (real processes started and routed in open-web-server and RPoem), aruaru-llm's concurrency limit (live in production). Not yet: one-place install and deployment, per-site isolation (separate users, memory limits), calling open-cuda, open-directx and open-cpu as shared services, the public pages. The goal above is a target, not something already finished.

1. Build: `cargo build -p rporea-ffi`
2. Test: `py -3 bindings/python/test_rporea.py` (success prints `python binding OK`)
3. Next: join Reaxt's subgraph with the open-cosmo router and check it.

## 简体中文

**现状(如实说明)**:已完成:RPoRea 的入口和 Python 支持、认证头的有条件转发、分身托管的基础(在 open-web-server 和 RPoem 中验证了真实进程的启动和分流)、aruaru-llm 的并发限制(已在线上运行)。尚未完成:一处安装与部署、按网站隔离(独立用户、内存限制)、把 open-cuda、open-directx、open-cpu 作为共享服务来调用、公开页面。上面的样子是目标,并非全部已经做好。

1. 构建:`cargo build -p rporea-ffi`
2. 测试:`py -3 bindings/python/test_rporea.py`(成功时会显示 `python binding OK`)
3. 下一步:把 Reaxt 的子图接到 open-cosmo 路由器上并验证。

## 繁體中文(台灣)

**現況(如實說明)**:已完成:RPoRea 的入口與 Python 支援、認證標頭的有條件轉送、分身代管的基礎(在 open-web-server 與 RPoem 中驗證了真實行程的啟動與分流)、aruaru-llm 的並行上限(已在正式環境運作)。尚未完成:一處安裝與部署、依網站隔離(獨立使用者、記憶體限制)、把 open-cuda、open-directx、open-cpu 當作共用服務來呼叫、公開頁面。上面的樣子是目標,並非全都已經做好。

1. 建置:`cargo build -p rporea-ffi`
2. 測試:`py -3 bindings/python/test_rporea.py`(成功時會顯示 `python binding OK`)
3. 下一步:把 Reaxt 的子圖接到 open-cosmo 路由器上並驗證。

## 한국어

**현재 상태(솔직하게)**: 된 것: RPoRea 진입점과 Python 연동, 인증 헤더의 조건부 전달, 분신 호스팅의 기초(open-web-server와 RPoem에서 실제 프로세스 시작과 분배를 확인), aruaru-llm의 동시 실행 제한(운영 중). 아직인 것: 한 곳 설치·배포, 사이트별 분리(별도 사용자, 메모리 제한), open-cuda·open-directx·open-cpu를 공유 서비스로 호출하는 통합, 공개 페이지. 위의 모습은 목표이며 전부 끝난 것은 아닙니다.

1. 빌드: `cargo build -p rporea-ffi`
2. 시험: `py -3 bindings/python/test_rporea.py` (성공하면 `python binding OK`가 나옵니다)
3. 다음 작업: Reaxt의 서브그래프를 open-cosmo 라우터에 붙여서 확인합니다.

## Deutsch

**Wo wir stehen (ehrlich)**: Fertig: der Einstieg von RPoRea und die Python-Anbindung, die bedingte Weitergabe von Anmeldedaten, die Grundlage für Schattendoppelgänger-Hosting (echte Prozesse in open-web-server und RPoem gestartet und verteilt), das Gleichzeitigkeitslimit von aruaru-llm (produktiv). Noch offen: Installation und Auslieferung an einer Stelle, Trennung pro Website (eigene Benutzer, Speicherlimits), Aufruf von open-cuda, open-directx und open-cpu als gemeinsame Dienste, die öffentlichen Seiten. Das Ziel oben ist ein Vorhaben, nicht etwas schon Fertiges.

1. Bauen: `cargo build -p rporea-ffi`
2. Testen: `py -3 bindings/python/test_rporea.py` (bei Erfolg erscheint `python binding OK`)
3. Als Nächstes: den Subgraph von Reaxt mit dem open-cosmo-Router zusammenbringen und prüfen.

## Français

**Où nous en sommes (honnêtement)** : fait : le point d'entrée de RPoRea et le lien avec Python, la transmission conditionnelle des identifiants, la base de l'hébergement par clones d'ombre (vrais processus lancés et aiguillés dans open-web-server et RPoem), la limite de concurrence d'aruaru-llm (en production). Pas encore : l'installation et le déploiement en un seul endroit, l'isolation par site (utilisateurs séparés, limites de mémoire), l'appel d'open-cuda, open-directx et open-cpu comme services partagés, les pages publiques. L'objectif ci-dessus est une cible, pas quelque chose de déjà terminé.

1. Compiler : `cargo build -p rporea-ffi`
2. Tester : `py -3 bindings/python/test_rporea.py` (en cas de succès : `python binding OK`)
3. Ensuite : relier le sous-graphe de Reaxt au routeur open-cosmo et le vérifier.

## Español

**Dónde estamos (con franqueza)**: hecho: el punto de entrada de RPoRea y el enlace con Python, el reenvío condicional de credenciales, la base del alojamiento con clones de sombra (procesos reales iniciados y enrutados en open-web-server y RPoem), el límite de concurrencia de aruaru-llm (en producción). Falta: instalación y despliegue en un solo lugar, aislamiento por sitio (usuarios separados, límites de memoria), llamar a open-cuda, open-directx y open-cpu como servicios compartidos, las páginas públicas. El objetivo de arriba es una meta, no algo ya terminado.

1. Compilar: `cargo build -p rporea-ffi`
2. Probar: `py -3 bindings/python/test_rporea.py` (si sale bien, muestra `python binding OK`)
3. Siguiente: unir el subgrafo de Reaxt con el enrutador de open-cosmo y comprobarlo.

## Português (Brasil)

**Onde estamos (com sinceridade)**: pronto: o ponto de entrada do RPoRea e a ligação com Python, o repasse condicional de credenciais, a base da hospedagem com clones de sombra (processos reais iniciados e roteados no open-web-server e no RPoem), o limite de concorrência do aruaru-llm (em produção). Ainda não: instalação e implantação em um só lugar, isolamento por site (usuários separados, limites de memória), chamar open-cuda, open-directx e open-cpu como serviços compartilhados, as páginas públicas. O objetivo acima é uma meta, não algo já concluído.

1. Compilar: `cargo build -p rporea-ffi`
2. Testar: `py -3 bindings/python/test_rporea.py` (se der certo, aparece `python binding OK`)
3. Próximo passo: juntar o subgrafo do Reaxt ao roteador do open-cosmo e conferir.

## Русский

**Где мы сейчас (честно)**: готово: точка входа RPoRea и связь с Python, условная передача учётных данных, основа хостинга на «теневых клонах» (реальные процессы запускаются и распределяются в open-web-server и RPoem), ограничение параллельности в aruaru-llm (работает в продакшене). Ещё нет: установка и развёртывание в одном месте, изоляция по сайтам (отдельные пользователи, лимиты памяти), вызов open-cuda, open-directx и open-cpu как общих служб, публичные страницы. Цель выше — это задача на будущее, а не уже готовое.

1. Сборка: `cargo build -p rporea-ffi`
2. Проверка: `py -3 bindings/python/test_rporea.py` (при успехе выводится `python binding OK`)
3. Дальше: подключить подграф Reaxt к маршрутизатору open-cosmo и проверить.

## 2026-11-19 更新: 複数サブグラフにまたがる問い合わせ(3姉妹共通) / Cross-subgraph queries (shared by the three sisters)

### 日本語
`open-cosmo` のゲートウェイが、複数のサブグラフ(別々のサーバー)にまたがる問い合わせを扱えるようになりました。`Reaxt`・`RPoRea`・`open-cosmo` は常に同時に開発しているため、3つのリポジトリに同じ内容を書いています。

- **分割と統合**: 読み取り専用の問い合わせで、最上位のフィールドが別々のサブグラフにあるときは、サブグラフごとの問い合わせに分け、同時に実行して、結果を1つにまとめます。
- **`@key` による結合(1段)**: `@key` を持つ型について、サブグラフAが返した `id` を使い、サブグラフBの `_entities` に問い合わせて、Aにないフィールドを足します。
- **従来どおり拒否するもの**: 変更系(mutation)が複数のサブグラフにまたがる問い合わせ、リモートとローカルが混ざる問い合わせ、フラグメントやディレクティブを含む分割対象の問い合わせ。
- **確認済み**: 擬似サブグラフでの試験(gateway 44件、federation 13件)に成功。Reaxt の実サーバーが返す SDL も、`compose` と管理 RPC `ComposeFederation` で受け付けられます。
- **未了**: 複数段にわたる入れ子の結合、`@requires` / `@provides`、実際の Reaxt サーバーを複数並べた通し確認(今のサンプルは同じフィールド名を持つため、振り分けの確認にはサンプルの追加が必要)。

### English
The `open-cosmo` gateway can now handle queries that span several subgraphs (separate servers). `Reaxt`, `RPoRea` and `open-cosmo` are always developed together, so all three repositories carry this same note.

- **Split and merge**: for a read-only query whose top-level fields live in different subgraphs, the gateway builds one sub-query per subgraph, runs them concurrently, and merges the results.
- **`@key` joins (one level)**: for a type that has `@key`, the gateway takes the `id` returned by subgraph A and asks subgraph B, through `_entities`, for the fields A does not have.
- **Still rejected**: mutations that span subgraphs, queries that mix remote and local fields, and split queries that contain fragments or directives.
- **Verified**: tests against fake subgraphs pass (gateway 44, federation 13). The SDL served by a real Reaxt server is accepted by `compose` and by the admin RPC `ComposeFederation`.
- **Open**: joins nested more than one level, `@requires` / `@provides`, and a run with several real Reaxt servers (the current example exposes the same field names, so a second example is needed to check routing).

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

## 2026-11-24 追記: behind_proxy の信頼境界の試験 / behind_proxy trust-boundary test
- **日本語**: 信頼できない接続元で `X-Forwarded-*` を無視すること、`X-Forwarded-For` が最初の信頼できない転送元で止まること、プロトコルの大文字小文字、入れ子の接頭辞の試験を追加(動作変更なし、9件成功)。未了: `serve` への組み込み、実 Apache/nginx での通し試験。
- **English**: Added tests for ignoring `X-Forwarded-*` from untrusted peers, `X-Forwarded-For` stopping at the first untrusted hop, case-insensitive protocol, and nested prefixes (no behavior change, 9 pass). Open: wiring into `serve`, and an end-to-end run with real Apache/nginx.

## 2026-11-25 現況・未了 / Status and open items

### 日本語

現状: RPoem と Reaxt を合わせたもの(Rust 基本、C ABI あり)。最近は behind_proxy(信頼するプロキシの X-Forwarded-* とパス接頭辞)と Apache・nginx の手引きを追加し、信頼しない接続元・IPv6・プロトコルの大文字小文字・入れ子の接頭辞などの試験を足した。残り: Mac・iPhone の実機での確認(ここには実機がありません)。翻訳: AI 翻訳(ja/en 以外)、ネイティブの確認はまだです。

### English

Status: RPoem and Reaxt combined (Rust first, with a C ABI). Recently behind_proxy (trusted X-Forwarded-* headers and path prefix) and an Apache/nginx guide were added, with tests for untrusted peers, IPv6, protocol case and nested prefixes. Open: checks on a real Mac and iPhone (no such devices here). Translations: AI-translated (other than ja/en), not yet checked by native speakers.

<!-- directive-20261125-1130 -->
## 2026-11-25 指示(11:30 まで確認不要) / Directive (no confirmation until 11:30)
**日本語**: 2026-11-25 11:30 まで、未了は確認なしで完成まで自動で進める。需要が少ない・必要性が低いと判断される、あるいは1から大規模に作り直す必要があっても、別の方式で済ませず、正面から作り直す。同時に開発する対象: COBOL_to・Java_to・RFastAPI・2RFastAPI(他の言語・フレームワークから RFastAPI 互換へ。Node.js・TypeScript は例外的に選べ、選ばない選択も可能)・RMojo・RPoRea(RPoem と Reaxt の統合)・2RPoRea(他の言語・フレームワークから RPoRea へ)・Reaxt(React+Next.js+ Nest.js の統合)。1つ変えたら他を確認し、README・CLAUDE・PORTING・POLICY を日英で同じ日に更新する。
**English**: Until 2026-11-25 11:30, carry unfinished work through to completion automatically without asking. Even if demand looks low or a large from-scratch rewrite is needed, do not substitute another approach; do the real work. Developed together: COBOL_to, Java_to, RFastAPI, 2RFastAPI (converts other languages and frameworks to RFastAPI-compatible code; Node.js and TypeScript are an optional exception and choosing neither is allowed), RMojo, RPoRea (RPoem and Reaxt integrated), 2RPoRea (converts other languages and frameworks to RPoRea) and Reaxt (React + Next.js + Nest.js integrated). When one changes, check the others and update README, CLAUDE, PORTING and POLICY in Japanese and English the same day.

<!-- directive-20261125-mojo -->
## 2026-11-25 追記: RFastAPI は Mojo から使えること / Addendum: RFastAPI must be usable from Mojo
**日本語**: RFastAPI は **Mojo から使用できる仕様**を保つ(Python 構文・Rust 実装・Mojo 対応、Windows では RMojo の `compat/wsl-bridge` 経由で WSL 上の Mojo を使う)。2RFastAPI の変換結果も Mojo から使えること。現状: `mojo/` は参照実装で、段階B・Cのサーバーは実験的。Mojo からの呼び出しの実機確認は、確認済みの範囲だけを「確認済み」と書く。11:30 まで確認なしで自動で進める。
**English**: RFastAPI keeps the **specification of being usable from Mojo** (Python syntax, Rust core, Mojo support; on Windows the real Mojo in WSL is driven through RMojo's `compat/wsl-bridge`). Output of 2RFastAPI must be usable from Mojo too. Current state: `mojo/` is a reference implementation and its stage B/C servers are experimental. Only what was actually run is called "verified". Continue automatically without asking until 11:30.

## 2026-11-25 追記: behind_proxy の多段転送の試験 / behind_proxy multi-hop test
- **日本語**: 多段の信頼プロキシ・`X-Forwarded-Host` の複数値・接頭辞と同じパスの試験を追加(動作変更なし、11件成功)。未了: `serve` への自動組み込み、実 Apache/nginx での通し試験。
- **English**: Added tests for multi-hop trusted proxies, multiple `X-Forwarded-Host` values and a path equal to the prefix (no behavior change, 11 pass). Still open: wiring into `serve` and an end-to-end run with real Apache/nginx.
- English: AI-translated and AI-reviewed for native fluency; not yet checked by a human native speaker.
## 2026-11-25 追記: 実際の nginx と Apache を前に置いた試験 / Real nginx and Apache in front of RPoRea
**日本語**: WSL(Ubuntu-24.04)に nginx と Apache(mod_proxy)を入れ、127.0.0.1 だけで待ち受けて RPoRea の `hello` と、ヘッダーを返す試験用サーバーの前に置きました(`scripts-proxy-test.sh`)。両方とも `/app/` が 200 で「Hello from RPoRea」、`/echo/x/y` ではパスが `/x/y` に切り取られ、`X-Forwarded-For` が「元の値, 127.0.0.1」と追記され、`X-Forwarded-Prefix` が付き、Host が保たれることを確認しました(nginx は `$host`、Apache は `ProxyPreserveHost On`)。未了: `behind_proxy` を `serve` へ組み込む、WebSocket・h2c の転送試験、https 終端の `X-Forwarded-Proto` の実確認。
**English**: nginx and Apache (mod_proxy) were installed in WSL (Ubuntu-24.04), bound to 127.0.0.1 only, in front of RPoRea's `hello` and a header-echo test backend (`scripts-proxy-test.sh`). On both, `/app/` returns 200 with "Hello from RPoRea"; on `/echo/x/y` the path is stripped to `/x/y`, `X-Forwarded-For` is appended ("original, 127.0.0.1"), `X-Forwarded-Prefix` is set and Host is preserved (nginx `$host`, Apache `ProxyPreserveHost On`). Open: wire `behind_proxy` into `serve`, WebSocket/h2c forwarding tests, and a real `X-Forwarded-Proto` check behind TLS termination.

## 2026-11-25 追記: behind_proxy の空の信頼リストと空白ヘッダーの試験(自動の小さな保守) / Empty trust list and blank-header test (small automated maintenance)
- **日本語**: `rporea::behind_proxy` に、信頼プロキシが空ならループバックの接続元でも通常のクライアント扱い(`X-Forwarded-*` を無視)になること、空白だけの `X-Forwarded-Host` は `Host` に戻ること、空白だけの接頭辞は空のままであることの試験を足しました(動作変更なし。`cargo test -p rporea behind_proxy` 14件成功)。未了: `serve` への自動組み込み、WebSocket/h2c の転送試験。日本語と英語のみ書き、ほかの言語の訳は作っていません(ネイティブ確認前の扱いのまま)。
- **English**: I added a test to `rporea::behind_proxy`: with an empty trust list even a loopback peer is an ordinary client (`X-Forwarded-*` ignored); a blank `X-Forwarded-Host` falls back to `Host`; a blank prefix stays empty. No behavior changed. `cargo test -p rporea behind_proxy`: 14 pass. Still open: wiring into `serve` and WebSocket/h2c forwarding tests. Only Japanese and English were written; no other translations were produced (they remain not native-checked).

## 2026-11-25 追記: behind_proxy のホスト無し・角括弧IPv6の試験(自動の小さな保守) / No-host and bracketed-IPv6 test (small automated maintenance)
- **日本語**: `rporea::behind_proxy` に、`Host` も `X-Forwarded-Host` も無いとき `host` が `None` になること、`X-Forwarded-For` の角括弧つきIPv6(`[2001:db8::1]`)は不正値として扱い接続元を保つことの試験を足しました(動作変更なし。`cargo test -p rporea behind_proxy` 16件成功)。未了: `serve` への自動組み込み、WebSocket/h2c の転送試験。
- **English**: I added a test to `rporea::behind_proxy`: with neither `Host` nor `X-Forwarded-Host`, `host` is `None`; a bracketed IPv6 literal (`[2001:db8::1]`) in `X-Forwarded-For` is treated as invalid and the peer is kept. No behavior changed. `cargo test -p rporea behind_proxy`: 16 pass. Still open: wiring into `serve` and WebSocket/h2c forwarding tests.
- English: AI-translated and AI-reviewed for native fluency; not yet checked by a human native speaker.

## 2026-11-25 追記: behind_proxy の X-Forwarded-Proto の試験(自動の小さな保守) / X-Forwarded-Proto test (small automated maintenance)
- **日本語**: `rporea::behind_proxy` に、`X-Forwarded-Proto` は先頭の値だけを見ること(`http, https` は https にならない)、前後の空白と大文字小文字は許容すること、`wss` や空の値は https として扱わないことの試験を足しました(動作変更なし。`cargo test -p rporea behind_proxy` 19件成功)。未了: `serve` への自動組み込み、WebSocket/h2c の転送試験。
- **English**: I added a test to `rporea::behind_proxy`: only the first `X-Forwarded-Proto` value counts (`http, https` is not https), surrounding spaces and letter case are tolerated, and `wss` or an empty value is never treated as https. No behavior changed. `cargo test -p rporea behind_proxy`: 19 pass. Still open: wiring into `serve` and WebSocket/h2c forwarding tests.
- English: AI-translated and AI-reviewed for native fluency; not yet checked by a human native speaker.

## 2026-11-25 追記: behind_proxy の接頭辞リストとCIDR空白の試験(自動の小さな保守) / Prefix-list and CIDR-space test (small automated maintenance)
- **日本語**: `rporea::behind_proxy` に、`X-Forwarded-Prefix` が空白つきのカンマ区切り(`/a, /b`)なら捨てられること、大文字小文字は保たれること、CIDR の前後・スラッシュ周りの空白は許容され、空白だけ・`10.0.0.0/` は不正になることの試験を足しました(動作変更なし。`cargo test -p rporea behind_proxy` 22件成功)。未了: `serve` への自動組み込み、WebSocket/h2c の転送試験。
- **English**: I added a test to `rporea::behind_proxy`: an `X-Forwarded-Prefix` that is a comma list with a space (`/a, /b`) is dropped, letter case is kept, spaces around a CIDR and around its slash are tolerated, and a blank string or `10.0.0.0/` is invalid. No behavior changed. `cargo test -p rporea behind_proxy`: 22 pass. Still open: wiring into `serve` and WebSocket/h2c forwarding tests.
- English: AI-translated and AI-reviewed for native fluency; not yet checked by a human native speaker.

## 2026-11-25 追記: behind_proxy の IPv4射影IPv6 CIDR を正規化(自動の小さな保守) / IPv4-mapped IPv6 CIDR normalised (small automated maintenance)
- **日本語**: 信頼プロキシの設定に `::ffff:10.0.0.0/104` のような IPv4射影IPv6の CIDR を書いても、IPv4 の `10.0.0.0/8` と同じに扱うようにしました(`Cidr::parse`)。これまでは接続元の側だけ正規化していたため、この書き方では一致しませんでした。試験を1件足し `cargo test -p rporea behind_proxy` 24件成功。未了: `serve` への自動組み込み、WebSocket/h2c の転送試験。
- **English**: A trusted-proxy CIDR written as IPv4-mapped IPv6 (such as `::ffff:10.0.0.0/104`) is now treated the same as the plain IPv4 `10.0.0.0/8` (`Cidr::parse`). Before, only the peer address was normalised, so this spelling never matched. One test added; `cargo test -p rporea behind_proxy`: 24 pass. Still open: wiring into `serve` and WebSocket/h2c forwarding tests.
- AI-translated and AI-reviewed for native fluency (English); not yet checked by a human native speaker.

## 2026-11-26 追記: behind_proxy のデュアルスタック接続元の通し試験(自動の小さな保守) / Dual-stack peer end-to-end test (small automated maintenance)
- **日本語**: `rporea::behind_proxy::resolve` に、デュアルスタックのソケットが報告する `::ffff:127.0.0.1` の接続元が、信頼プロキシとして通しで認められ `X-Forwarded-*` が使われること、信頼されない射影接続元ではヘッダーが無視されることの試験を足しました(動作変更なし。`cargo test -p rporea behind_proxy` 27件成功)。未了: `serve` への自動組み込み、WebSocket/h2c の転送試験。
- **English**: I added a test to `rporea::behind_proxy::resolve`: a peer reported as `::ffff:127.0.0.1` by a dual-stack socket is trusted end to end and its `X-Forwarded-*` headers are used, while an untrusted mapped peer has them ignored. No behavior changed. `cargo test -p rporea behind_proxy`: 27 pass. Still open: wiring into `serve` and WebSocket/h2c forwarding tests.
- AI-written English, re-read as a careful editor; not yet checked by a human native speaker.

## 2026-11-26 追記: behind_proxy の短い射影IPv6 CIDR の試験(自動の小さな保守) / Short mapped-CIDR test (small automated maintenance)
- **日本語**: `rporea::behind_proxy` に、`::ffff:10.0.0.0/64` のように射影接頭辞(96ビット)より短い CIDR は通常のIPv6範囲のままで、IPv4 の接続元には一致しないことの試験を足しました(動作変更なし。`cargo test -p rporea behind_proxy` 28件成功)。未了: `serve` への自動組み込み、WebSocket/h2c の転送試験。
- **English**: I added a test to `rporea::behind_proxy`: a CIDR shorter than the 96-bit mapped prefix, such as `::ffff:10.0.0.0/64`, stays a plain IPv6 range and never matches an IPv4 peer. No behavior changed. `cargo test -p rporea behind_proxy`: 28 pass. Still open: wiring into `serve` and WebSocket/h2c forwarding tests.
- AI-translated and AI-reviewed for native fluency (English); not yet checked by a human native speaker.

## 2026-11-26: behind_proxy non-ASCII prefix test / 非ASCII接頭辞の試験
- 日本語: `behind_proxy` に、非ASCII接頭辞は保持、全角空白・NULを含む接頭辞は破棄する試験を追加(動作変更なし、単独 `rustc --test` で30件成功)。
- English: Added a `behind_proxy` test: a non-ASCII prefix is kept, and a prefix with a full-width space or NUL is dropped (no behavior change; 30 pass via standalone `rustc --test`).

## 2026-11-26 追記: behind_proxy の混在アドレス族の試験 / Mixed-family test
**日本語**: 異なるアドレス族(IPv4/IPv6)の信頼ホップが混ざる連鎖とタブ区切りの試験を追加(動作変更なし、31件成功)。未了: `serve` への組み込み、WebSocket/h2c。
**English**: Added a test for chains mixing IPv4 and IPv6 trusted hops, and for tab separators (no behavior change, 31 pass). Open: wiring into `serve`, WebSocket/h2c.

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

## 2026-11-26 追記: trusted_from_env の試験 / trusted_from_env test
- **日本語**: `behind_proxy::trusted_from_env` の試験を追加(動作変更なし、34件成功)。未了: WebSocket/h2c 転送試験、TLS 終端背後の実確認。
- **English**: Added a test for `behind_proxy::trusted_from_env` (no behavior change, 34 pass). Still open: WebSocket/h2c forwarding tests and a real check behind TLS termination.

## 2026-11-27 追記: cargo test --workspace / Update
**日本語**: WSL(Ubuntu-24.04)で cargo test --workspace を実行し、36件+2件が成功、失敗0(未了だった項目を実測で確認)。残り: WebSocket・h2c 転送試験、TLS終端の背後での X-Forwarded-Proto、open-runo-appserver 連携。
**English**: cargo test --workspace in WSL (Ubuntu-24.04): 36 + 2 tests pass, 0 failed (previously unrun item now measured). Open: WebSocket/h2c forwarding tests, X-Forwarded-Proto behind TLS termination, open-runo-appserver link.

## 2026-11-27 追記: h2c の直接接続の実測 / h2c direct connection measured
**日本語**: `whoami` 例(`start_route`、127.0.0.1のみ)に curl で接続: HTTP/1.1=200、`--http2-prior-knowledge`(h2c)=200・HTTP/2、`--http2`(Upgrade)=200 だが HTTP/1.1 のまま(Upgrade での h2 昇格は行われない)。いずれも `xff_leaked=false`。**未確認**: プロキシ(nginx/Apache)経由の h2c 転送、WebSocket(RPoRea に WebSocket の処理コードが無いため、まず実装が要る)。
**English**: Against the `whoami` example (`start_route`, 127.0.0.1 only) with curl: HTTP/1.1 = 200; `--http2-prior-knowledge` (h2c) = 200 over HTTP/2; `--http2` (Upgrade) = 200 but stays on HTTP/1.1 (no h2 upgrade via Upgrade). All show `xff_leaked=false`. **Not verified**: h2c forwarding through nginx/Apache, and WebSocket (RPoRea has no WebSocket handling code, so it must be implemented first).

## 2026-11-27 追記: TLS終端の背後での X-Forwarded-Proto を実測 / X-Forwarded-Proto behind TLS termination measured
**日本語**: `scripts-proxy-tls-test.sh`(WSL Ubuntu-24.04、使い捨ての自己署名証明書、127.0.0.1:18443 のみ)で、nginx が TLS を終端して `whoami` 例へ転送。クライアントが `X-Forwarded-Proto: http` と `X-Forwarded-For: 9.9.9.9` を偽って送っても、nginx が `$scheme` で上書きし、アプリは `proto=https client=9.9.9.9 prefix=/who xff_leaked=false` を受け取った。**注意**: 信頼するプロキシ(127.0.0.1)からの値はそのまま信じるので、プロキシ側で必ず上書きすること(直接接続で偽ると `proto=https` になる=信頼設定が前提)。**未確認**: Apache の TLS 終端、h2c のプロキシ転送、WebSocket(実装なし)、open-runo-appserver 連携。
**English**: With `scripts-proxy-tls-test.sh` (WSL Ubuntu-24.04, throwaway self-signed certificate, 127.0.0.1:18443 only), nginx terminates TLS and forwards to the `whoami` example. Even when the client forges `X-Forwarded-Proto: http` and `X-Forwarded-For: 9.9.9.9`, nginx overwrites the proto with `$scheme` and the app received `proto=https client=9.9.9.9 prefix=/who xff_leaked=false`. **Caution**: values from a trusted proxy (127.0.0.1) are believed as is, so the proxy must always overwrite them (a forged direct connection from a trusted address yields `proto=https`; this relies on the trust setting). **Not verified**: Apache TLS termination, h2c forwarding through a proxy, WebSocket (not implemented), the open-runo-appserver link.

## 2026-11-27 追記: Apache の TLS 終端も実測 / Apache TLS termination measured
**日本語**: `scripts-proxy-tls-apache-test.sh`(WSL Ubuntu-24.04、使い捨ての自己署名証明書、127.0.0.1:18444 のみ)で、Apache が TLS を終端して `whoami` へ転送。クライアントが偽った `X-Forwarded-Proto: http`・`X-Forwarded-For: 9.9.9.9` に対し、アプリは `proto=https client=9.9.9.9 prefix=/who xff_leaked=false` を受け取った(nginx と同じ結果)。**落とし穴**: Apache の systemd は PrivateTmp のため `/tmp` の証明書が見えず起動に失敗する(`/etc/apache2/` 配下に置く)。**未確認**: プロキシ経由の h2c 転送、WebSocket(実装なし)、open-runo-appserver 連携。
**English**: With `scripts-proxy-tls-apache-test.sh` (WSL Ubuntu-24.04, throwaway self-signed certificate, 127.0.0.1:18444 only), Apache terminates TLS and forwards to `whoami`. Against the forged `X-Forwarded-Proto: http` and `X-Forwarded-For: 9.9.9.9` the app received `proto=https client=9.9.9.9 prefix=/who xff_leaked=false` (same as nginx). **Pitfall**: Apache's systemd unit uses PrivateTmp, so a certificate in `/tmp` is invisible and startup fails (put it under `/etc/apache2/`). **Not verified**: h2c forwarding through a proxy, WebSocket (not implemented), the open-runo-appserver link.

## 2026-11-27 追記: プロキシ経由の h2c 転送を実測 / h2c forwarding through a proxy measured
**日本語**: `scripts-proxy-h2c-test.sh`(WSL Ubuntu-24.04、127.0.0.1:18445 のみ)で、Apache(`mod_proxy_http2`、`ProxyPass … h2c://`)から `whoami` へ h2c で転送し 200、`client=9.9.9.9 prefix=/who xff_leaked=false`。`h2c://` は `mod_proxy_http2` だけが扱うので 200 は h2c で届いた根拠になるが、アプリ側で HTTP バージョンを記録していないため、上流がHTTP/2だったことの直接観測ではない。nginx の `proxy_pass` は上流へ HTTP/1.1 しか話せない(h2c は `grpc_pass` が要る)ため対象外。**未確認**: WebSocket(実装なし)、open-runo-appserver 連携。
**English**: With `scripts-proxy-h2c-test.sh` (WSL Ubuntu-24.04, 127.0.0.1:18445 only), Apache (`mod_proxy_http2`, `ProxyPass ... h2c://`) forwarded to `whoami` over h2c and got 200 with `client=9.9.9.9 prefix=/who xff_leaked=false`. Only `mod_proxy_http2` handles `h2c://`, so the 200 is evidence the request arrived over h2c, but the app does not log the HTTP version, so the upstream protocol was not observed directly. nginx `proxy_pass` speaks only HTTP/1.1 to upstreams (h2c needs `grpc_pass`), so it is out of scope. **Not verified**: WebSocket (not implemented), the open-runo-appserver link.

## 2026-11-27 追記: RPoem の open-runo-appserver との連携を実測 / Linking with RPoem's open-runo-appserver measured
**日本語**: RPoRea のアプリ(`whoami` 例)を、RPoem の `open-runo-appserver`(第二のTomcat)の `Supervisor` の子プロセスとして動かす結合試験 `rporea/tests/appserver_supervised.rs` を追加。`Stack::Custom("rporea")` のプロファイル(`RPOREA_TRUSTED_PROXIES` を環境変数で渡す)で起動 → HTTP 200 と `xff_leaked=false` を確認 → プロセスを強制終了(`kill -9`)→ Supervisor がクラッシュを検知して自動再起動 → 再び 200 → `stop()` で停止、まで WSL(Ubuntu-24.04、127.0.0.1:19771)で成功。`cargo test -p rporea` は 38 件+この1件が成功。RPoem 側のコードは変更していない(`open-runo-appserver` を開発用の依存に足しただけ)。**限界**: Supervisor との連携は子プロセスの起動・監視までで、`open-web-server` の `Dispatcher`(ホスト名ごとの振り分け)経由の通し、複数アプリの同時運用、`fleet` 機能は未確認。ポートは固定(19771)。**未確認**: WebSocket(実装なし)、nginx 経由の h2c(対象外と判断)。
**English**: Added the integration test `rporea/tests/appserver_supervised.rs`, which runs an RPoRea app (the `whoami` example) as a child process of the `Supervisor` in RPoem's `open-runo-appserver` (the "second Tomcat"). With a `Stack::Custom("rporea")` profile (passing `RPOREA_TRUSTED_PROXIES` in the environment) it starts the app, checks HTTP 200 and `xff_leaked=false`, force-kills the process (`kill -9`), sees the Supervisor detect the crash and restart it automatically, gets 200 again, and stops it with `stop()` — all passing in WSL (Ubuntu-24.04, 127.0.0.1:19771). `cargo test -p rporea`: 38 tests plus this one pass. RPoem's own code is unchanged (`open-runo-appserver` was only added as a dev-dependency). **Limits**: the link covers starting and supervising the child process; the full path through `open-web-server`'s `Dispatcher` (per-host routing), running several apps at once and the `fleet` feature are unverified. The port is fixed (19771). **Not verified**: WebSocket (not implemented); h2c through nginx (judged out of scope).


## 2026-11-27 追記: WebSocket(Reaxt の `App::ws` を本番既定で配信) / Update: WebSocket
**日本語**: Reaxt の `App::ws` / `reaxt_rpoem` の WebSocket ルートが、RPoRea の `start` / `serve`(トレース・圧縮・信頼プロキシの層つきの本番既定)を通っても動くことを、試験 `websocket_works_through_production_layers` で実ソケットを使って確認した(`hello ann` → `echo ping`。`accept-encoding: gzip` つきでも 101 で往復。WSL Ubuntu-24.04、39件成功)。**未了**: 逆プロキシ(nginx・Apache)経由の WebSocket(`Upgrade` の転送)の実測。
**English**: Verified with the test `websocket_works_through_production_layers` over a real socket that WebSocket routes from Reaxt (`App::ws` / `reaxt_rpoem`) work through RPoRea's `start` / `serve` with the production defaults (tracing, compression and the trusted-proxy layer): `hello ann`, then `echo ping`, with a 101 even when `accept-encoding: gzip` is sent (WSL Ubuntu-24.04, 39 tests pass). **Open**: WebSocket through a reverse proxy (nginx, Apache) with `Upgrade` forwarding has not been measured.

## Versionless API の方針 / Versionless API policy (2026-11-25)
**日本語**: このリポジトリのAPIは **Versionless**(URL・パッケージ名に `v1` 等を付けず、互換性を壊さず足すだけで進化させる)。欄は足すだけ・足す欄は省略可能・知らない欄は無視・名前変更は新名を足して旧を非推奨に(期限は既定で6か月以上、使用0を確認してから削除)・enumは未知の値を許容・安全上の緊急修正は例外。既存の `.v1` は呼び出し側を壊さないよう当面残し、版なしの別名を追加して段階的に畳む。詳細・出典は [`runo/API-POLICY.md`](https://github.com/aon-co-jp/runo/blob/main/API-POLICY.md) 末尾。適用はこれから順に行う。
**English**: This repository's APIs are **Versionless**: no `v1` in URLs or package names; evolve by adding only, without breaking compatibility. Only add fields, new fields are optional, ignore unknown fields, rename by adding the new name and deprecating the old (default deadline 6 months or more, remove only after confirming zero use), tolerate unknown enum values, emergency security fixes are the exception. Existing `.v1` names stay for now so callers do not break; a versionless alias is added and `.v1` is retired in stages. Details and sources: the end of [`runo/API-POLICY.md`](https://github.com/aon-co-jp/runo/blob/main/API-POLICY.md). Rollout is step by step.

## API 方針: REST 全廃・gRPC / Connect へ
**日本語**: このリポジトリでは **REST API を新規に作らない**。ブラウザ・`curl` から呼ぶ API は **Connect の単純呼び出し**(`POST /<パッケージ>.<Service>/<Method>`、`content-type: application/json`)、サービス間は **gRPC / gRPC-web**。GraphQL は読み取り専用。既存の REST は触るときに移し、移したら旧経路は消す。JSON は RJSON(`from_str_secure` / `parse_secure`)で読む。例外は相手の規格が形を決めるもの(ACME、OAuth/OIDC のコールバック、第三者の Webhook、ヘルスチェック、静的ファイル、OTLP)のみ。迷ったら Connect。正本は [`runo/API-POLICY.md`](https://github.com/aon-co-jp/runo/blob/main/API-POLICY.md)。
**English**: This repository **does not add new REST APIs**. APIs called from browsers or `curl` use **Connect unary calls** (`POST /<package>.<Service>/<Method>`, `content-type: application/json`); service-to-service calls use **gRPC / gRPC-web**. GraphQL is read-only. Existing REST is migrated when touched and the old route is removed. Read JSON with RJSON (`from_str_secure` / `parse_secure`). Exceptions are only shapes dictated by someone else's standard (ACME, OAuth/OIDC callbacks, third-party webhooks, health checks, static files, OTLP). When in doubt, use Connect. Source of truth: the link above.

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

## 2026-12-01 behind_proxy の試験を追加 / behind_proxy test added
- **日本語**: 信頼プロキシ1つだけの `X-Forwarded-For` と、先頭が空の値の試験を追加(動作変更なし、37件成功)。未了: `Forwarded`(RFC 7239)未対応。
- **English**: Added a test for an `X-Forwarded-For` with a single trusted proxy and one with a leading empty entry (no behavior change, 37 pass). Open: `Forwarded` (RFC 7239) is not supported.

## 2026-12-01 behind_proxy のホスト整形・斜線のみ接頭辞の試験 / Host trimming and slash-only prefix test
- **日本語**: `X-Forwarded-Host` の空白除去と先頭値の採用、`///` の接頭辞が空になることの試験を追加(動作変更なし、38件成功)。未了: `Forwarded`(RFC 7239)は未実装。
- **English**: Added a test for trimming and first-value use of `X-Forwarded-Host` and for a `///` prefix becoming empty (no behavior change, 38 pass). Open: `Forwarded` (RFC 7239) is not implemented.
- AI-translated and AI-reviewed for native fluency; not yet checked by a human native speaker.

## 2026-12-01 追記: strip_prefix の無関係パス・入れ子接頭辞の試験(自動の小さな保守) / strip_prefix unrelated-path and nested-prefix test (small automated maintenance)
- **日本語**: `rporea::behind_proxy::strip_prefix` に、接頭辞で始まらないパスはそのまま返ること、入れ子の接頭辞(`/a/b`)は語の境界でだけ切り取ること(`/a/bc` は切らない)、二度適用しても同じ区間を余分に削らないことの試験を足しました(動作変更なし。`cargo test -p rporea --lib behind_proxy` 40件成功)。未了: `Forwarded`(RFC 7239)自体の対応は未実装。
- **English**: I added a test to `rporea::behind_proxy::strip_prefix`: a path that does not start with the prefix is returned unchanged, a nested prefix (`/a/b`) is stripped only at a segment boundary (`/a/bc` is left alone), and applying it twice does not remove an extra identical segment by accident. No behavior changed. `cargo test -p rporea --lib behind_proxy`: 40 pass. Still open: reading `Forwarded` (RFC 7239) is not implemented.
- English: AI-translated and AI-reviewed for native fluency; not yet checked by a human native speaker.

## 2026-12-02 追記: CIDR の長さは数字だけ / CIDR length must be digits only
- **日本語**: `behind_proxy::Cidr::parse` は `/+8` のような `+` 付きの長さを拒否します(信頼プロキシの設定ミスを早く見つけるため)。
- **English**: `behind_proxy::Cidr::parse` now rejects a length with a leading `+` such as `/+8`, so a misconfigured trusted-proxy list fails early.
- English: AI-translated and AI-reviewed for native fluency; not yet checked by a human native speaker.

## 2026-12-02 追記: CIDR の長さの境界試験 / CIDR length edge test
- **日本語**: `behind_proxy` に `Cidr::parse` の長さの境界(先頭ゼロ許容、`/256`・`/999`・`::1/129` 拒否)の試験を追加。動作変更なし、46件成功。未了: `Forwarded`(RFC 7239)未対応。
- **English**: Added a `behind_proxy` test for `Cidr::parse` length edges (leading zero accepted; `/256`, `/999`, `::1/129` rejected). No behavior change; 46 pass. Open: `Forwarded` (RFC 7239) is not supported.

## 2026-12-02 追記: Apache の X-Forwarded-Server 等が届かない試験(自動の小さな保守) / Apache `X-Forwarded-Server` is dropped test (small automated maintenance)
- **日本語**: 信頼プロキシ経由でも、Apache が足す `X-Forwarded-Server` や未知の `x-forwarded-port` がアプリに届かず、正しいクライアント・https・ホスト・接頭辞だけが解決されることを、実TCPの試験で確認しました(動作変更なし。`cargo test -p rporea --lib proxy_tests` 4件成功)。未了: `Forwarded`(RFC 7239)自体の対応は未実装。
- **English**: A real-TCP test shows that, even through a trusted proxy, Apache's `X-Forwarded-Server` and an unknown `x-forwarded-port` never reach the app, while the client, https, host and prefix are still resolved correctly. No behavior changed. `cargo test -p rporea --lib proxy_tests`: 4 pass. Still open: reading `Forwarded` (RFC 7239) is not implemented.
- English: AI-translated and AI-reviewed for native fluency; not yet checked by a human native speaker.

## 2026-12-02 追記: IPv4 CIDR と素のIPv6、空の先頭 X-Forwarded-Host の試験(自動の小さな保守) / IPv4 CIDR vs native IPv6 and empty-first forwarded host test (small automated maintenance)
- **日本語**: `rporea::behind_proxy` に、IPv4 の CIDR は素の IPv6 アドレスに一致しないこと、プレフィックス長なしの IPv6 は /128 の完全一致になること、`X-Forwarded-Host` の先頭の値が空(`, evil.example`)のときは後ろの値を使わず `Host` に戻ることの試験を足しました(動作変更なし。`cargo test -p rporea --lib behind_proxy` 48件成功)。未了: `Forwarded`(RFC 7239)自体の対応は未実装。
- **English**: I added a test to `rporea::behind_proxy`: an IPv4 CIDR never matches a native IPv6 address, an IPv6 address without a length is an exact /128, and an empty first `X-Forwarded-Host` value (`, evil.example`) does not fall through to later values but falls back to `Host`. No behavior changed. `cargo test -p rporea --lib behind_proxy`: 48 pass. Still open: reading `Forwarded` (RFC 7239) is not implemented.
- English: AI-translated and AI-reviewed for native fluency; not yet checked by a human native speaker.

## 2026-12-02 追記: CIDR の二重スラッシュ・空アドレスの試験(自動の小さな保守) / CIDR double-slash and empty-address test (small automated maintenance)
- **日本語**: `Cidr::parse` が `10.0.0.0/8/9` と `/8` を不正として拒否し、`parse_list` が不正項目を含む一覧をエラーにする試験を足しました(動作変更なし。`cargo test -p rporea --lib behind_proxy` 50件成功)。未了: `Forwarded`(RFC 7239)自体の対応は未実装。日本語と英語のみ書き、ほかの言語の訳は作っていません。
- **English**: I added a test that `Cidr::parse` rejects `10.0.0.0/8/9` and `/8`, and that `parse_list` errors on a list containing such an entry. No behavior changed. `cargo test -p rporea --lib behind_proxy`: 50 pass. Still open: reading `Forwarded` (RFC 7239) is not implemented. Only Japanese and English were written. English is AI-translated and AI-reviewed for native fluency; not yet checked by a human native speaker.

## 2026-12-02 追記: behind_proxy の試験を追加 / More behind_proxy tests
- **日本語**: 信頼できない接続元の Host なし、接頭辞内の `//`、空の先頭 `X-Forwarded-Proto` の試験を追加(動作変更なし、53件成功)。未了: `Forwarded`(RFC 7239)未対応。
- **English**: Added tests for an untrusted peer without Host, `//` inside a prefix, and an empty first `X-Forwarded-Proto` (no behavior change, 53 pass). Open: `Forwarded` (RFC 7239) is not implemented.
- English: AI-translated and AI-reviewed for native fluency; not yet checked by a human native speaker.

## 2026-12-03 追記: behind_proxy の IPv4 CIDR 境界の試験(自動の小さな保守) / IPv4 CIDR edge test (small automated maintenance)
- **日本語**: `Cidr` の `10.0.0.0/8` が `10.0.0.0`・`10.255.255.255` に一致し、`9.255.255.255`・`11.0.0.0` には一致しないこと、信頼できない接続元は `X-Forwarded-Proto: https` を名乗れないことの試験を足しました(動作変更なし。`cargo test -p rporea --lib behind_proxy` 54件成功)。未了: `Forwarded`(RFC 7239)自体の対応は未実装。
- **English**: I added a test that `10.0.0.0/8` matches `10.0.0.0` and `10.255.255.255` but not `9.255.255.255` or `11.0.0.0`, and that an untrusted peer cannot claim `X-Forwarded-Proto: https`. No behavior changed. `cargo test -p rporea --lib behind_proxy`: 54 pass. Still open: reading `Forwarded` (RFC 7239) is not implemented.
- English: AI-translated and AI-reviewed for native fluency; not yet checked by a human native speaker.

## 2026-12-03 追記: 接頭辞の記号の試験 / Prefix punctuation test
- **日本語**: `behind_proxy` に `X-Forwarded-Prefix` の記号(`:` `%20` `~` は保持、途中のタブは破棄)の試験を追加。動作変更なし、58件成功。未了: `Forwarded`(RFC 7239)未対応。
- **English**: Added a `behind_proxy` test for punctuation in `X-Forwarded-Prefix` (`:`, `%20`, `~` kept; an inner tab dropped). No behavior change; 58 pass. Open: `Forwarded` (RFC 7239) is not supported.
- English: AI-translated and AI-reviewed for native fluency; not yet checked by a human native speaker.

## 2026-12-03 混在アドレス族の信頼リストの試験 / Mixed-family trust list test
**日本語**: `behind_proxy` に IPv4/IPv6 混在の信頼一覧の試験を追加(動作変更なし、59件成功)。未了: `Forwarded`(RFC 7239)未対応。
**English**: Added a `behind_proxy` test for a trust list mixing IPv4 and IPv6 (no behavior change, 59 pass). Open: `Forwarded` (RFC 7239) is not supported.

## 2026-12-08 追記: 射影IPv6の単独アドレスと /95 の試験(自動の小さな保守) / Bare mapped address and /95 test (small automated maintenance)
- **日本語**: `rporea::behind_proxy::Cidr` に、長さなしの `::ffff:10.0.0.5` が IPv4 の単一ホスト 10.0.0.5 として扱われること、射影接頭辞(96ビット)より1ビット短い `::ffff:0.0.0.0/95` は通常のIPv6範囲のままで IPv4 の接続元に一致しないことの試験を足しました(動作変更なし。`cargo test -p rporea --lib behind_proxy` 60件成功)。未了: `Forwarded`(RFC 7239)自体の対応は未実装。
- **English**: I added a test to `rporea::behind_proxy::Cidr`: a bare `::ffff:10.0.0.5` is treated as the single IPv4 host 10.0.0.5, and `::ffff:0.0.0.0/95`, one bit shorter than the 96-bit mapped prefix, stays a plain IPv6 range and never matches an IPv4 peer. No behavior changed. `cargo test -p rporea --lib behind_proxy`: 60 pass. Still open: reading `Forwarded` (RFC 7239) is not implemented.
- English: AI-translated and AI-reviewed for native fluency; not yet checked by a human native speaker.

## 2026-12-08 追記: 接頭辞の「.」「...」・DEL文字の試験(自動の小さな保守) / Prefix dot and DEL test (small automated maintenance)
- **日本語**: `rporea::behind_proxy` に、`X-Forwarded-Prefix` の単独の `.`(`/a/./b`)は保たれ、`...` を含む値と DEL(0x7f)を含む値は捨てられることの試験を足しました(動作変更なし。`cargo test -p rporea --lib behind_proxy` 62件成功)。未了: `Forwarded`(RFC 7239)自体の対応は未実装。
- **English**: I added a test to `rporea::behind_proxy`: a single `.` segment in `X-Forwarded-Prefix` (`/a/./b`) is kept, while a value containing `...` or a DEL character (0x7f) is dropped. No behavior changed. `cargo test -p rporea --lib behind_proxy`: 62 pass. Still open: reading `Forwarded` (RFC 7239) is not implemented.
- English: AI-translated and AI-reviewed for native fluency; not yet checked by a human native speaker.

## 2026-12-08 追記: strip_prefix の先頭スラッシュ無しと単独ドット接頭辞の試験(自動の小さな保守) / strip_prefix without leading slash and lone-dot prefix test (small automated maintenance)
- **日本語**: `rporea::behind_proxy` に、先頭が `/` でないパス(`app/x`)は接頭辞 `/app` で切り取られず元のままになること、接頭辞 `/./` は `/.` に整えられ `strip_prefix` で `/./x` が `/x` になることの試験を足しました(動作変更なし。`cargo test -p rporea --lib behind_proxy` 64件成功)。未了: `Forwarded`(RFC 7239)自体の対応は未実装。`cargo fmt -p rporea --check` は `examples/hello.rs` など既存の差分を示します(今回は未整形)。
- **English**: I added a test to `rporea::behind_proxy`: a path with no leading slash (`app/x`) is not stripped by the prefix `/app` and is returned unchanged, and a prefix of `/./` is tidied to `/.` so `strip_prefix` turns `/./x` into `/x`. No behavior changed. `cargo test -p rporea --lib behind_proxy`: 64 pass. Still open: reading `Forwarded` (RFC 7239) is not implemented. `cargo fmt -p rporea --check` reports existing differences such as `examples/hello.rs` (not reformatted this time).
- English: AI-translated and AI-reviewed for native fluency; not yet checked by a human native speaker.

## 2026-12-09 追記: 大文字の射影IPv6ホップの試験(自動の小さな保守) / Upper-case mapped hop test (small automated maintenance)
- **日本語**: `rporea::behind_proxy::resolve` に、`X-Forwarded-For` の大文字の IPv4射影IPv6ホップ(`::FFFF:10.0.0.5`)が信頼範囲なら飛ばされること、全ホップが射影の信頼アドレスなら最左がクライアントになることの試験を足しました(動作変更なし。`cargo test -p rporea --lib behind_proxy` 67件成功)。未了: `Forwarded`(RFC 7239)自体の対応は未実装。
- **English**: I added a test to `rporea::behind_proxy::resolve`: an upper-case IPv4-mapped IPv6 hop (`::FFFF:10.0.0.5`) inside the trusted range is skipped in `X-Forwarded-For`, and when every hop is a trusted mapped address the leftmost one is the client. No behavior changed. `cargo test -p rporea --lib behind_proxy`: 67 pass. Still open: reading `Forwarded` (RFC 7239) is not implemented.
- English: AI-translated and AI-reviewed for native fluency; not yet checked by a human native speaker.

## 2026-12-09 追記: CIDR /32・/128 の試験(自動の小さな保守) / CIDR /32 and /128 test (small automated maintenance)
- **日本語**: `rporea::behind_proxy::Cidr` に、`0.0.0.0/32` と `::/128` がちょうど1アドレスにだけ一致し、`/128` は IPv4 に一致しないことの試験を足しました(動作変更なし。`cargo test -p rporea --lib behind_proxy` 69件成功)。未了: `Forwarded`(RFC 7239)自体の対応は未実装。
- **English**: I added a test to `rporea::behind_proxy::Cidr`: `0.0.0.0/32` and `::/128` each match exactly one address, and a `/128` never matches an IPv4 address. No behavior changed. `cargo test -p rporea --lib behind_proxy`: 69 pass. Still open: reading `Forwarded` (RFC 7239) is not implemented.
- English: AI-translated and AI-reviewed for native fluency; not yet checked by a human native speaker.

## 2026-12-09 追記: 空白だけの proto・接頭辞の試験(自動の小さな保守) / Whitespace-only proto and prefix test (small automated maintenance)
- **日本語**: `rporea::behind_proxy::resolve` に、信頼プロキシからの `X-Forwarded-Proto`・`X-Forwarded-Prefix` が空白だけのとき、http・接頭辞なしとなり `Host` と接続元が保たれることの試験を足しました(動作変更なし。`cargo test -p rporea --lib behind_proxy` 70件成功)。未了: `Forwarded`(RFC 7239)自体の対応は未実装。
- **English**: I added a test to `rporea::behind_proxy::resolve`: when a trusted proxy sends whitespace-only `X-Forwarded-Proto` and `X-Forwarded-Prefix`, the request is plain http with no prefix, and `Host` and the peer are kept. No behavior changed. `cargo test -p rporea --lib behind_proxy`: 70 pass. Still open: reading `Forwarded` (RFC 7239) is not implemented.
- English: AI-translated and AI-reviewed for native fluency; not yet checked by a human native speaker.

## 2026-12-09 追記: IPv6 /48 CIDR の境界の試験(自動の小さな保守) / IPv6 /48 CIDR boundary test (small automated maintenance)
- **日本語**: `rporea::behind_proxy::Cidr` に、`2001:db8:1::/48` が自分のネットワーク全体(先頭〜末尾)にだけ一致し、隣の /48 や IPv4 には一致しないことの試験を足しました(動作変更なし)。兄弟の open-web-server が無い環境のため、hyper 依存部を除いた純粋なロジックを `rustc --test` で単独実行し73件成功(`cargo test --workspace` は未実行)。未了: `Forwarded`(RFC 7239)自体の対応は未実装。
- **English**: I added a test that `2001:db8:1::/48` matches exactly its own network (first to last address) and neither the neighbouring /48 nor any IPv4 address. No behavior changed. open-web-server is missing here, so I ran the pure-logic part alone with `rustc --test` (73 pass); `cargo test --workspace` was not run. Still open: reading `Forwarded` (RFC 7239) is not implemented.
## 2026-12-09 繰り返された X-Forwarded-* 行の結合 / Joining repeated X-Forwarded-* lines
- **日本語**: `behind_proxy::apply` は同名ヘッダーの全行をカンマで結合して読むようになりました(`joined_header`)。移植するときも、最初の1行だけを読まないでください。未了: `Forwarded`(RFC 7239)、実 nginx/Apache での確認。
- **English**: `behind_proxy::apply` now joins all lines of a repeated header with commas (`joined_header`). When porting, do not read only the first line. Open: `Forwarded` (RFC 7239) and a check through real nginx/Apache.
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

## 2026-12-16 / Compatibility checks / 互換性検証

RPoRea and RPoem share Route and a trusted query store. The new tests register a query from each side and resolve it from the other using a shared in-memory database.

RPoRea と RPoem の Route 型の一致を確認し、共有メモリ内データベースで双方が登録したクエリを相手側から解決するテストを追加しました。

~~~sh
cargo test -p rporea --test rpoem_interop
~~~

## 2026-12-16 / Work paused / 作業停止時点の記録

The workspace passed 86 tests. Two additional tests in `17823c4` verified route type compatibility and bidirectional trusted query lookup. The pl2pl static heading passed Rust type checking.

ワークスペースで86件が合格しました。`17823c4` の追加テスト2件でルート型の互換性と登録済みクエリの双方向参照を確認しました。pl2pl の静的見出しも Rust の型検査に合格しました。

Keep Reaxt and RPoem adjacent to RPoRea. Recheck local dependency resolution after relocation.

Reaxt と RPoem を RPoRea の隣に配置し、移行後にローカル依存の解決を再確認します。

## 2026-12-16 / Distribution checks / 配布物の検証

The workspace passed 88 tests, including the two RPoem integration tests and three FFI tests.

RPoem 連携2件と FFI 3件を含むワークスペースのテスト88件が合格しました。

This run used the local sibling RPoem and Reaxt checkouts.

この試験は隣接する RPoem と Reaxt のローカル作業ツリーを参照しました。

~~~sh
cargo test --locked --workspace
~~~

## Automatic web runtime policy

Reaxt `RenderMode::Auto` renders the page once, keeps non-interactive pages as HTML without loading the browser runtime, and selects hydration or islands when the serialized output contains the corresponding event or island markers. Explicit route modes win. RPoem supplies the native Hyper + Tokio host; browser interaction is served by the Rust WASM bundle. Static files are served directly, while request-dependent data remains server-rendered.

## Web runtime policy / Web実行方式

Reaxtの`RenderMode::Auto`はページを一度描画し、対話属性のないページはブラウザー実行コードなしのHTMLとして返します。出力にイベント属性またはIsland属性がある場合はHydrationまたはIslandsを選びます。ルートの明示設定を優先します。ネイティブのホストにはRPoem/Hyper/Tokio、ブラウザーの対話処理にはRust WASMを使います。静的ファイルは直接配信し、リクエストごとのデータはサーバーで描画します。

## RPoRea — migration checklist / 移行時の確認

Serve the same Reaxt route through RPoem with and without event markers. Check the HTML response and browser interaction.

同じ Reaxt ルートをイベント属性の有無で切り替え、RPoem の HTML 応答とブラウザー操作を確認します。

Record the revision, environment, expected and actual results. / 対象コミット、環境、期待値、実測値を記録します。

## RPoRea — proposed migration trial / 移行試験案

Compose a Reaxt page with one RPoem host. Resolve a typed provider per request and pass only display data into an island. Keep `rporea-ffi/src/lib.rs` callbacks separate from browser state.

Test two simultaneous sessions for isolation and check callback lifetime through shutdown.

Reaxt のページを1つの RPoem ホストで配信します。リクエストごとに型付きの依存先を解決し、表示データだけを Island に渡します。`rporea-ffi/src/lib.rs` のコールバックとブラウザー状態は分離します。

同時に2セッションを用意して状態の分離を調べ、終了時までコールバックの寿命を確認します。

[Reaxt](https://github.com/aon-co-jp/Reaxt/blob/main/HYBRID.md) · [Rnpm](https://github.com/aon-co-jp/Rnpm) · [RStd](https://github.com/aon-co-jp/RStd/blob/main/MEMORY.md)

## Open choice / 未決の選択肢

File routes reduce setup. Module annotations expose ownership and guards but can duplicate paths.

ファイルルートは設定が少なく、モジュール属性は担当とガードを明示できますが経路が重複し得ます。

**Trial proposal / 試行案**

Try file paths for pages and typed modules for authorization. Reject duplicate routes and test guard coverage.

ページはファイル、認可は型付きモジュールで試し、重複経路を拒否してガードの適用漏れを調べます。

Record the baseline, identical input, observed difference and reversal condition. / 基準構成、共通入力、実測差、元に戻す条件を記録します。

## VersionLessAPI migration / 移行手順

### 日本語
1. 変更対象と現行利用者を調査し、追加項目の互換性を検査します。
2. 任意フィールド・別名・新しい操作を先に追加し、既存の呼び出しを保ちます。
3. テストとスキーマ互換性検査を実施し、非推奨項目の利用状況を計測します。
4. 利用ゼロと移行手順を確認した後に限り、削除を別変更として提案します。

### English
1. Identify affected contracts and consumers, then check compatibility for proposed additions.
2. Add optional fields, aliases or operations first while preserving existing callers.
3. Run tests and schema compatibility checks, and measure use of deprecated contracts.
4. Propose removal separately, only after confirming zero usage and a documented migration path.

## Hybrid stack roles / Runtime placement

The target ecosystem is composable, with one owner for each server listener. Reaxt owns typed UI composition and per-page rendering policy. RPoem owns the Hyper + Tokio application server and can embed open-cosmo components. RPoRea composes RPoem with Reaxt. RFastAPI provides Python-facing FastAPI-style APIs with Rust-backed components and may integrate through a supported RPoem/Connect or FFI adapter. RFaRea is a separately buildable Hyper + Tokio and WASM layer with selected open-cosmo components embedded. These are integration targets, not a requirement to link every project into every binary.

For a page, prefer prebuilt static HTML when content is public and stable. Use Hyper + Tokio for request-specific data, authorization and secrets. Use JavaScript modules for ordinary browser interaction. Select Rust WASM only for offline tasks or explicitly identified high-frequency interactions. Keep pointer movement, animation and other frame-sensitive work local; send committed state through trusted GraphQL operations or generated ConnectRPC/gRPC. Never send a network request for each animation frame. The 60 FPS goal corresponds to about 16.7 ms per frame and must be measured on representative devices; it is not a framework guarantee.

RGraphQL provides Rust-side parsing and checks; open-cosmo owns federated schemas, trusted operations, schema governance and gateway routing. Parser checks alone do not establish schema validity or authorization. RHTML, RCSS, RJavaScript, RTypeScript, RJSON and RBootStrap may be used alongside standard counterparts when their compiler and adapter exist. Browser delivery still uses compatible HTML, CSS, JavaScript modules and WASM glue; arbitrary JavaScript is not assumed to compile to WASM. Prefer Signals for fine-grained state and retain existing Hooks APIs for compatibility. Rnpm ports are selective; audited JavaScript wrappers remain an option for browser-only packages. Tauri compatibility is an optional desktop-shell adapter target, not a server or browser dependency. Do not add REST APIs.

## ハイブリッド構成の役割 / 実行配置

目標は各層を組み合わせ、サーバーの待ち受け担当を1つにする構成です。Reaxt は型付き UI の構成とページごとの描画方針、RPoem は Hyper + Tokio のアプリケーションサーバーと open-cosmo 部品の同梱、RPoRea は RPoem と Reaxt の統合を担当します。RFastAPI は Python から使う FastAPI 風 API と Rust 実装部品を提供し、対応する RPoem/Connect または FFI アダプター経由で連携します。RFaRea は Hyper + Tokio と WASM、選択した open-cosmo 部品を持つ独立ビルド可能な層です。これは連携目標であり、全製品をすべてのバイナリーにリンクする要件ではありません。

公開され安定した内容には事前生成した静的 HTML を優先します。リクエストごとのデータ、認可、秘密情報には Hyper + Tokio を使います。通常のブラウザー操作には JavaScript モジュールを使い、Rust WASM はオフライン処理または明確に識別した高頻度操作に限ります。ポインター移動、アニメーションなどフレーム時間に敏感な処理は端末内で行い、確定した状態だけを許可済み GraphQL 操作または生成済み ConnectRPC/gRPC で送ります。アニメーションの各フレームで通信しません。60 FPS は1フレーム約16.7ミリ秒を目安に実機で測る目標であり、フレームワークの保証値ではありません。

RGraphQL は Rust 側の構文解析と検査を担い、open-cosmo はフェデレーションスキーマ、許可済み操作、スキーマ管理、ゲートウェイルーティングを担います。構文検査だけではスキーマ妥当性や認可を保証しません。RHTML、RCSS、RJavaScript、RTypeScript、RJSON、RBootStrap は対応するコンパイラーとアダプターがある場合に標準技術と併用します。ブラウザーには互換性のある HTML、CSS、JavaScript モジュール、WASM glue を配信し、任意の JavaScript が WASM に変換できるとは想定しません。細粒度の状態管理には Signals を優先し、既存 Hooks API は互換性のため維持します。Rnpm の移植は選択的に進め、ブラウザー専用ライブラリーには監査済み JavaScript ラッパーも選択肢として残します。Tauri 互換は任意のデスクトップシェル用アダプター目標であり、サーバーやブラウザーへの依存にはしません。REST API は追加しません。
