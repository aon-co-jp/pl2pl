> 안내: 저장소 루트의 일본어 README.md가 원문입니다. 이 문서는 AI가 쉬운 말로 번역하고, 다시 AI가 원어민 수준으로 자연스러운지 검수했습니다. 사람 원어민의 확인은 아직 받지 않았습니다.

# pl2pl

## pl2pl이 뭐예요?
프로그램은 여러 가지 "언어"(프로그래밍 언어)로 쓰여 있습니다.
**pl2pl은 어떤 언어로 쓴 프로그램을 다른 언어로 바꿔 쓰는 도구입니다.**
예를 들어 PHP(Laravel)로 만든 사이트를 Python(FastAPI) 사이트로 바꿀 수 있습니다.
Windows, Linux, Mac에서 쓸 수 있습니다(v0.1.0, 아직 만드는 중입니다).

- 쓰려면 내 컴퓨터에 설치합니다. 웹사이트에는 설명과 다운로드만 있습니다 → <https://easy-web.tokyo/pl2pl/>
- 바꿀 수 없는 부분은 몰래 지우지 않습니다. `TODO`(나중에 할 일)로 남기고 이유를 보고서에 적습니다.
- 목표는 널리 알려진 언어끼리 가능한 한 많은 조합으로 바꿔 쓸 수 있게 하는 것입니다.

## 지금 할 수 있는 일
| 명령 | 하는 일 |
|---|---|
| `pl2pl php` | PHP(Laravel / Symfony) → FastAPI. 자세한 내용은 [PHP.md](../../PHP.md)(일본어) |
| `pl2pl web` | 폴더 안을 살펴 Java, COBOL, PHP, Flask/Django를 알아보고 알맞은 도구에 맡김 |
| `pl2pl ir` | (시험 단계) PHP, Python, Java의 "경로(라우트)"를 같은 모양으로 만들어 JSON, OpenAPI, FastAPI 뼈대로 출력합니다. PHP 변환도 타입, 함수 본문, 모델, 미들웨어, 템플릿을 이 모양에 담은 뒤에 씁니다 |
| `pl2pl watch` | 언어와 도구의 새 버전을 찾아 스스로 따라감 |
| `pl2pl cobol` | COBOL + JCL → GnuCOBOL(Linux) |
| `pl2pl omp` / `kokkos` / `gpu` | C/C++ 반복문을 더 빠르게 돌아가게 함(gpu는 시험 단계) |
| `pl2pl cport` | UNIX용 C 코드를 Windows와 Linux 모두에서 돌아가게 함 |
| `pl2pl pyhpc` | Numba로 Python 계산을 빠르게 함 |
| `pl2pl llm setup` | AI 도우미(aruaru-llm)를 설치합니다. 실제 설치는 아직 확인하지 못했습니다 |

## 새 버전을 스스로 따라가기
`pl2pl watch`를 매일 밤과 아침에 실행합니다.
1. 언어와 도구의 새 버전이 나왔는지 확인합니다(목록은 `registry/ecosystem.toml`).
2. 새 버전으로 테스트합니다. 통과하면 "지원하는 버전"을 스스로 새로 고칩니다.
3. 통과하지 못하면 version-control(AI의 도움)이 고쳐 봅니다.
4. 그래도 안 되면 저장해 둔 이메일 주소와 LINE으로 알려 줍니다.

참고: laravel, symfony, flask, django 등은 지금은 "새 버전이 나왔어요"라고 알려 주기만 합니다.
GitHub에서는 매일 밤과 아침에 최신 버전으로 테스트가 자동으로 돌아갑니다.

## 사용법
```
pl2pl php ./myapp --out ./out
pl2pl web ./project --target fastapi --out ./out
pl2pl ir ./project --out ./out --format openapi
```

## 알아 두세요
- pl2pl은 신중합니다. 위험해 보이는 부분은 그대로 두고 이유를 알려 줍니다. 속도는 약속할 수 없습니다.
- 작은 예제로만 시험했습니다. 크고 실제적인 프로그램에서는 아직 해 보지 않았습니다.

## 앞으로
- 자료형과 함수의 내용도 공통 모양에 담고, FastAPI 변환도 그것을 거치게 하기.
- PHP: 클래스로 만든 Blade 부품.
- 실제 이메일 알림과 AI 자동 수정 확인.
- GPU에서 돌아가는지 확인(open-cuda / open-directx).

