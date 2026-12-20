# pl2pl · 브라우저 사용 설명서 · README

[pl2pl](https://github.com/aon-co-jp/pl2pl) · [RFaRea](https://github.com/aon-co-jp/RFaRea) · [RMojo-Memory](https://github.com/aon-co-jp/RMojo-Memory) · [2RFaRea](https://github.com/aon-co-jp/2RFaRea)

## 브라우저 사용 설명서

[변환기 열기](https://easy-web.tokyo/pl2pl/docs/ja.html#usage) · 페이지를 불러온 후에는 오프라인에서도 사용할 수 있습니다. 소스 파일은 PC에 남습니다.

1. **ファイルを選ぶ / フォルダーを選ぶ / 親から選ぶ** — 파일이나 폴더 또는 상위 폴더를 선택하세요. 상위 폴더를 선택하면 바로 아래 폴더에서 프로젝트를 고릅니다. 운영체제에서 접근할 수 있는 네트워크 공유 폴더도 사용할 수 있습니다.
2. **変換方法** — 표에서 모드를 고르세요. B는 확장자로 원본 언어를 판별합니다. C~F는 원본과 대상 형식을 선택한 뒤 예제를 실행해 보세요.
3. **open-cpu** — 파일 목록과 예상 메모리 사용량을 확인하세요. 사용 가능한 메모리를 MiB로 입력하면 80% 이상일 때 경고합니다. 부족하면 나누어 처리하세요.
4. **変換する → ZIP** — 변환을 시작하고 ZIP을 다운로드하세요. 보고서와 TODO 표시를 확인한 후 생성된 코드를 테스트하세요.

파일 선택을 변경하면 예상 메모리 사용량이 갱신됩니다. 여러 파일 중 하나가 변환에 실패하면 ‘このファイルを外す’를 눌러 해당 파일을 제외하고 나머지를 확인한 뒤 다시 시도하세요. D 모드에서는 정수 덧셈과 뺄셈만 지원합니다.

[🖱️](https://easy-web.tokyo/pl2pl/docs/ja.html#mouse-help) ‘数式を計算’을 클릭하고 언어를 선택한 다음 ‘計算する’와 ‘コードを保存’을 차례로 클릭하세요. `(1.5 + 1/3) × 2^2 = 22/3`

| ID | 브라우저 사용 설명서 | pl2pl |
| --- | --- | --- |
| A | 개별 변환 | 20 + 10 |
| B | 혼합 언어 폴더 | Rust · Python · Go · C · Fortran |
| C | 메모리 연산 | 13 → 156 |
| D | 정수 계산 | 35 → 1,190 |
| E | 고정 제목 | 7 → 42 |
| F | 변수가 연결된 제목 | 30 → 870 |

UTF-8 · ≤ 200 × 1 MiB · Σ ≤ 10 MiB · `PL2PL-REPORT.txt`

파일별로 변환합니다. 의존성을 별도로 이전하고 전체 애플리케이션을 검증하세요.

### B · 혼합 언어 폴더

`main.c` → `c2rust/main.rs`
`main.py` → `py2rust/main.rs`

### D · 정수 계산 · Python → Rust

```python
x = 40
x += 2
print(x)
```

→ `42`

---

pl2pl은 지원하는 메모리 연산을 변환합니다. RMojo는 내장 rmem 모듈을 사용하며 다른 언어에서는 정수 핸들로 RMojo-Memory의 C ABI를 호출합니다.

2RFaRea는 4바이트를 읽고 RFaRea로 값을 표시하는 Rust 코드를 생성합니다.

RFaRea · memory

```rust
use rfarea::memory::{bytes, render_le, Buffer, MemoryError};

fn main() -> Result<(), MemoryError> {
    let mut data = [0_u8; 5];
    assert!(bytes::copy(&mut data[1..], &305419896_u32.to_le_bytes()));
    let direct = render_le(&data, 1)?;

    let mut buffer = Buffer::new(5)?;
    buffer.write_le(1, 305419896)?;
    let managed = buffer.render_le(1)?;
    assert_eq!(direct, managed);
    println!("{direct}");
    Ok(())
}
```

[README](README.md) · [PORTING](PORTING.md) · [AGENTS](AGENTS.md) · [POLICY](POLICY.md)
