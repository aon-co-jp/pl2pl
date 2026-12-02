> Nota: el CLAUDE.md en japonés de la raíz del repositorio es el original. Esta versión fue traducida con IA y revisada por una IA para que el español suene natural; todavía no la ha comprobado ninguna persona hablante nativa.

# pl2pl – notas de desarrollo
- **Función**: una herramienta que reescribe código entre lenguajes, frameworks y sistemas operativos (hecha en Rust, en `src/`). Los lenguajes de origen están en `docs/LANGUAGES.md` y las combinaciones en `docs/COMBINATIONS.md`. El propietario escribe el diseño en `docs/DESIGN.md`, poco a poco. **Nunca inventes la especificación en su nombre.**
- **Rumbo**: reescribir «de muchos a muchos» entre lenguajes conocidos. No construir todo de golpe; empezar por lo elegido. El sitio web solo tiene guías y descargas. La reescritura se hace en la aplicación de PC.
- **Reglas**: lo que no se pueda reescribir queda como `TODO` y se informa (nunca esconderlo). Ser prudente (si puede haber dependencias o efectos secundarios, no cambiar nada). Ejecutarlo de verdad antes de decir «terminado». Sin nuevos REST. Responder solo en japonés.
- **Forma común (IR)**: `src/ir.rs` (tipos, contenido de las funciones, modelos, middleware, plantillas) y, del lado de escritura, `src/ir_emit.rs`. El lado de entrada (PHP, Python, Java) y el de salida (JSON, OpenAPI, FastAPI) están separados, para que sea fácil añadir pares nuevos. `pl2pl php` también pasa por la misma escritura; para un cambio que no debe alterar la salida, se demuestra con un diff vacío de la salida antes y después. Los archivos sin rutas encontradas se informan. Comprobar la salida de verdad, por ejemplo con `py_compile`.
- **PHP**: `src/php.rs`, `src/blade.rs`, `src/middleware.rs`. Prueba de extremo a extremo: `tests/run-php.sh` (FastAPI real, SQLite, Jinja2). Pruebas unitarias: `cargo test --release`. En WSL: `wsl -d Ubuntu -- bash <file>`.
- **Puesta al día automática**: `pl2pl watch` (`src/watch.rs`, `registry/ecosystem.toml`). Los elementos sin comando de comprobación solo se muestran como «sin comprobar» y nunca se actualizan solos. Los avisos pasan por `--notify-file` de version-control.
- **Despliegue**: la página de presentación es `webpage/index.html`. En el VPS: `/root/easy-web.tokyo/pl2pl` (se actualiza con `git pull`; es estática, así que no hace falta reiniciar), `pl2pl-web.service` en el puerto 8142, ya añadido a `domains.toml`.
- **Trampas**: escribir los archivos con japonés usando Python `-X utf8`. Mantener los scripts de shell en LF. Git Bash reescribe las rutas `/mnt/...`. Para textos con muchas comillas o `\`, usar las herramientas Write / Edit, no un heredoc.
- **COBOL_to / Java_to**: ya integrados en `converters/`. Borrar los repositorios originales no se puede deshacer: pedir antes la aprobación final.
- **Sistema de traducción** (lenguaje humano): separado de los conversores. Los conversores no dependen de un LLM.
- **Idiomas de la documentación**: los archivos en japonés son los originales. Los archivos en inglés se reescribieron en palabras sencillas. Los demás idiomas de `docs/i18n/` son traducciones con IA (aún sin revisión de nativos). Historia anterior: `docs/HISTORY-ja.md`.

## Novedades de la v0.2.1 (2026-11-20)
- Si eliges `rpoem` / `rporea` en `pl2pl web --backend`, se muestran avisos (japonés e inglés): RPoem ya incluye funciones compatibles con Tauri y WunderGraph Cosmo, tokio y WASM, así que no los elijas aparte; HTML5 y CSS3 se usan, pero en poca cantidad; JavaScript, TypeScript, Node.js y REST no se usan por diseño. Lo que se añade con `--also` y ya está incluido se rechaza (código de salida 2); lo que está incluido pero aún no es maduro se puede elegir, con una advertencia.
- `pl2pl maturity [--repo DIR] [--llm URL] [--apply]` juzga esa madurez ejecutando pruebas de sondeo (registro: `registry/maturity.toml`). La opinión de la IA de aruaru-llm nunca cambia sola el veredicto.
- Con pilas distintas de RPoem / RPoRea, `--also nodejs` (o `next.js`) se acepta con un aviso: no imponemos nuestra regla de «sin Node.js», pero no lo recomendamos. Se listan alternativas según el lenguaje elegido (RPoem / RPoRea + Reaxt, FastAPI + Jinja2, RNode.js y otras que no hemos verificado).
- Repositorios hermanos que se desarrollan juntos: Reaxt, RPoRea, RPoem, RMojo, open-cosmo, RTypeScript, RJavaScript, RNode.js y pl2pl. Cuando uno cambia, los demás se revisan el mismo día.
- `pl2pl info [ui|nojs|json|connect|shared] [--lang ...]` y `webpage/info.html` explican los principios de diseño de RPoRea / RPoem, con ventajas e inconvenientes, en 11 idiomas.
- Los originales `COBOL_to` / `Java_to` se conservan (no se borran); las copias integradas en `converters/` dieron una salida idéntica.

## Novedades (2026-11-22 a 2026-11-23)
- COBOL (`converters/cobol_to`): se añadieron `SORT` (`USING` / `GIVING`, `INPUT` / `OUTPUT PROCEDURE`, `RELEASE`, `RETURN`), `MERGE`, `SEARCH` / `SEARCH ALL` e `INSPECT ... LEADING` / `CHARACTERS`. Ahora también se leen los usos `COMP-3` y `COMP`.
- SQL embebido: `EXEC SQL` (cursores, `FETCH`, `SELECT ... INTO`), `WHENEVER`, variables indicadoras (incluida la forma con la palabra clave `INDICATOR`), `SQLSTATE`, `EXECUTE IMMEDIATE`, y `PREPARE` / `EXECUTE ... USING`. El Python generado se ejecutó de verdad; en el lado de Rust solo se comprobó con un manejador simulado.
- `EXEC CICS` (mínimo): `SEND TEXT` muestra texto, y `RETURN` / `ABEND` terminan el programa. Los demás comandos quedan como `TODO`. Los mapas BMS no se reproducen.
- Java (`converters/java_to`): referencias a métodos, `Comparator`, `Collectors` y clases anónimas (se conservan todos los métodos). En el lado de Rust funcionan las operaciones con List (`Vec`, `push`, acceso por índice, `for`), y el Rust generado pasa `cargo check` con spring, jaxrs, servlet y spark.
- Prueba con Spring PetClinic REST (un proyecto que parte de OpenAPI): las rutas encontradas pasaron de 1 a 37; el Python generado tiene 0 errores de sintaxis; las consultas derivadas (`Or`, `Like`, comparaciones, `OrderBy`, etc.) se ejecutan sobre un repositorio en memoria; la aplicación se puede importar (41 rutas); y los nombres de `this.field` ya coinciden, así que una llamada recorre controlador → servicio → repositorio.
- Pendiente: generar el repositorio y el mapeador MapStruct (las llamadas se detienen en un `TODO`), una base de datos real, una ejecución real del FastAPI generado, los mapas y archivos de CICS, y los cuerpos en Rust con Map o Stream. Pruebas de pl2pl: 55 superadas.

## 2026-11-25 Situación actual y pendientes

Estado: una herramienta que reescribe programas antiguos (COBOL, C, C++, Fortran, Java, etc.) en el lenguaje y el framework que elijas. Hace poco incorporó el soporte de PetClinic de Java_to (ResponseEntity, Mapper, clases de datos padre) y se sincronizó la documentación multilingüe. Pendiente: comprobar en un Mac y un iPhone reales (aquí no tenemos esos dispositivos). Traducciones: hechas por IA, aún sin revisión de hablantes nativos.

## 2026-11-25 Adenda: sincronización de los conversores
Se incorporaron a `converters/cobol_to` el paso de EXEC CICS LINK/XCTL a CALL de COBOL_to (`7d67bbf`) y a `converters/java_to` el operador ternario de Java_to en los cuerpos de Rust (`e9ac300`). Pruebas: Java_to 39, COBOL_to 25 y pl2pl 55, todas superadas. Pendiente: dispositivos Mac e iPhone reales y comprobar que el FastAPI generado arranca con una base de datos real.

## 2026-11-25 Adenda: la elección entre varias implementaciones, fijada con una prueba
Cuando la interfaz de un repositorio tiene varias implementaciones, el generador ya daba prioridad a la que funciona en memoria (sin Jdbc ni Jpa en el nombre) y, si no hay, tomaba la primera (la nota anterior de «no admitido» estaba desfasada). Ahora queda fijado con la prueba unitaria `multiple_impls_prefer_non_db_one` (Java_to: 40 superadas). Pendiente: mapeadores complejos de MapStruct y comprobar que arranca con una base de datos real.

## 2026-11-25 Adenda: soporte de @Mapping de MapStruct
`@Mapping(target=..., source="a.b")` (atributo de origen anidado), `ignore=true` y `constant="..."`, puestos en los métodos del mapeador, ahora se pasan a `MapperBase._to(cls, src, rename, ignore, const)` del Python generado. Se cubre con la prueba unitaria `mapstruct_mapping_annotations` (Java_to: 41 superadas) y con una comprobación en tiempo de ejecución (`owner.name` a `fullName`, ignore y constante). Pendiente: la forma anidada `@Mappings({...})`, `expression=`, `@MappingTarget` y comprobar que arranca con una base de datos real.

<!-- directive-20261125-1130 -->
## 2026-11-25 Instrucción (sin confirmación hasta las 11:30)
Hasta el 2026-11-25 a las 11:30, lo pendiente se lleva hasta el final de forma automática, sin pedir confirmación. Aunque parezca que hay poca demanda o poca necesidad, o aunque haya que rehacer mucho desde cero, no se sustituye por otro método: se rehace de frente. Se desarrollan a la vez: COBOL_to, Java_to, RFastAPI, 2RFastAPI (convierte otros lenguajes y frameworks a código compatible con RFastAPI; Node.js y TypeScript se pueden elegir como excepción, y también se puede no elegirlos), RMojo, RPoRea (integración de RPoem y Reaxt), 2RPoRea (convierte otros lenguajes y frameworks a RPoRea) y Reaxt (integración de React + Next.js + Nuxt.js + Nest.js). Cuando cambia uno, se revisan los demás, y README, CLAUDE, PORTING y POLICY se actualizan en japonés e inglés el mismo día.

<!-- directive-20261125-mojo -->
## 2026-11-25 Adenda: RFastAPI debe poder usarse desde Mojo
RFastAPI mantiene la **especificación de poder usarse desde Mojo** (sintaxis de Python, implementación en Rust, compatibilidad con Mojo; en Windows se usa el Mojo real de WSL a través de `compat/wsl-bridge` de RMojo). El resultado de 2RFastAPI también debe poder usarse desde Mojo. Estado actual: `mojo/` es una implementación de referencia, y los servidores de las etapas B y C son experimentales. Solo se escribe «comprobado» sobre lo que se ejecutó de verdad. Se continúa de forma automática, sin pedir confirmación, hasta las 11:30.

## Política de API Versionless (2026-11-25)
Las API de este repositorio son **Versionless**: no se pone `v1` ni similares en las URL ni en los nombres de paquete, y se evoluciona solo añadiendo, sin romper la compatibilidad. Los campos solo se añaden, los campos nuevos son opcionales y los campos desconocidos se ignoran. Para cambiar un nombre se añade el nuevo y se marca el antiguo como obsoleto (el plazo por defecto es de 6 meses o más, y solo se elimina tras confirmar que no se usa en absoluto). Los enum admiten valores desconocidos. Las correcciones urgentes de seguridad son la excepción. Los nombres `.v1` existentes se conservan por ahora para no romper a quien los llama; se añade un alias sin versión y `.v1` se retira por etapas. Detalles y fuentes: al final de [`runo/API-POLICY.md`](https://github.com/aon-co-jp/runo/blob/main/API-POLICY.md). La aplicación se hará paso a paso a partir de ahora.

## Política de API: abolir REST y pasar a gRPC / Connect
Este repositorio **no crea nuevas API REST**. Las API que se llaman desde el navegador o con `curl` usan **llamadas simples de Connect** (`POST /<paquete>.<Service>/<Method>`, `content-type: application/json`); entre servicios se usa **gRPC / gRPC-web**. GraphQL es de solo lectura. El REST existente se migra cuando se toca, y una vez migrado se elimina la ruta antigua. El JSON se lee con RS-JSON (`from_str_secure` / `parse_secure`). Las únicas excepciones son los casos en que el estándar de la otra parte fija la forma (ACME, callbacks de OAuth/OIDC, webhooks de terceros, comprobaciones de estado, archivos estáticos y OTLP). Si hay dudas, Connect. Fuente de verdad: [`runo/API-POLICY.md`](https://github.com/aon-co-jp/runo/blob/main/API-POLICY.md).

## 2026-12-02 Actualización: BASIC, archivos de procesadores de texto, s390x, Fortran

- `pl2pl basic2rust` convierte BASIC con números de línea (el núcleo común de N88-BASIC, MSX-BASIC y Fujitsu F-BASIC) a Rust. Admite matrices de una y dos dimensiones (`DIM`), `DATA` / `READ` / `RESTORE`, `DEF FN`, `INPUT`, `SWAP` y programas escritos sin espacios (`FORI=1TO3`). Con `--dialect n88|fbasic|msx|hitachi`, las instrucciones propias de un modelo se avisan en lugar de convertirse. Todavía no se ha comparado con un BASIC real.
- Archivos de procesadores de texto: `pl2pl wp-backup` copia los archivos byte a byte y los comprueba (lista SHA-256 en `WP-MANIFEST.tsv`). `pl2pl wp-extract` saca archivos de imágenes de disquete (FAT12, D88 y, con `--fbasic`, discos Fujitsu F-BASIC). `pl2pl wp-text` convierte texto Shift_JIS a UTF-8, escribe RTF (`--rtf`) y docx (`--docx`) y vuelve a leer RTF y docx. Los formatos propios de las máquinas dedicadas (Shoin, OASYS, Rupo) aún no se leen.
- `pl2pl basic-detok --format msx` y el lector de F-BASIC devuelven a texto los archivos BASIC en código intermedio. Aún no se ha probado con imágenes de disco reales.
- Se comprobó s390x (IBM Z, big-endian) con QEMU: 45 ejemplos de `c2rust`, las salidas de `basic2rust`, `f2rust` (17 de 17) y la compilación cruzada de COBOL (`CROSS=s390x-linux-gnu bash build.sh`, 9 ejemplos) coinciden con los resultados de x86_64. No se han comprobado el hardware IBM Z real ni z/OS.
- `f2rust` ahora admite DO con paso, bucles anidados y de cero vueltas, la salida de `real` / `double precision`, `**`, matrices de una y dos dimensiones, `parameter`, expresiones que mezclan reales y enteros, funciones intrínsecas, `do while`, `exit` / `cycle` y `logical`. Los ejemplos f1 a f17 coinciden con gfortran. Todavía no: `character`, subrutinas y funciones, salida con formato.
- Pasan 88 pruebas unitarias. Sigue pendiente: leer archivos N88-BASIC en código intermedio (hace falta una tabla de tokens y archivos guardados reales).

## 2026-12-02 py2rust (Python a Rust)

- `src/py2rust.rs` trabaja línea por línea, y la sangría decide dónde van los `{}`. Los ejemplos están en `tests/samples/py2rust/` y se comprueban comparando la salida de python3 y de rustc (WSL Ubuntu-24.04).
- Trampa: si se escribe una expresión regular con sed o perl, se pierden las barras invertidas. Corrige esas líneas con la herramienta Edit.
- También hecho hoy: `where` de 2 dimensiones en `f2rust` (f63) y `va_copy` en `c2rust` (c_variadic5). Pendiente: `where` de 3 dimensiones, pasar una `va_list` a `vprintf`, herencia en py2rust.