## v0.2.0의 새 기능
- 마음대로 조합: `pl2pl web <dir> --backend <rust-axum|rust-poem|fastapi|rfastapi|rpoem|rporea> [--frontend bootstrap-ts|rust-wasm|none] [--db none|mysql|mariadb|postgres|sqlite] --out <dir>`. COBOL은 다시 쓰고, C·C++·Fortran은 그대로 실행하며 웹에서 부릅니다.
- `pl2pl c2rust`(단순한 C와 C++)와 `pl2pl f2rust`(단순한 Fortran)는 Rust를 만듭니다. `pl2pl cobol --os <linux|macos|unix|windows>`는 GnuCOBOL 빌드 스크립트를 만듭니다.

## v0.2.1의 새 소식 (2026-11-20)
- `pl2pl web --backend`에서 `rpoem` / `rporea`를 고르면 안내가 나옵니다(일본어와 영어): RPoem은 Tauri 호환, WunderGraph Cosmo 호환, tokio, WASM을 이미 포함하므로 따로 고르지 마세요. HTML5와 CSS3는 쓰지만 최소한으로, JavaScript·TypeScript·Node.js·REST는 설계상 쓰지 않습니다. `--also`로 추가한 것이 이미 포함돼 있으면 거절됩니다(종료 코드 2). 포함돼 있지만 아직 완성도가 낮은 것은 주의 문구와 함께 고를 수 있습니다.
- `pl2pl maturity [--repo DIR] [--llm URL] [--apply]`는 탐침 시험을 실행해 그 완성도를 판단합니다(대장: `registry/maturity.toml`). aruaru-llm의 AI 의견만으로는 판정이 바뀌지 않습니다.
- RPoem / RPoRea 이외의 조합에서 `--also nodejs`(또는 `next.js`)는 안내와 함께 받아들여집니다. 'Node.js를 쓰지 않는다'는 방침을 강요하지 않지만 권장하지도 않습니다. 고른 언어에 맞는 대안(RPoem / RPoRea + Reaxt, FastAPI + Jinja2, RNode.js, 그리고 우리가 확인하지 못한 다른 것들)을 보여 줍니다.
- 함께 개발하는 자매 저장소: Reaxt, RPoRea, RPoem, RMojo, open-cosmo, RTypeScript, RJavaScript, RNode.js, pl2pl. 하나를 바꾸면 같은 날 다른 저장소도 확인합니다.
- `pl2pl info [ui|nojs|json|connect|shared] [--lang ...]`와 `webpage/info.html`이 RPoRea / RPoem의 설계 사상을 장단점과 함께 11개 언어로 설명합니다.
- 원래의 `COBOL_to` / `Java_to`는 남겨 둡니다(삭제하지 않음). `converters/`에 합친 사본은 출력이 완전히 같았습니다.

## 새로운 내용 (2026-11-22 ~ 2026-11-23)
- COBOL(`converters/cobol_to`): `SORT`(`USING` / `GIVING`, `INPUT` / `OUTPUT PROCEDURE`, `RELEASE`, `RETURN`), `MERGE`, `SEARCH` / `SEARCH ALL`, `INSPECT ... LEADING` / `CHARACTERS`를 추가했습니다. `COMP-3`와 `COMP` 사용 형식도 읽을 수 있습니다.
- 내장 SQL: `EXEC SQL`(커서, `FETCH`, `SELECT ... INTO`), `WHENEVER`, 지시 변수(`INDICATOR` 키워드 형식 포함), `SQLSTATE`, `EXECUTE IMMEDIATE`, `PREPARE` / `EXECUTE ... USING`을 지원합니다. 생성된 Python은 실제로 실행해 확인했고, Rust 쪽은 가짜 핸들러로만 확인했습니다.
- `EXEC CICS`(최소 지원): `SEND TEXT`는 글자를 표시하고, `RETURN` / `ABEND`는 프로그램을 끝냅니다. 다른 명령은 `TODO`로 남깁니다. BMS 화면 맵은 재현하지 않습니다.
- Java(`converters/java_to`): 메서드 참조, `Comparator`, `Collectors`, 익명 클래스(모든 메서드를 유지)를 지원합니다. Rust 쪽에서는 List 연산(`Vec`, `push`, 인덱스 접근, `for`)이 되고, 생성된 Rust는 spring, jaxrs, servlet, spark 모두 `cargo check`를 통과했습니다.
- Spring PetClinic REST(OpenAPI에서 출발하는 프로젝트)로 시험한 결과: 찾은 경로가 1개에서 37개로 늘었고, 생성된 Python의 구문 오류는 0개이며, 파생 쿼리(`Or`, `Like`, 비교, `OrderBy` 등)가 메모리 저장소에서 실행되고, 앱을 import할 수 있으며(경로 41개), `this.field` 이름을 맞춰서 호출이 컨트롤러 → 서비스 → 저장소까지 진행됩니다.
- 아직 남은 일: 저장소와 MapStruct 매퍼 생성(호출이 `TODO`에서 멈춤), 실제 데이터베이스, 생성된 FastAPI의 실제 실행, CICS 맵과 파일, Map이나 Stream이 들어간 Rust 본문. pl2pl 테스트: 55개 통과.

