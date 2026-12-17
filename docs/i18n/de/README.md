> Hinweis: Das japanische README.md im Wurzelverzeichnis ist das Original. Diese Fassung wurde von einer KI übersetzt und von einer KI auf muttersprachlich natürliche Formulierung geprüft; ein Mensch mit dieser Muttersprache hat sie noch nicht geprüft.

# pl2pl

## Was ist pl2pl?
Programme sind in vielen „Sprachen“ (Programmiersprachen) geschrieben.
**pl2pl ist ein Werkzeug, das ein Programm aus einer Sprache in eine andere umschreibt.**
Zum Beispiel kann es eine Website aus PHP (Laravel) in eine Website aus Python (FastAPI) verwandeln.
Es läuft unter Windows, Linux und Mac (Version 0.1.0, noch im Bau).

- Man installiert es auf dem eigenen Computer. Auf der Website gibt es nur Anleitungen und Downloads → <https://easy-web.tokyo/pl2pl/>
- Was pl2pl nicht umschreiben kann, versteckt es nicht. Es lässt ein `TODO` (eine Notiz für später) stehen und nennt den Grund im Bericht.
- Unser Ziel: zwischen möglichst vielen bekannten Sprachen umschreiben zu können.

## Was heute schon geht
| Befehl | Was er tut |
|---|---|
| `pl2pl php` | PHP (Laravel / Symfony) → FastAPI. Mehr in [PHP.md](../../PHP.md) (Japanisch) |
| `pl2pl web` | Schaut in einen Ordner, erkennt Java, COBOL, PHP und Flask/Django und gibt jedes an das passende Werkzeug |
| `pl2pl ir` | (Testversion) Bringt die „Routen“ von PHP, Python und Java in eine gemeinsame Form und erzeugt JSON, OpenAPI oder ein FastAPI-Gerüst. Auch die PHP-Umwandlung legt Typen, Funktionsinhalte, Modelle, Middleware und Vorlagen in diese Form, bevor sie schreibt |
| `pl2pl watch` | Findet neue Versionen von Sprachen und Werkzeugen und zieht von selbst nach |
| `pl2pl cobol` | COBOL + JCL → GnuCOBOL (Linux) |
| `pl2pl omp` / `kokkos` / `gpu` | Macht C/C++-Schleifen schneller (gpu ist eine Testversion) |
| `pl2pl cport` | Macht C-Code für UNIX unter Windows und Linux lauffähig |
| `pl2pl pyhpc` | Macht Python-Rechnungen mit Numba schneller |
| `pl2pl llm setup` | Installiert den KI-Helfer (aruaru-llm). Die echte Installation haben wir noch nicht geprüft |

## Neue Versionen von selbst nachziehen
Wir lassen `pl2pl watch` jeden Abend und jeden Morgen laufen.
1. Es prüft, ob es neue Versionen von Sprachen und Werkzeugen gibt (die Liste steht in `registry/ecosystem.toml`).
2. Es testet mit der neuen Version. Bestehen die Tests, trägt es die „unterstützte Version“ selbst nach.
3. Schlagen sie fehl, versucht version-control (mit Hilfe von KI) das Problem zu beheben.
4. Gelingt auch das nicht, schickt es eine Nachricht an die gespeicherten E-Mail-Adressen und an LINE.

Bitte beachten: Bei laravel, symfony, flask, django und einigen anderen meldet es bisher nur „Es gibt eine neue Version“.
Auf GitHub laufen außerdem jeden Abend und jeden Morgen Tests mit den neuesten Versionen von selbst.

## So benutzt man es
```
pl2pl php ./myapp --out ./out
pl2pl web ./project --target fastapi --out ./out
pl2pl ir ./project --out ./out --format openapi
```

## Gut zu wissen
- pl2pl ist vorsichtig. Was riskant aussieht, lässt es unverändert und nennt den Grund. Geschwindigkeit können wir nicht versprechen.
- Wir haben bisher nur kleine Beispiele getestet. Große, echte Programme haben wir noch nicht ausprobiert.

## Wie es weitergeht
- Auch Typen und Funktionsinhalte in die gemeinsame Form bringen und die FastAPI-Ausgabe darüber laufen lassen.
- PHP: Blade-Bausteine, die als Klassen geschrieben sind.
- Echte E-Mail-Warnungen und die automatische Reparatur durch KI prüfen.
- Prüfen, ob es auf der GPU läuft (open-cuda / open-directx).

