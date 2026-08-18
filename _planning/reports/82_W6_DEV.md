# 82_W6_DEV — W6-1 · W6-2 · W6-3 구현

창: 2026-08-18. 브랜치 `dev/w1-trust` HEAD `e427ae5` + 워킹트리. 커밋·푸시·태그·`gh repo create` 없음.

ANSWER: **found**

낯선 사람 경로 `curl|sh` → `lcc doctor` → `lcc monthly` 가 LICENSE·README 최상단·`scripts/install.sh`·`.github/workflows/release.yml`에 박혔다. `publish = false` 유지. vendor 미포함. 산식·어댑터·렌더 코드 불변.

---

## 1. 변경 목록

| 파일 | 역할 |
| --- | --- |
| `LICENSE` | MIT. `Cargo.toml` `license = "MIT"`와 일치 |
| `Cargo.toml` | `repository`/`homepage` = `https://github.com/mingksong/lcc`, `readme = "README.md"`. `publish = false` 유지 |
| `example.lcc.toml` | `claude_code.accounts = 1`. `2026-09-13` 주석 삭제. 단가 $200/$10/$300 유지 |
| `README.md` | 최상단 3줄 = curl\|sh → doctor → monthly. config·Cursor CSV·`--help` 요약. `cargo run`/`cargo install --git`은 개발자 절 |
| `scripts/install.sh` | darwin/linux × amd64/arm64. Windows 거절. sha256 후 `~/.local/bin/lcc`. sudo 없음 |
| `.github/workflows/release.yml` | 태그 `v*` + `workflow_dispatch`. 매트릭스 3. `cargo build --release --locked`. asset 고정 이름 + `install.sh`. crates.io 없음 |
| `src/subscription.rs` | **테스트 단언만.** bundled `accounts=1` → Claude slice $200, 4소스 $610, +Grok $910 |
| `src/report.rs` | **테스트 단언만.** Anthropic 월 `$400.00` → `$200.00`. fill `27.81/200` |
| `tests/w4_6_bar.rs` | CLI 같은 구독 숫자. `tests/w3_4_timezone.rs` `accounts = 2`는 합성 픽스처로 유지 |

`_PM_STATE.md` 안 건드림. 산식·어댑터·렌더 함수 본문 불변 (`fill_of`/`ascii_bar`/`sub` 그대로).

---

## 2. 증거

| 담당 | path:line |
| --- | --- |
| README 최상단 경로 | `README.md:5-8` |
| LICENSE MIT | `LICENSE:1` ↔ `Cargo.toml:6` |
| repo/homepage/readme · publish=false | `Cargo.toml:7-10` |
| 예제 accounts=1 | `example.lcc.toml:4` · `include_str!` `src/subscription.rs:10` |
| install OS/arch | `scripts/install.sh:14-38` |
| 다운로드+checksum | `scripts/install.sh:40-63` · BASE `:6` |
| 설치 경로·PATH 한 줄 | `scripts/install.sh:7`, `:65-79` |
| sudo 없음 | `scripts/install.sh`에 `sudo` 호출 0 (주석만) |
| 릴리스 트리거 | `.github/workflows/release.yml:3-13` |
| 매트릭스 3 | `:23-28` macos-14 / macos-13 / ubuntu-latest |
| 빌드 | `:36` `cargo build --release --locked` |
| asset 고정 | `:78-85` 세 바이너리 + `.sha256` + `install.sh` |

---

## 3. VERIFICATION

`cargo test --offline` **161 passed** (lib 117 + integ 44), 0 failed, exit **0**. 2026-08-18.

lib 117 + `w3_3_json` 2 + `w3_4_timezone` 4 + `w3_5_breakdown` 5 + `w3_6_responsive` 6 + `w4_3_workspace` 6 + `w4_4_blocks` 6 + `w4_5_watch` 8 + `w4_6_bar` 2 + `w5_period` 5 = 161.

픽스처 `api$` (`$27.81`) 유지. Anthropic 바는 slice $200 → fill ≈ 0.139, 10칸 중 `=` 1 (`[=---------]`).

---

## 4. NOT_CHECKED

- 태그 → Actions → Release 실실행 (이 머신 origin 없음. 발주: 작성만이면 found)
- 소스 트리 없는 환경에서 `lcc --version` / `lcc doctor` (W6-4)
- linux aarch64 릴리스 자산 (`lcc-aarch64-unknown-linux-gnu`). 매트릭스에 없음. 크로스 지옥 회피. `install.sh`는 아치 매핑만 함 — 자산 없으면 curl 실패
- macos-13 러너 수명 (GitHub 폐기 일정). 워크플로에 적힌 대로 둠
- `workflow_dispatch`에 tag 입력 없이 돌릴 때 `softprops/action-gh-release` 동작
- rusqlite bundled 릴리스 매트릭스 실빌드 (로컬 `cargo test`만)
- Windows
- crates.io
- `gh repo create` / push / tag (금지)
