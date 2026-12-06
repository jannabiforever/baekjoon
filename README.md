# 백준 Rust 풀이

[백준 온라인 저지](https://www.acmicpc.net/)는 Rust 제출 코드에 std 외의 크레이트를 허용하지 않습니다. 이 저장소에서는 `src/`의 공용 lib를 가져다 풀이를 작성하고, 명령 하나로 제출용 파일 한 개를 만듭니다.

## 사용법

아래 예시는 1000번 문제를 기준으로 합니다. 백준과 같은 rustc 1.90이 없으면 먼저 설치하세요.

```sh
rustup toolchain install 1.90
```

1. 새 문제 파일을 만드세요.

   ```sh
   tools/new.py 1000
   ```

   이 명령은 `src/bin/<번호>.rs`를 만듭니다. 또 백준 문제 페이지를 한 번 요청해 예제를 가져오고, 예제마다 테스트를 하나씩 파일에 넣습니다. 요청에는 스크립트 전용 User-Agent `baekjoon-tools/0.1`을 씁니다. 네트워크가 없으면 빈 테스트를 넣고 그렇다고 알려 줍니다. 풀이는 `solve`에 작성하고, `main`은 표준 입력과 표준 출력으로 `solve`를 호출합니다.

2. 예제 입력으로 풀이를 실행하세요.

   ```sh
   cargo run --release --bin 1000 < in.txt
   ```

   새 파일의 `#[cfg(test)]` 블록에는 예제 테스트가 이미 들어 있습니다. `cargo test --bin 1000`으로 실행하세요. 테스트는 출력 바이트를 그대로 비교하므로 줄 끝 공백에 채점기보다 엄격합니다. 답이 여러 개인 스페셜 저지 문제에서는 맞는 풀이도 예제 테스트에 실패할 수 있으니 그 테스트를 직접 지우세요. 번들러는 이 블록도 `Main.rs`에 복사하지만, `cfg(test)` 때문에 제출 컴파일에서는 빠집니다.

3. 제출 파일을 만드세요.

   ```sh
   tools/bundle.py 1000 < in.txt
   ```

   이 명령은 `target/bundle/1000/Main.rs`를 만들고 백준과 같은 rustc 1.90, 같은 명령으로 컴파일합니다. 그다음 예제 입력으로 실행한 출력을 보여 주고, `Main.rs`를 클립보드에 복사합니다. 입력을 넘기지 않으면 실행 단계는 건너뜁니다. `Main.rs`에는 bin이 (직접 또는 다른 모듈을 거쳐) 쓰는 lib 최상위 모듈만 들어가고, `#[cfg(test)] mod` 블록은 빠집니다.

4. 백준에서 언어를 **Rust 2024**로 고르고 클립보드 내용을 붙여 넣어 제출하세요.

## 에디터 task

`.vscode/tasks.json`과 `.zed/tasks.json`은 같은 task 네 개를 정의합니다. 새 문제, 테스트, 실행, 번들입니다. 테스트, 실행, 번들 task는 지금 열려 있는 문제 파일의 번호를 씁니다. 새 문제 task는 번호를 묻는데, VS Code는 입력 창으로, Zed는 터미널에서 묻습니다. 실행 task는 터미널에서 입력을 직접 넣고 Ctrl+D로 끝냅니다. task 이름은 모두 `BOJ:`로 시작합니다.

## 구조

```text
.
├── .vscode
│   └── tasks.json       # VS Code task
├── .zed
│   └── tasks.json       # Zed task
├── Cargo.toml           # 패키지 baekjoon, 의존성 없음
├── README.md            # 이 문서
├── src
│   ├── lib.rs           # 공용 모듈 선언
│   ├── io.rs            # Scanner와 writer
│   └── bin
│       └── <번호>.rs    # 문제별 풀이
└── tools
    ├── bundle.py        # 제출용 Main.rs 생성과 컴파일
    └── new.py           # 템플릿으로 새 문제 파일 생성
```

## lib 작성 규칙

`src/`의 lib 코드는 두 규칙을 지키세요.

- `src/` 안에서는 `self::`, `super::` 같은 상대 경로만 쓰고 `crate::`는 쓰지 마세요. 번들러가 lib를 `mod baekjoon` 아래로 옮기기 때문입니다.
- bin에서 쓰는 매크로는 아직 지원하지 않습니다. lib에 `#[macro_export]`가 있으면 `tools/bundle.py`가 이유를 출력하고 멈춥니다. lib 안에서만 쓰는 `macro_rules!`는 괜찮습니다.

규칙을 어기면 제출 전에 `tools/bundle.py`의 컴파일 단계에서 오류가 납니다.

## 백준 환경

아래 값은 2026-11-24에 [백준 언어 정보 페이지](https://help.acmicpc.net/language/info/all)에서 확인했습니다.

| 항목 | 값 |
| --- | --- |
| 컴파일러 | rustc 1.90.0 (1159e78c4 2025-09-14) |
| 컴파일 명령 | `rustc --edition 2024 -O -o Main Main.rs` |
| 메모리 제한 | 문제의 메모리 제한 + 16MB |
| 라이브러리 | std만 사용 가능. rustc를 직접 호출하므로 크레이트를 쓸 수 없습니다. |
| 로컬 | cargo와 rust-analyzer는 기본 툴체인을 쓰고, `tools/bundle.py`만 `rustup run 1.90`으로 백준 버전을 사용 |

`rust-toolchain.toml`로 저장소 전체를 1.90에 고정하지 않는 이유는 최신 rust-analyzer가 1.94 미만 툴체인을 거부하기 때문입니다. 백준이 버전을 올리면 `tools/bundle.py`의 `JUDGE_TOOLCHAIN`과 위 표만 고치세요.