## Neu in v0.2.0
- Frei kombinieren: `pl2pl web <dir> --backend <rust-axum|rust-poem|fastapi|rfastapi|rpoem|rporea> [--frontend bootstrap-ts|rust-wasm|none] [--db none|mysql|mariadb|postgres|sqlite] --out <dir>`. COBOL wird umgeschrieben; C, C++ und Fortran laufen unverändert und werden vom Web aus aufgerufen.
- `pl2pl c2rust` (einfaches C und C++) und `pl2pl f2rust` (einfaches Fortran) erzeugen Rust. `pl2pl cobol --os <linux|macos|unix|windows>` erstellt ein Build-Skript für GnuCOBOL.

## Neu in v0.2.1 (2026-11-20)
- Wählt man bei `pl2pl web --backend` `rpoem` / `rporea`, erscheinen Hinweise (Japanisch und Englisch): RPoem enthält schon Tauri- und WunderGraph-Cosmo-kompatible Funktionen, tokio und WASM, also nicht extra wählen; HTML5 und CSS3 werden genutzt, aber knapp gehalten; JavaScript, TypeScript, Node.js und REST werden vom Entwurf her nicht genutzt. Was man mit `--also` hinzufügt und schon enthalten ist, wird abgelehnt (Exit-Code 2); was enthalten, aber noch nicht ausgereift ist, bleibt mit Warnhinweis wählbar.
- `pl2pl maturity [--repo DIR] [--llm URL] [--apply]` beurteilt diese Reife mit Testläufen (Liste: `registry/maturity.toml`). Die KI-Meinung von aruaru-llm ändert das Urteil nie allein.
- Bei Stacks außer RPoem / RPoRea wird `--also nodejs` (oder `next.js`) mit Hinweis akzeptiert: Wir zwingen unsere Regel „kein Node.js“ niemandem auf, empfehlen es aber nicht. Alternativen für die gewählte Sprache werden aufgelistet (RPoem / RPoRea + Reaxt, FastAPI + Jinja2, RNode.js und weitere, die wir nicht geprüft haben).
- Schwester-Repositorys, die gemeinsam entwickelt werden: Reaxt, RPoRea, RPoem, RMojo, open-cosmo, RTypeScript, RJavaScript, RNode.js und pl2pl. Ändert sich eines, werden die anderen am selben Tag geprüft.
- `pl2pl info [ui|nojs|json|connect|shared] [--lang ...]` und `webpage/info.html` erklären die Entwurfsprinzipien von RPoRea / RPoem mit Vor- und Nachteilen in 11 Sprachen.
- Die ursprünglichen `COBOL_to` / `Java_to` bleiben erhalten (nicht gelöscht); die zusammengeführten Kopien in `converters/` lieferten identische Ausgabe.

## Neu (2026-11-22 bis 2026-11-23)
- COBOL (`converters/cobol_to`): neu sind `SORT` (`USING` / `GIVING`, `INPUT` / `OUTPUT PROCEDURE`, `RELEASE`, `RETURN`), `MERGE`, `SEARCH` / `SEARCH ALL` und `INSPECT ... LEADING` / `CHARACTERS`. Die Angaben `COMP-3` und `COMP` werden jetzt gelesen.
- Eingebettetes SQL: `EXEC SQL` (Cursor, `FETCH`, `SELECT ... INTO`), `WHENEVER`, Indikatorvariablen (auch in der Schreibweise mit dem Schlüsselwort `INDICATOR`), `SQLSTATE`, `EXECUTE IMMEDIATE` sowie `PREPARE` / `EXECUTE ... USING`. Das erzeugte Python wurde wirklich ausgeführt; die Rust-Seite ist nur mit einem Schein-Handler geprüft.
- `EXEC CICS` (minimal): `SEND TEXT` zeigt Text an, `RETURN` / `ABEND` beenden das Programm. Andere Befehle bleiben als `TODO` stehen. BMS-Masken werden nicht nachgebildet.
- Java (`converters/java_to`): Methodenreferenzen, `Comparator`, `Collectors` und anonyme Klassen (alle Methoden bleiben erhalten). Auf der Rust-Seite funktionieren List-Operationen (`Vec`, `push`, Indexzugriff, `for`); das erzeugte Rust besteht `cargo check` für spring, jaxrs, servlet und spark.
- Versuch mit Spring PetClinic REST (ein Projekt, das von OpenAPI ausgeht): Die gefundenen Routen stiegen von 1 auf 37; das erzeugte Python hat 0 Syntaxfehler; abgeleitete Abfragen (`Or`, `Like`, Vergleiche, `OrderBy` usw.) laufen auf einem Speicher-Repository; die App lässt sich importieren (41 Routen); die Namen von `this.field` stimmen jetzt überein, sodass ein Aufruf Controller → Service → Repository durchläuft.
- Noch offen: Erzeugung von Repository und MapStruct-Mapper (Aufrufe bleiben an einem `TODO` stehen), eine echte Datenbank, ein echter Lauf des erzeugten FastAPI, CICS-Masken und -Dateien sowie Rust-Rümpfe mit Map oder Stream. pl2pl-Tests: 55 bestanden.

