> Remarque : le CLAUDE.md japonais à la racine du dépôt est l'original. Cette version a été traduite par une IA, puis relue par une IA pour sa fluidité en langue maternelle ; elle n'a pas encore été relue par une personne de langue maternelle.

# pl2pl – notes de développement
- **Rôle** : un outil qui récrit du code entre langages, frameworks et systèmes d'exploitation (fait en Rust, dans `src/`). Les langages sources sont listés dans `docs/LANGUAGES.md`, les combinaisons dans `docs/COMBINATIONS.md`. Le propriétaire écrit la conception dans `docs/DESIGN.md`, petit à petit. **Ne jamais inventer la spécification à sa place.**
- **Orientation** : récrire « du plus grand nombre vers le plus grand nombre » entre langages connus. Ne pas tout construire d'un coup ; commencer par ce qui a été choisi. Le site web ne propose que des guides et des téléchargements. La réécriture se fait dans l'application PC.
- **Règles** : ce qui ne peut pas être récrit reste en `TODO` et est signalé (ne jamais le cacher). Rester prudent (en cas de dépendance ou d'effet de bord possible, ne rien changer). Exécuter pour de vrai avant de dire « terminé ». Pas de nouveau REST. Répondre uniquement en japonais.
- **Forme commune (IR)** : `src/ir.rs` (types, contenu des fonctions, modèles, middlewares, gabarits) et, côté écriture, `src/ir_emit.rs`. Le côté entrée (PHP, Python, Java) et le côté sortie (JSON, OpenAPI, FastAPI) sont séparés, ce qui facilite l'ajout de nouvelles paires. `pl2pl php` passe lui aussi par la même écriture ; pour un changement qui ne doit pas modifier la sortie, on le prouve par un diff vide de la sortie avant et après. Les fichiers où aucune route n'est trouvée sont signalés. Vérifier la sortie pour de vrai, par exemple avec `py_compile`.
- **PHP** : `src/php.rs`, `src/blade.rs`, `src/middleware.rs`. Test de bout en bout : `tests/run-php.sh` (vrai FastAPI, SQLite, Jinja2). Tests unitaires : `cargo test --release`. Sous WSL : `wsl -d Ubuntu -- bash <file>`.
- **Mise à jour automatique** : `pl2pl watch` (`src/watch.rs`, `registry/ecosystem.toml`). Les éléments sans commande de vérification sont seulement affichés comme « non vérifiés » et ne sont jamais mis à jour tout seuls. Les alertes passent par `--notify-file` de version-control.
- **Déploiement** : la page de présentation est `webpage/index.html`. Sur le VPS : `/root/easy-web.tokyo/pl2pl` (mise à jour par `git pull` ; page statique, donc pas de redémarrage), `pl2pl-web.service` sur le port 8142, déjà ajouté à `domains.toml`.
- **Pièges** : écrire les fichiers contenant du japonais avec Python `-X utf8`. Garder les scripts shell en LF. Git Bash réécrit les chemins `/mnt/...`. Pour les textes pleins de guillemets ou de `\`, utiliser les outils Write / Edit, pas un heredoc.
- **COBOL_to / Java_to** : déjà intégrés dans `converters/`. Supprimer les dépôts d'origine est irréversible : demander d'abord l'accord final.
- **Système de traduction** (langue humaine) : séparé des convertisseurs. Les convertisseurs ne s'appuient pas sur un LLM.
- **Langues de la documentation** : les fichiers japonais sont les originaux. Les fichiers anglais ont été récrits en mots simples. Les autres langues dans `docs/i18n/` sont des traductions par IA (pas encore relues par des locuteurs natifs). Historique plus ancien : `docs/HISTORY-ja.md`.

## Nouveautés de la v0.2.1 (2026-11-20)
- Si l'on choisit `rpoem` / `rporea` dans `pl2pl web --backend`, des avis s'affichent (japonais et anglais) : RPoem inclut déjà les fonctions compatibles Tauri et WunderGraph Cosmo, tokio et WASM, donc ne pas les choisir en plus ; HTML5 et CSS3 sont utilisés mais en petite quantité ; JavaScript, TypeScript, Node.js et REST ne sont pas utilisés par conception. Ce qu'on ajoute avec `--also` et qui est déjà inclus est refusé (code de sortie 2) ; ce qui est inclus mais pas encore mûr reste sélectionnable, avec une mise en garde.
- `pl2pl maturity [--repo DIR] [--llm URL] [--apply]` juge cette maturité en lançant des tests-sondes (registre : `registry/maturity.toml`). L'avis de l'IA d'aruaru-llm ne change jamais seul le verdict.
- Avec les piles autres que RPoem / RPoRea, `--also nodejs` (ou `next.js`) est accepté avec un avis : nous n'imposons pas notre règle « pas de Node.js », mais nous ne le recommandons pas. Des alternatives adaptées au langage choisi sont listées (RPoem / RPoRea + Reaxt, FastAPI + Jinja2, RNode.js, et d'autres que nous n'avons pas vérifiées).
- Dépôts frères développés ensemble : Reaxt, RPoRea, RPoem, RMojo, open-cosmo, RTypeScript, RJavaScript, RNode.js et pl2pl. Quand l'un change, les autres sont vérifiés le jour même.
- `pl2pl info [ui|nojs|json|connect|shared] [--lang ...]` et `webpage/info.html` expliquent les principes de conception de RPoRea / RPoem, avec avantages et inconvénients, en 11 langues.
- Les originaux `COBOL_to` / `Java_to` sont conservés (non supprimés) ; les copies fusionnées dans `converters/` ont donné une sortie identique.

## Nouveautés (du 2026-11-22 au 2026-11-23)
- COBOL (`converters/cobol_to`) : ajout de `SORT` (`USING` / `GIVING`, `INPUT` / `OUTPUT PROCEDURE`, `RELEASE`, `RETURN`), de `MERGE`, de `SEARCH` / `SEARCH ALL` et de `INSPECT ... LEADING` / `CHARACTERS`. Les usages `COMP-3` et `COMP` sont désormais lus.
- SQL intégré : `EXEC SQL` (curseurs, `FETCH`, `SELECT ... INTO`), `WHENEVER`, variables indicatrices (y compris la forme avec le mot-clé `INDICATOR`), `SQLSTATE`, `EXECUTE IMMEDIATE`, ainsi que `PREPARE` / `EXECUTE ... USING`. Le Python généré a vraiment été exécuté ; du côté Rust, la vérification n'a été faite qu'avec un faux gestionnaire.
- `EXEC CICS` (minimal) : `SEND TEXT` affiche du texte, et `RETURN` / `ABEND` terminent le programme. Les autres commandes restent en `TODO`. Les écrans BMS ne sont pas reproduits.
- Java (`converters/java_to`) : références de méthode, `Comparator`, `Collectors` et classes anonymes (toutes les méthodes sont conservées). Côté Rust, les opérations sur List (`Vec`, `push`, accès par indice, `for`) fonctionnent, et le Rust généré passe `cargo check` pour spring, jaxrs, servlet et spark.
- Essai sur Spring PetClinic REST (un projet qui part d'OpenAPI) : les routes trouvées sont passées de 1 à 37 ; le Python généré compte 0 erreur de syntaxe ; les requêtes dérivées (`Or`, `Like`, comparaisons, `OrderBy`, etc.) s'exécutent sur un dépôt en mémoire ; l'application peut être importée (41 routes) ; les noms de `this.field` sont maintenant alignés, si bien qu'un appel traverse contrôleur → service → dépôt.
- Reste à faire : génération du dépôt et du mappeur MapStruct (les appels s'arrêtent sur un `TODO`), une vraie base de données, une vraie exécution du FastAPI généré, les écrans et fichiers CICS, et les corps Rust qui utilisent Map ou Stream. Tests de pl2pl : 55 réussis.

## 2026-11-25 État et points restants

État : un outil qui récrit de vieux programmes (COBOL, C, C++, Fortran, Java, etc.) dans le langage et le framework de votre choix. Récemment, il a intégré la prise en charge de PetClinic de Java_to (ResponseEntity, Mapper, classes de données parentes), et la documentation multilingue a été synchronisée. Reste à faire : vérifier sur un vrai Mac et un vrai iPhone (nous n'avons pas ces appareils ici). Traductions : faites par IA (hors japonais et anglais), pas encore relues par des personnes de langue maternelle.

## 2026-11-25 Ajout : synchronisation des convertisseurs

Nous avons intégré dans `converters/cobol_to` la conversion de EXEC CICS LINK/XCTL en CALL de COBOL_to (`7d67bbf`), et dans `converters/java_to` l'opérateur ternaire de Java_to (corps Rust, `e9ac300`). Tests : Java_to 39, COBOL_to 25, pl2pl 55, tous réussis. Reste à faire : de vrais Mac et iPhone, et le démarrage des FastAPI générés avec une vraie base de données.

## 2026-11-25 Ajout : le choix entre plusieurs implémentations est fixé par un test

Quand une interface de dépôt a plusieurs implémentations, le générateur préférait déjà celle qui tourne en mémoire (dont le nom ne contient ni Jdbc ni Jpa) et, à défaut, prenait la première (l'ancienne mention « non pris en charge » était périmée). C'est désormais fixé par le test unitaire `multiple_impls_prefer_non_db_one` (Java_to : 40 réussis). Reste à faire : les mappeurs MapStruct complexes et le démarrage avec une vraie base de données.

## 2026-11-25 Ajout : prise en charge de @Mapping de MapStruct

Les `@Mapping(target=..., source="a.b")` (attribut source imbriqué), `ignore=true` et `constant="..."` placés sur les méthodes d'un mappeur sont désormais transmis à `MapperBase._to(cls, src, rename, ignore, const)` dans le Python généré. Cela est couvert par le test unitaire `mapstruct_mapping_annotations` (Java_to : 41 réussis) et par une vérification à l'exécution (`owner.name` → `fullName`, ignore, constante). Reste à faire : la forme imbriquée `@Mappings({...})`, `expression=`, `@MappingTarget` et le démarrage avec une vraie base de données.

<!-- directive-20261125-1130 -->
## 2026-11-25 Directive (pas de confirmation jusqu'à 11:30)
Jusqu'au 2026-11-25 11:30, mener à bien, automatiquement et sans demander confirmation, tout le travail inachevé. Même si la demande paraît faible ou peu nécessaire, ou s'il faut tout refaire de zéro à grande échelle, ne pas s'en tirer par une autre méthode : refaire le travail pour de bon. Développés ensemble : COBOL_to, Java_to, RFastAPI, 2RFastAPI (convertit d'autres langages et frameworks vers du code compatible RFastAPI ; Node.js et TypeScript sont une exception facultative, et ne choisir ni l'un ni l'autre est permis), RMojo, RPoRea (RPoem et Reaxt intégrés), 2RPoRea (convertit d'autres langages et frameworks vers RPoRea) et Reaxt (React + Next.js + Nuxt.js + Nest.js intégrés). Quand l'un change, vérifier les autres et mettre à jour README, CLAUDE, PORTING et POLICY en japonais et en anglais le même jour.

<!-- directive-20261125-mojo -->
## 2026-11-25 Ajout : RFastAPI doit être utilisable depuis Mojo
RFastAPI garde la **spécification d'être utilisable depuis Mojo** (syntaxe Python, cœur en Rust, prise en charge de Mojo ; sous Windows, le vrai Mojo dans WSL est piloté via `compat/wsl-bridge` de RMojo). Le résultat de 2RFastAPI doit lui aussi être utilisable depuis Mojo. État actuel : `mojo/` est une implémentation de référence, et ses serveurs des étapes B et C sont expérimentaux. Seul ce qui a réellement été exécuté est qualifié de « vérifié ». On continue automatiquement et sans demander confirmation jusqu'à 11:30.

## Politique d'API Versionless, sans version (2026-11-25)
Les API de ce dépôt sont **Versionless** : pas de `v1` ni équivalent dans les URL ou les noms de paquets ; elles évoluent en ajoutant seulement, sans casser la compatibilité. On ne fait qu'ajouter des champs ; les champs ajoutés sont facultatifs ; les champs inconnus sont ignorés ; pour renommer, on ajoute le nouveau nom et on déclare l'ancien obsolète (délai par défaut : 6 mois ou plus, suppression seulement après avoir confirmé que plus rien ne l'utilise) ; les enum acceptent les valeurs inconnues ; les correctifs urgents de sécurité font exception. Les noms `.v1` existants restent pour l'instant afin de ne pas casser les appelants ; on ajoute un alias sans version et on retire `.v1` par étapes. Détails et sources : fin de [`runo/API-POLICY.md`](https://github.com/aon-co-jp/runo/blob/main/API-POLICY.md). La mise en œuvre se fait étape par étape.

## Politique d'API : abandon total de REST, vers gRPC / Connect
Ce dépôt **ne crée aucune nouvelle API REST**. Les API appelées depuis un navigateur ou `curl` utilisent des **appels simples Connect** (`POST /<paquet>.<Service>/<Method>`, `content-type: application/json`) ; entre services, on utilise **gRPC / gRPC-web**. GraphQL est en lecture seule. Le REST existant est migré quand on y touche, et l'ancienne route est supprimée après la migration. Le JSON se lit avec RS-JSON (`from_str_secure` / `parse_secure`). Les seules exceptions sont les cas où la forme est dictée par la norme de l'autre partie (ACME, rappels OAuth/OIDC, webhooks de tiers, contrôles de santé, fichiers statiques, OTLP). En cas de doute, choisir Connect. Source de référence : le lien ci-dessus.

## 2026-12-02 Mise à jour : BASIC, fichiers de traitement de texte, s390x, Fortran

- `pl2pl basic2rust` convertit le BASIC à numéros de ligne (le noyau commun de N88-BASIC, MSX-BASIC et Fujitsu F-BASIC) en Rust. Il gère les tableaux à une et deux dimensions (`DIM`), `DATA` / `READ` / `RESTORE`, `DEF FN`, `INPUT`, `SWAP` et les programmes écrits sans espaces (`FORI=1TO3`). Avec `--dialect n88|fbasic|msx|hitachi`, les instructions propres à un modèle sont signalées au lieu d'être converties. Pas encore comparé à un vrai BASIC.
- Fichiers de traitement de texte : `pl2pl wp-backup` copie les fichiers octet par octet et les vérifie (liste SHA-256 dans `WP-MANIFEST.tsv`). `pl2pl wp-extract` extrait les fichiers d'images de disquette (FAT12, D88, et les disques Fujitsu F-BASIC avec `--fbasic`). `pl2pl wp-text` convertit le texte Shift_JIS en UTF-8, écrit du RTF (`--rtf`) et du docx (`--docx`), et relit le RTF et le docx. Les formats propres aux machines dédiées (Shoin, OASYS, Rupo) ne sont pas encore lus.
- `pl2pl basic-detok --format msx` et le lecteur F-BASIC retransforment en texte les fichiers BASIC en code intermédiaire. Pas encore testé avec de vraies images de disque.
- s390x (IBM Z, gros-boutiste) a été vérifié sous QEMU : 45 exemples `c2rust`, les sorties de `basic2rust`, `f2rust` (17 sur 17) et la compilation croisée COBOL (`CROSS=s390x-linux-gnu bash build.sh`, 9 exemples) donnent tous les mêmes résultats que x86_64. Le vrai matériel IBM Z et z/OS ne sont pas vérifiés.
- `f2rust` gère maintenant DO avec un pas, les boucles imbriquées ou exécutées zéro fois, l'affichage de `real` / `double precision`, `**`, les tableaux à une et deux dimensions, `parameter`, les expressions mêlant réels et entiers, les fonctions intrinsèques, `do while`, `exit` / `cycle` et `logical`. Les exemples f1 à f17 correspondent à gfortran. Pas encore : `character`, les sous-programmes et fonctions, la sortie formatée.
- 88 tests unitaires réussissent. Reste à faire : la lecture des fichiers N88-BASIC en code intermédiaire (il faut une table des jetons et de vrais fichiers enregistrés).

## 2026-12-02 py2rust (Python vers Rust)

- `src/py2rust.rs` travaille ligne par ligne, et c'est l'indentation qui décide où vont les `{}`. Les exemples sont dans `tests/samples/py2rust/` et se vérifient en comparant les sorties de python3 et de rustc (WSL Ubuntu-24.04).
- Piège : écrire une expression régulière avec sed ou perl fait disparaître les antislashs. Corrigez ces lignes avec l'outil Edit.
- Aussi terminé aujourd'hui : le `where` à 2 dimensions de `f2rust` (f63) et `va_copy` de `c2rust` (c_variadic5). Reste à faire : `where` à 3 dimensions, passer une `va_list` à `vprintf`, l'héritage dans py2rust.
