# RMojo-Memory

RMojo-Memory는 범위가 제한된 Rust 바이트 버퍼 라이브러리이며, 정수 핸들 기반의 안정적인 C ABI를 제공합니다. 프로그램은 핸들, 오프셋, 값, 길이만 교환하며 호출자가 전달한 원시 포인터를 Rust에 넘기지 않습니다. pl2pl은 지원되는 메모리 작업의 공통 계약으로 이 ABI를 사용합니다.

## 언어 인터페이스

아래 테스트에서 Rust, Python 3, RMojo, C, C++, C#, F#, PHP, Perl, Ruby, GnuCOBOL을 실제 실행했습니다. Linux의 Modular Mojo 1.3.0은 `OwnedDLHandle`로 Rust 라이브러리를 불러왔습니다. VC++에는 헤더와 예제가 있지만 MSVC는 테스트하지 않았습니다. Java, Go 및 나머지 ABI 경로는 문서만 제공됩니다.

## 작업과 제한

- 할당·해제, 채우기, 비중첩 복사, 중첩 안전 이동, 바이트 비교, 리틀엔디언 `u32` 읽기·쓰기.
- 버퍼당 최대 20,000,000바이트, 총 64 MiB, 핸들 4,096개.
- `memcpy`는 겹치는 범위를 거부합니다. 겹칠 수 있으면 `memmove`를 사용하세요. `memcmp`는 -1, 0, 1을 반환합니다.
- ABI는 Rust 원시 포인터, `MaybeUninit`, 검사되지 않은 레이아웃 캐스트를 공개하지 않습니다. 각 버퍼는 `free`로 해제하세요.

## 빌드 및 테스트

```sh
cargo test --locked
cargo build --release --locked
python -m unittest -v test_memory.py
```

라이브러리 테스트는 WSL Ubuntu 24.04에서 실행했습니다. Mojo 1.3.0은 `OwnedDLHandle`로 Rust `cdylib`를 불러와 `90`, `-1`, `120`, `305419896`을 출력했습니다. pl2pl의 두 입력 매트릭스는 Python, Rust, RMojo, C, C++, C#, F#, PHP, Perl, Ruby, GnuCOBOL에서 통과했으며, 공식 Mojo 컴파일러로 생성 코드를 빌드하지는 않았습니다. VC++, Java, Go 및 기타 플랫폼은 미검증 상태입니다.

[README.md](README.md), [README.japan.md](README.japan.md), [AGENTS.md](AGENTS.md), [POLICY.md](POLICY.md), [PORTING.md](PORTING.md), [RESUME.md](RESUME.md)를 참고하세요.