## 2026-11-25 Stand und offene Punkte

Stand: ein Werkzeug, das alte Programme (COBOL, C, C++, Fortran, Java u. a.) in die gewählte Sprache und das gewählte Framework umschreibt. Zuletzt wurde die PetClinic-Unterstützung von Java_to (ResponseEntity, Mapper, übergeordnete Datenklassen) übernommen und die mehrsprachige Dokumentation abgeglichen. Offen: Prüfung auf einem echten Mac und iPhone (solche Geräte haben wir hier nicht). Übersetzungen: KI-übersetzt (außer Japanisch und Englisch), noch nicht von Muttersprachlern geprüft.

<!-- directive-20261125-1130 -->
## 2026-11-25 Anweisung (bis 11:30 keine Rückfrage nötig)
Bis 2026-11-25 11:30 wird Unerledigtes ohne Rückfrage automatisch bis zur Fertigstellung vorangetrieben. Auch wenn die Nachfrage gering oder die Notwendigkeit niedrig erscheint oder alles von Grund auf neu gebaut werden müsste, weichen wir nicht auf ein anderes Verfahren aus, sondern bauen es richtig neu. Gemeinsam entwickelt werden: COBOL_to, Java_to, RFastAPI, 2RFastAPI (von anderen Sprachen und Frameworks zu RFastAPI-kompatiblem Code; Node.js und TypeScript sind eine optionale Ausnahme, und man kann auch beides nicht wählen), RMojo, RPoRea (Integration von RPoem und Reaxt), 2RPoRea (von anderen Sprachen und Frameworks zu RPoRea) und Reaxt (Integration von React, Next.js, Nuxt.js und Nest.js). Ändert sich eines davon, werden die anderen geprüft, und README, CLAUDE, PORTING und POLICY werden am selben Tag auf Japanisch und Englisch aktualisiert.

<!-- directive-20261125-mojo -->
## 2026-11-25 Nachtrag: RFastAPI muss aus Mojo nutzbar sein
RFastAPI behält die **Vorgabe, aus Mojo nutzbar zu sein** (Python-Syntax, Rust-Implementierung, Mojo-Unterstützung; unter Windows wird das echte Mojo in WSL über `compat/wsl-bridge` von RMojo angesteuert). Auch das Ergebnis von 2RFastAPI muss aus Mojo nutzbar sein. Aktueller Stand: `mojo/` ist eine Referenzimplementierung, und die Server der Stufen B und C sind experimentell. Als „geprüft“ bezeichnen wir nur, was wirklich ausgeführt wurde. Bis 11:30 geht es ohne Rückfrage automatisch weiter.

## 2026-11-25 Nachtrag: c2rust – Arrays, break/continue

`pl2pl c2rust` beherrscht jetzt Arrays fester Länge (`int a[8] = {...};`, `double w[4];`, fehlende Startwerte werden mit 0 aufgefüllt), lesende und schreibende Indexzugriffe (`a[j + 1]` wird zu `a[(j + 1) as usize]`), `break;`, `continue;` sowie `while (1)` als `loop`. Ein Beispiel mit Bubblesort und `while (1)` wurde in WSL mit gcc und rustc ausgeführt, und die Ausgaben stimmen vollständig überein (`1 2 3 4 5 7 8 9` / `6.00 12.00 9`). 56 Unit-Tests bestehen. Noch nicht: Zeiger, Strukturen, zweidimensionale Arrays, Arrays als Funktionsargumente und implizite Umwandlung zwischen Ganz- und Kommazahlen (`k * 1.5` muss als `(double)k` geschrieben werden).

## 2026-12-02 Update: BASIC, Textverarbeitungsdateien, s390x, Fortran