## 2026-11-25 현황·남은 일

*일본어와 영어가 기본이고, 다른 언어는 AI 번역입니다(원어민 확인 전).*

현황: 오래된 프로그램(COBOL, C, C++, Fortran, Java 등)을 선택한 언어와 프레임워크로 다시 써 주는 도구입니다. 최근 Java_to의 PetClinic 지원(ResponseEntity, Mapper, 상위 데이터 클래스)을 가져오고 다국어 문서를 동기화했습니다. 남은 일: 실제 Mac과 iPhone에서의 확인(여기에는 해당 기기가 없습니다). 번역: AI 번역이며 원어민의 확인은 아직 받지 않았습니다.


<!-- directive-20261125-1130 -->
## 2026-11-25 지시(11:30까지 확인 불필요)
2026-11-25 11:30까지, 남은 일은 확인 없이 완성될 때까지 자동으로 진행합니다. 수요가 적거나 필요성이 낮다고 판단되더라도, 또는 처음부터 크게 다시 만들어야 하더라도 다른 방식으로 대신하지 않고 정면으로 다시 만듭니다. 동시에 개발하는 대상: COBOL_to, Java_to, RFastAPI, 2RFastAPI(다른 언어·프레임워크에서 RFastAPI 호환으로. Node.js와 TypeScript는 예외적으로 고를 수 있고, 고르지 않는 선택도 가능), RMojo, RPoRea(RPoem과 Reaxt의 통합), 2RPoRea(다른 언어·프레임워크에서 RPoRea로), Reaxt(React+Next.js+Nuxt.js+Nest.js의 통합). 하나를 바꾸면 다른 것도 확인하고, README, CLAUDE, PORTING, POLICY를 일본어와 영어로 같은 날 갱신합니다.

<!-- directive-20261125-mojo -->
## 2026-11-25 추가: RFastAPI는 Mojo에서 쓸 수 있어야 함
RFastAPI는 **Mojo에서 사용할 수 있는 사양**을 유지합니다(Python 구문, Rust 구현, Mojo 지원. Windows에서는 RMojo의 `compat/wsl-bridge`를 거쳐 WSL의 Mojo를 사용). 2RFastAPI의 변환 결과도 Mojo에서 쓸 수 있어야 합니다. 현재 상태: `mojo/`는 참조 구현이며 단계 B·C의 서버는 실험적입니다. Mojo에서 호출해 보는 실제 환경 확인은, 확인한 범위만 "확인됨"이라고 씁니다. 11:30까지 확인 없이 자동으로 진행합니다.

## 2026-11-25 추가: c2rust의 배열과 break/continue 지원
`pl2pl c2rust`가 고정 길이 배열(`int a[8] = {...};`, `double w[4];`. 모자란 초깃값은 0으로 채움), 인덱스 읽기·쓰기(`a[j + 1]` → `a[(j + 1) as usize]`), `break;`, `continue;`, `while (1)` → `loop`를 지원합니다. 버블 정렬과 `while (1)`이 들어간 예제를 WSL의 gcc와 rustc로 돌려 출력이 완전히 일치했습니다(`1 2 3 4 5 7 8 9` / `6.00 12.00 9`). 단위 테스트 56개 통과. 아직 안 되는 것: 포인터, 구조체, 2차원 배열, 배열을 함수에 넘기기, 정수와 소수의 암묵적 형변환(`k * 1.5`는 `(double)k`라고 써야 함).

## 2026-12-02 업데이트: BASIC, 워드프로세서 파일, s390x, Fortran

