# ORDER 82 — W6-1 · W6-2 · W6-3 구현

작업 전에 읽어라:
- `/Users/mksong/Documents/llm_cost_checker/_PM_STATE.md` D14·D16·D17·D18·D22·D23·D26
- `/Users/mksong/Documents/llm_cost_checker/_planning/PLAN.md` W6
- `/Users/mksong/Documents/llm_cost_checker/_planning/RUBRIC.md` W6 구현
- `/Users/mksong/Documents/llm_cost_checker/_planning/reports/80_W6_0.md` §3·§5
- `/Users/mksong/Documents/llm_cost_checker/_planning/BRIEF.md` 성공 기준 마지막 줄

같은 워크트리 `dev/w1-trust`. D14: Grok만.

host=grok role=코드작성(DEV) agent=grok command=`grok --model grok-4.6 --effort xhigh --always-approve --no-subagents` reason=D14

## 정확한 질문

낯선 사람 경로 `curl|sh` → `lcc doctor` → `lcc monthly` 가 이 트리에 문서·라이선스·릴리스 워크플로로 박혔는가?

- `found` = 아래 담당이 모두 커밋 가능한 워킹트리에 있고 `cargo test --offline` 통과
- `not_found` = 설치 한 줄이 README 최상단에 없음
- `inconclusive` = 워크플로를 이 머신에서 태그-릴리스까지 못 돌림 (허용 — 작성만 하면 found)

## 이 답이 먹이는 결정

총괄이 W6-4 검증·W6-5 푸시 여부를 연다. **너가 origin을 만들지 마라. 푸시·태그·gh repo create·git author rewrite 금지.**

## 담당

### W6-1
1. `LICENSE` MIT. `Cargo.toml` `license = "MIT"`와 일치.
2. `Cargo.toml`에 `repository`/`homepage` = `https://github.com/mingksong/lcc`, `readme = "README.md"`. **`publish = false` 유지.**
3. `example.lcc.toml`: `claude_code.accounts = 1`. `2026-09-13` 주석 삭제. 단가 $200/$10/$300는 제품 정가면 유지. `include_str!` 기본값이 같이 바뀜.
4. `_PM_STATE.md` 는 **만지지 마라** (총괄 장부. D24 이미 처리).
5. `tests/w3_4_timezone.rs`의 `accounts = 2`는 합성 픽스처. 숫자 단언이 깨지지 않으면 그대로.

### W6-2
README 최상단 블록만 낯선 사람 경로:

```
curl -fsSL https://github.com/mingksong/lcc/releases/latest/download/install.sh | sh
lcc doctor
lcc monthly
```

그 아래: config `~/.config/lcc/lcc.toml` (example 복사), Cursor CSV, `lcc --help` 요약.
`cargo run` / `cargo install --git https://github.com/mingksong/lcc --locked` 는 **개발자 절**로 내린다.
`_planning/` · vendor · 내부 장부를 README에 올리지 마라 (D21).

### W6-3
1. `scripts/install.sh`
   - darwin/linux, amd64/arm64만. Windows면 명확히 거절.
   - `https://github.com/mingksong/lcc/releases/latest/download/` 에서 바이너리+checksum.
   - sha256 검증 후 `~/.local/bin/lcc` (override `LCC_INSTALL_DIR`).
   - PATH에 없으면 한 줄로 넣으라고 출력. `curl|sh` 가 sudo를 요구하면 안 됨.
2. `.github/workflows/release.yml`
   - 태그 `v*` (또는 workflow_dispatch).
   - 매트릭스: `macos-14` (aarch64), `macos-13` (x86_64), `ubuntu-latest` (x86_64). linux aarch64는 있으면 넣고, 크로스 지옥이면 빼고 NOT_CHECKED에 적어라.
   - `cargo build --release --locked`. rusqlite bundled. vendor 미포함.
   - asset 이름 고정: `lcc-aarch64-apple-darwin`, `lcc-x86_64-apple-darwin`, `lcc-x86_64-unknown-linux-gnu` (+ `.sha256`) + `install.sh`.
   - crates.io publish 없음.

산식·어댑터·렌더·버킷 금지 (D16).

## 산출물

- 위 파일들
- `/Users/mksong/Documents/llm_cost_checker/_planning/reports/82_W6_DEV.md` — 변경 목록, `cargo test --offline` 결과(테스트 수·exit), NOT_CHECKED

커밋은 하지 마라. 총괄이 한다.

## 비범위

- `gh repo create`, push, tag, filter-repo
- Windows
- crates.io
- `_planning/` 내용 윤문
- 구독 산식·화면

## 예산

- 신규/수정: LICENSE, Cargo.toml, example.lcc.toml, README.md, scripts/install.sh, .github/workflows/release.yml, 테스트가 깨질 때만 tests/*
- `cargo test --offline` 1회

## 완료 보고 (worker_done body — 이 스키마만)

```
OUTCOME        succeeded | partial | failed
FILES_MODIFIED 변경 파일 목록
VERIFICATION   cargo test --offline — 테스트 수와 exit code
EVIDENCE       핵심 path:line + /Users/mksong/Documents/llm_cost_checker/_planning/reports/82_W6_DEV.md
NOT_CHECKED    검증하지 않은 것·알려진 한계 (없으면 "없음")
```