- `pl2pl basic2rust` wandelt BASIC mit Zeilennummern (der gemeinsame Kern von N88-BASIC, MSX-BASIC und Fujitsu F-BASIC) in Rust um. Es versteht ein- und zweidimensionale Felder (`DIM`), `DATA` / `READ` / `RESTORE`, `DEF FN`, `INPUT`, `SWAP` und Programme ohne Leerzeichen (`FORI=1TO3`). Mit `--dialect n88|fbasic|msx|hitachi` werden gerätespezifische Befehle gemeldet statt umgewandelt. Ein Vergleich mit einem echten BASIC steht noch aus.
- Dateien von Textverarbeitungsgeräten: `pl2pl wp-backup` kopiert Dateien Byte für Byte und prüft sie (SHA-256-Liste in `WP-MANIFEST.tsv`). `pl2pl wp-extract` holt Dateien aus Diskettenabbildern (FAT12, D88 und mit `--fbasic` auch Fujitsu-F-BASIC-Disketten). `pl2pl wp-text` wandelt Shift_JIS-Text in UTF-8, schreibt RTF (`--rtf`) und docx (`--docx`) und liest RTF und docx wieder ein. Die eigenen Formate spezieller Geräte (Shoin, OASYS, Rupo) werden noch nicht gelesen.
- `pl2pl basic-detok --format msx` und der F-BASIC-Leser machen BASIC-Dateien im Zwischencode wieder zu Text. Mit echten Diskettenabbildern wurde noch nicht getestet.
- s390x (IBM Z, Big-Endian) wurde unter QEMU geprüft: 45 `c2rust`-Beispiele, die Ausgaben von `basic2rust`, `f2rust` (17 von 17) und der COBOL-Cross-Build (`CROSS=s390x-linux-gnu bash build.sh`, 9 Beispiele) stimmen alle mit den x86_64-Ergebnissen überein. Echte IBM-Z-Hardware und z/OS sind nicht geprüft.
- `f2rust` kann jetzt DO mit Schrittweite, verschachtelte Schleifen und Schleifen ohne Durchlauf, die Ausgabe von `real` / `double precision`, `**`, ein- und zweidimensionale Felder, `parameter`, gemischte Ausdrücke aus real und integer, eingebaute Funktionen, `do while`, `exit` / `cycle` und `logical`. Die Beispiele f1 bis f17 stimmen mit gfortran überein. Noch nicht: `character`, Unterprogramme und Funktionen, formatierte Ausgabe.
- 88 Unit-Tests laufen durch. Noch offen: das Lesen von N88-BASIC-Dateien im Zwischencode (dafür braucht es eine Token-Tabelle und echte gespeicherte Dateien).


## 2026-12-02 py2rust (Python nach Rust)

- `pl2pl py2rust <dir> --out <dir>` ist neu: Es wandelt einfaches Python in Rust um (int/float/str, Rechnen, print und f-Strings, if/elif/else, while/break/continue, `for … in range`, Funktionen und Rekursion, Listen, Stringlisten, Dicts mit ganzzahligen Werten, Ausnahmen mit try/except/finally/raise, Klassen, Listen als Parameter und Rückgabewerte, Schlüsselwortargumente, Umgehung reservierter Rust-Wörter, `math.sqrt/pi`). Die Beispiele p1 bis p23 stimmen mit der Ausgabe von python3 überein. Noch nicht: Vererbung und String-Methoden (bleiben als TODO-Zeilen).
- Grenze: Python-Ganzzahlen haben keine Größenbeschränkung, der umgewandelte Code nutzt aber `i64` (bis etwa 9,2×10^18). Sehr große Werte wie große Fakultäten laufen daher über (`i128` oder Bignums später).
- `f2rust`: Zweidimensionales `where` und Zuweisung an ganze Arrays (f63) funktionieren jetzt. Noch offen: dreidimensionales `where`.
- `c2rust`: `va_copy` funktioniert jetzt (c_variadic5). Noch offen: eine `va_list` an `vprintf` und ähnliche Funktionen weitergeben.

## Mehr erfahren
[LANGUAGES.md](../../LANGUAGES.md) (Liste der Sprachen) / [COMBINATIONS.md](../../COMBINATIONS.md) (Kombinationen) / [DESIGN.md](../../DESIGN.md) (der Entwurf, vom Eigentümer geschrieben) / [components/README.md](../../../components/README.md) (mitgelieferte Teile). Diese Dateien sind auf Japanisch.


## VPS · aruaru-db

Der VPS verwendet nur aruaru-db. MongoDB ist für Verbindungstests eingerichtet und im Normalbetrieb gestoppt. Es wird nicht in beide Datenbanken geschrieben.

`--db aruaru-db` · `pgwire` · `127.0.0.1:5433`