- `pl2pl basic2rust`는 줄 번호가 있는 BASIC(N88-BASIC, MSX-BASIC, 후지쯔 F-BASIC의 공통 부분)을 Rust로 바꿉니다. 1차원·2차원 배열(`DIM`), `DATA` / `READ` / `RESTORE`, `DEF FN`, `INPUT`, `SWAP`, 그리고 공백 없이 쓴 프로그램(`FORI=1TO3`)을 다룹니다. `--dialect n88|fbasic|msx|hitachi`는 기종 전용 명령을 변환하지 않고 보고합니다. 실제 BASIC과의 비교는 아직 하지 않았습니다.
- 워드프로세서 파일: `pl2pl wp-backup`은 파일을 바이트 단위로 복사하고 검사합니다(SHA-256 목록은 `WP-MANIFEST.tsv`). `pl2pl wp-extract`는 플로피 이미지(FAT12, D88, `--fbasic`을 붙이면 후지쯔 F-BASIC 디스크)에서 파일을 꺼냅니다. `pl2pl wp-text`는 Shift_JIS 텍스트를 UTF-8로 바꾸고, RTF(`--rtf`)와 docx(`--docx`)로 쓰며, RTF와 docx를 다시 읽을 수도 있습니다. 전용기(쇼인, OASYS, Rupo)의 고유 형식은 아직 읽지 못합니다.
- `pl2pl basic-detok --format msx`와 F-BASIC 읽기 기능은 중간 코드 형태의 BASIC 파일을 다시 텍스트로 되돌립니다. 실제 디스크 이미지로는 아직 시험하지 않았습니다.
- s390x(IBM Z, 빅 엔디언)를 QEMU에서 확인했습니다. `c2rust` 샘플 45개, `basic2rust` 출력, `f2rust`(17개 중 17개), COBOL 크로스 빌드(`CROSS=s390x-linux-gnu bash build.sh`, 샘플 9개)의 결과가 모두 x86_64와 일치했습니다. 실제 IBM Z 기기와 z/OS는 확인하지 못했습니다.
- `f2rust`는 이제 증분이 있는 DO, 중첩 및 0회 반복, `real` / `double precision` 출력, `**`, 1차원·2차원 배열, `parameter`, 실수와 정수가 섞인 식, 내장 함수, `do while`, `exit` / `cycle`, `logical`을 다룹니다. 샘플 f1~f17이 gfortran과 일치합니다. 아직 안 되는 것: `character`, 서브루틴과 함수, 서식이 있는 출력.
- 단위 테스트 88개가 통과합니다. 아직 남은 일: N88-BASIC 중간 코드 파일 읽기(토큰 표와 실제로 저장된 파일이 필요합니다).


## 2026-12-02 py2rust(Python → Rust)

- `pl2pl py2rust <dir> --out <dir>`를 추가했습니다. 간단한 Python을 Rust로 바꿉니다(int/float/str, 산술, print와 f-문자열, if/elif/else, while/break/continue, `for … in range`, 함수와 재귀, 리스트, 문자열 리스트, 값이 정수인 dict, try/except/finally/raise 예외, 클래스, 리스트 인자와 반환값, 키워드 인자, Rust 예약어 피하기, `math.sqrt/pi`). 샘플 p1~p23은 python3의 출력과 같습니다. 아직 안 되는 것: 상속과 문자열 메서드(TODO 줄로 남깁니다).
- 한계: Python의 정수에는 크기 제한이 없지만 변환된 코드는 `i64`(약 9.2×10^18까지)를 쓰므로 큰 팩토리얼 같은 큰 값은 넘칩니다(`i128`이나 다중 정밀도는 나중에).
- `f2rust`: 2차원 `where`와 배열 전체 대입(f63)이 이제 됩니다. 아직 남은 일: 3차원 `where`.
- `c2rust`: `va_copy`가 이제 됩니다(c_variadic5). 아직 남은 일: `va_list`를 `vprintf` 등에 넘기기.

## 더 알아보기
[LANGUAGES.md](../../LANGUAGES.md)(언어 목록) / [COMBINATIONS.md](../../COMBINATIONS.md)(조합) / [DESIGN.md](../../DESIGN.md)(설계, 소유자가 작성 중) / [components/README.md](../../../components/README.md)(함께 설치되는 부품). 이 파일들은 일본어입니다.


## VPS · aruaru-db

VPS에서는 aruaru-db만 사용합니다. MongoDB는 연결 테스트용으로 설정되어 있으며 평소에는 중지됩니다. 이중 쓰기는 비활성화되어 있습니다.

`--db aruaru-db` · `pgwire` · `127.0.0.1:5433`
