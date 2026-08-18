# UX 조사 — 구독제 코딩에이전트 토큰/비용 CLI (터미널 전용 개선안)

작성: 워커(Sonnet), 2026-08-18. ORDER 20 산출물. 코드 미수정, 조사만.

정확한 질문: 웹 UI를 만들지 않고도 터미널에서 훔칠 수 있는 사용성·화면 개선은 무엇인가.
먹이는 결정: 다음 스프린트 UX 백로그 (P1/P2/P3).

---

## 0. 우리 현재 화면 (기준선)

`src/report.rs` + `src/render.rs` + `src/compact.rs` 확인 결과, 이미 있는 것:

- 제조사별 → 모델별 → 기간별(날짜/주) → 구독 순서의 고정 박스+표 레이아웃
- `k`/`M`/`B` 압축 토큰 표기, `B` 이상은 색 강조 (`compact.rs`)
- 캐시히트 배지 `↓낮음 · ·정상 · ↑높음 · !쓰기만` (`report.rs::cache_flag`)
- 본전 화살표 `↑ 본전 / ↓ 아직 / · 없음`
- `NO_COLOR`/`FORCE_COLOR`/tty 감지로 색 on/off
- ANSI 폭 계산 + 한글 2셀 폭 처리(`disp_w`) — 표가 한글 라벨과 안 깨짐

없는 것(그래서 아래 제안에 유효): 터미널 폭 반응형 표, JSON 출력, 로딩 표시/캐시, `--since/--until` 류 필터, per-model breakdown 서브뷰, 소스 진단(doctor) 명령.

---

## 1. 도구 목록 표

| 이름 | 레포/사이트 | 터미널/앱 | 읽는 소스 | 라이선스 |
| --- | --- | --- | --- | --- |
| ccusage | github.com/ccusage/ccusage (vendor/ccusage) | 터미널 CLI (Rust 코어 + npm 배포) | Claude Code, Codex, OpenCode, Amp, Droid, Codebuff, Hermes, pi-agent, Goose, OpenClaw, Kilo, Kimi, Qwen, Copilot CLI, Gemini CLI, Grok Build 등 로컬 JSONL/DB | MIT |
| tokscale | github.com/junhoyeo/tokscale (vendor/tokscale) | 터미널 TUI(Ratatui) 기본 + `--light` 테이블 모드 | 30개 이상 CLI 로컬 세션 파일, Cursor는 API export 캐시 | MIT |
| AIUsage | github.com/sylearn/AIUsage (vendor/AIUsage) | macOS 네이티브 앱(SwiftUI), 메뉴바 | 자체 프록시 로그(usage-archive), OpenCode는 `opencode.db` 직독 | Apache-2.0 |
| codeburn | github.com/getagentseal/codeburn | 터미널 CLI (`npx codeburn`) | Claude Code, Cursor, Codex, Gemini 등 37+ 도구 로컬 파일 | 추정 MIT (README 미확인, NOT_CHECKED) |
| caut (coding_agent_usage_tracker) | github.com/Dicklesworthstone/coding_agent_usage_tracker | 터미널 CLI, human/robot 이중 출력 모드 | Codex, Claude, Gemini, Cursor, Copilot 등 16+ 프로바이더 | 추정, NOT_CHECKED |
| toktrack | github.com/mag123c/toktrack | 터미널 TUI(5탭) + CLI, Rust | Claude Code, Copilot CLI, Codex, Gemini, Qwen, OpenCode, pi-agent, Antigravity | 추정, NOT_CHECKED |
| TokenTracker | github.com/xiufengsun/TokenTracker (npm `tokentracker-cli`) | 터미널 CLI + 네이티브 앱 병행 | Claude Code, Codex, Cursor, Gemini, DeepSeek Harness 등 31개 | 추정, NOT_CHECKED |
| tokenking | github.com/dreamiurg/tokenking | 터미널 CLI (ccusage를 의존성으로 사용) | Claude Code 프로젝트 단위 | 추정, NOT_CHECKED |

배제(비범위 명시): AIUsage는 프록시·계정관리·앱 UI가 본체라 BRIEF의 "하지 않는 것"에 정면으로 걸림. 정보구조(구독/토큰 필드 정의, 이중계산 방지 규칙)만 참고했다.

---

## 2. 화면/정보구조 (조사 대상 3개 요약)

**ccusage** — `ccusage [daily|weekly|monthly|session|blocks|statusline]`, 기본은 daily. 소스 미지정 시 전체 통합, `ccusage <source> daily`로 단일 소스 포커스. 열: Date/Agent/Models(불릿 리스트)/Input/Output/Cache Create/Cache Read/Cost. `--breakdown`으로 모델별 서브행(`└─`) 삽입. 100컬럼 기준 반응형(좁으면 컴팩트 모드로 자동 전환, `--compact`로 강제 가능). `blocks`는 Claude의 5시간 과금 윈도우를 별도 리포트로 뽑아 진행중 블록에 burn-rate/projected 표시. `statusline`은 한 줄 압축 요약(세션/오늘/블록/burn-rate/컨텍스트%)을 Claude Code 상태줄 훅에 꽂는다.

**tokscale** — 기본은 TUI(Overview/Models/Daily/Hourly/Stats/Agents 6뷰), `--light`로 정적 테이블. `--group-by model|client,model|client,provider,model|workspace,model|session,model`로 집계 단위를 즉석 전환. `usage` 서브커맨드는 구독 쿼터를 진행률 바로 보여줌(`Session 85% left [====---]`). Cursor는 유일하게 웹 API 캐시를 쓴다(BRIEF의 예외 항목과 동일 패턴).

**AIUsage** — 대시보드 스탯카드 + 히트맵(웹/앱). Claude/Codex/OpenCode 세 소스 다 "요청 시점 가격으로 비용 동결(freeze), 이후 재계산 안 함" 원칙, 캐시 토큰은 input과 절대 합산 안 함(이중계산 방지), 프록시 로그(단기)와 usage-archive(영구) 분리. 미가격 모델은 "가격 미설정"과 "고의 0원"을 별도 필드(`pricingResolvedRequests`)로 구분해 오탐 방지.

---

## 3. 우리가 가져올 법한 UX (10개, 구현비용순 아님·우선순위는 각 항목 표기)

| # | P | 제안 (한 줄) | 출처 | 왜 우리에 맞나 | 구현비용 |
| --- | --- | --- | --- | --- | --- |
| 1 | P1 | `lcc doctor` — 소스별 경로/존재여부/파싱된 세션 수/실패 건수를 한 줄 판정으로 (`OK (n)` / `NOTHING FOUND: <path>` / `ERRORS (n)`) | codeburn `doctor` | BRIEF 성공기준 "소스 파일이 없으면 그 소스만 빈 값 + 경로 힌트"를 지금은 report.rs가 조용히 빈 칸으로만 처리. 원인 진단이 없어 사용자가 왜 Grok 줄이 비었는지 알 방법이 없음 | 중 (어댑터마다 probe 함수 하나씩, 표 렌더는 기존 render::table 재사용) |
| 2 | P1 | 터미널 폭 반응형 표 — 좁은 터미널에서 자동으로 열을 줄이고(캐시읽기/캐시쓰기 먼저 드롭), `--compact` 강제 옵션 | ccusage 반응형 테이블, tokscale sessions-column-budget 설계안 | 지금 `render::table`은 고정 폭이라 SSH/좁은 tmux 창에서 표가 줄바꿈으로 깨짐. 우리 표는 이미 컬럼이 6~8개라 ccusage보다 단순하게 임계값 하나(예: 100컬럼)만 둬도 됨 | 소 (terminal_size 크레이트 + 컬럼 드롭 우선순위 리스트) |
| 3 | P1 | 영속 캐시 — 세션 파일이 회전/삭제돼도(Claude Code 30일 보관 등) 과거 합계가 남도록 파싱 결과를 로컬에 누적 캐시 | toktrack "지속 캐시, 히스토리 유실 없음" | BRIEF의 "일할=캘린더" 월간 뷰가 정확하려면 이번 달 초 데이터가 아직 남아있어야 함. 지금은 매 실행마다 원본을 통째로 다시 읽는 구조라 상류 도구가 로그를 지우면 그 구간이 통째로 사라짐 | 대 (파일별 mtime/offset 기반 증분 파서 필요, 스키마 설계 포함) |
| 4 | P1 | `--json` 출력 — 표와 동일한 필드를 구조화로, `--no-cost`처럼 후속 플래그 조합 가능하게 | ccusage `--json`, tokscale `--json`, codeburn `--format json` | 사용자가 스프레드시트/스크립트로 이어붙이길 원할 때(성공기준엔 없지만 BRIEF "무거운 대시보드 대신 CLI"의 자연스러운 확장) 지금은 텍스트 표만 있어 파이프라인에 못 낌 | 소 (report.rs의 Row 구조체들을 그대로 직렬화) |
| 5 | P2 | `blocks`류 진행중 세션 뷰 — Claude Code 5시간 블록처럼 "지금 이 창" 하나만 burn-rate·남은시간과 함께 표시 | ccusage `blocks --active` | 구독 본전 판단을 일 단위보다 세밀하게, 세션 중간에 "오늘 이미 본전 넘었나"를 즉시 확인 가능 | 대 (Claude Code 외 소스는 "5시간 블록" 개념 자체가 없어 소스별로 다시 정의해야 함) |
| 6 | P2 | 모델 브레이크다운 서브행 — `--breakdown` 시 합계 행 아래 `└─ opus-4-6` 식으로 모델별 내역 펼치기 | ccusage `--breakdown` | 지금 모델별 표는 이미 있지만 제조사 합계 표에는 모델 정보가 없음. 옵션으로 두 표를 하나로 합치면 화면이 줄어듦 | 소 (기존 model_rows를 vendor_table에 조건부 삽입) |
| 7 | P2 | 세션/대화 단위 리포트 — `lcc session --id <id>` 로 특정 대화의 토큰·비용만 뽑기 | ccusage `session --id`, tokscale `--group-by session,model` | "이 대화 하나가 얼마였지" 질문에 지금 daily/weekly/monthly로는 못 답함. 커스텀 statusline이나 훅 스크립트에서 재사용 가능 | 중 (세션ID를 유지한 채 집계하는 경로가 현재 어댑터에 없음, 신규 파이프라인 필요) |
| 8 | P2 | human/robot 이중 출력 — 사람용 컬러 표는 그대로, `--format md`나 파이프 감지 시 ANSI 없는 플레인 텍스트로 자동 전환 | caut human/robot mode | 지금 `compact::color_enabled()`이 tty 감지는 하지만 표 자체의 박스 문자·정렬은 파이프에서도 동일. 로그/알림 봇에 붙일 때 박스 문자가 깨져 보임 | 소 (이미 있는 tty 감지 축을 표 렌더러 전체로 확장) |
| 9 | P3 | 구독 쿼터 진행률 바 — `Session 85% left [====---]` 식 ASCII 바를 구독 줄에 추가 | tokscale `usage` 뷰 | BRIEF는 "정가 vs 월정액"만 요구하지만, 실시간 쿼터(세션/주간 리셋)는 별도 데이터 소스(벤더 API)가 필요해 v1 로컬 전용 원칙과 충돌 — 그래서 P3, 있으면 좋지만 로컬 파일만으로는 못 만드는 정보 | 대 (벤더별 인증/쿼터 API 필요, BRIEF "프록시·계정관리 안함"과 긴장 관계 — 백로그로만) |
| 10 | P3 | 프로젝트/워크스페이스별 묶기 — `--instances`/`--group-by workspace,model`로 어느 레포에서 돈이 나갔는지 | ccusage `--instances`, tokscale workspace grouping | 여러 프로젝트를 오가는 사용자에게 유용하지만 우리 성공기준(소스별 모델별 토큰)엔 없는 축. 어댑터가 프로젝트 경로를 안 뽑고 있어 스키마 확장부터 필요 | 대 (Claude Code는 프로젝트 슬러그가 있지만 Codex/OpenCode는 조사 필요, NOT_CHECKED) |

---

## 4. 가져오지 말 것

- **리더보드/소셜 제출** (tokscale `submit`/`autosubmit`, 공개 프로필) — BRIEF "글로벌 리더보드 안 함"에 정면 위배.
- **프록시/게이트웨이** (AIUsage CPA Gateway, Claude/Codex/OpenCode 프록시 전체) — BRIEF "프록시·미들웨어로 계측 안 함"에 위배. 정보구조만 참고했다.
- **계정 쿠키/OAuth 관리 UI** (tokscale `cursor login`/`trae login`/`warp login`, AIUsage Credential Vault) — Cursor 예외(BRIEF 유일 허용)를 넘어서는 범위. Cursor 최소 인증 외 다른 소스에 로그인 흐름 만들지 않는다.
- **무거운 TUI 상시 모드** (tokscale 기본 TUI, toktrack 5탭 TUI) — BRIEF "무겁지 않은 CLI" 원칙과 배치. 우리는 "실행하면 표 찍고 끝" 모델을 유지해야 함. blocks류 active view는 정적 스냅샷으로만(#5), 실시간 갱신 루프는 만들지 않는다.
- **LLM 기반 세션 요약/태스크 클러스터링** (tokscale `report` — Apple FM/Claude/Codex 백엔드로 세션을 자동 제목 붙이기) — 비용·의존성이 크고 "토큰량을 보여준다"는 본질 질문과 무관.
- **낭비 탐지/절감 제안** (codeburn `get_savings` — retry tax, routing waste) — 흥미롭지만 판단 로직이 필요해 "실측값 표시"라는 우리 범위를 벗어남. 백로그로만 남긴다.

---

## 5. 로딩/대용량 JSONL 사용성

- **ccusage**: 오프라인 모드(`--offline`/`-O`)가 기본값에 가깝게 권장됨 — 가격표를 로컬 캐시에서 읽어 네트워크 지연 없이 즉시 응답. `statusline`은 특히 응답속도가 중요해 오프라인이 기본. **우리는 이미 `prices.toml`을 번들링**하므로 이 패턴은 사실상 충족(단, 자동 갱신 경로가 없다는 점은 별개 이슈 — NOT_CHECKED).
- **ccusage 성능 노트**: 디버그 모드(`--debug --debug-samples N`)로 계산 불일치 샘플을 보여줌 — 우리 `cost_lenient`가 조용히 fallback할 때 뭘 근사했는지 안 보이는 것과 대비됨. 진단 노출 관점에서 doctor(#1)와 같은 결의 개선.
- **tokscale**: 네이티브 Rust 코어(simd-json 추정)로 "10x 빠른 파싱"을 명시. TUI가 아니라 파싱 레이어의 이야기라 우리 Rust 구현에도 바로 적용 가능한 교훈 — 다만 우리는 이미 Rust라 언어 차이에서 오는 이득은 없고, 병렬화·SIMD 여부가 관건(NOT_CHECKED, 우리 어댑터 구현을 안 봤음).
- **toktrack**: 영속 캐시(`~/.toktrack/`)로 "매 실행마다 원본 재파싱" 문제와 "상류가 세션 파일을 30일 후 삭제"하는 문제를 동시에 해결. 캐시된 재실행은 ~0.04초로 보고됨. **가장 직접적으로 우리 문제(월간 뷰가 정확하려면 이번 달 초 데이터가 남아있어야 함)에 맞는 패턴** → 제안 #3.
- **tokscale sessions 탭 설계 문서**(`docs/sessions-column-budget.md`)가 다루는 문제: 좁은 터미널에서 표를 그냥 욱여넣으면 숫자가 **말없이 잘려서 그럴듯한 오답**이 된다(`$12.` 가 `$12.45`의 잘린 표시인지 구분 불가). 이건 우리 제안 #2(반응형 표)를 만들 때 그대로 재현하면 안 되는 함정으로 기록해둔다 — 열을 드롭할 땐 통째로 드롭하고, 남긴 열은 절대 자연폭 밑으로 줄이지 않는다(ccusage도 같은 원칙: 컴팩트 모드는 "열 개수를 줄인다"이지 "숫자를 자른다"가 아님).
- **진행률/프로그레스 표시**: 세 도구 모두 명시적 "로딩 스피너"는 문서에서 확인 못함(NOT_CHECKED) — ccusage/tokscale은 파싱이 워낙 빨라(초 단위 미만) 프로그레스 UI 자체가 불필요해 보임. 우리도 로컬 4개 소스 규모에서는 프로그레스 바보다 캐시(#3)가 체감 속도에 더 유효할 것.

---

## 6. NOT_CHECKED

- codeburn, caut, toktrack, TokenTracker, tokenking — 5개 모두 웹 검색 요약만 확인, 소스코드/전체 README를 직접 열람하지 않음. 라이선스, 정확한 CLI 플래그, 스크린샷은 미확인.
- ccusage의 `apps/ccusage`(npm 배포 레이어), `rust/adapters/*` 개별 어댑터 소스코드는 안 읽음 — README/문서만 확인.
- tokscale의 TUI 실제 렌더 스크린샷, `crates/tokscale-core` 파싱 성능 구현 세부(SIMD 여부 등)는 문서 언급만 확인, 코드 직접 확인 안 함.
- AIUsage의 Swift 소스(Views/*, ViewModels/*)는 파일 목록만 훑고 열지 않음 — README/USAGE_AND_BILLING.md만 읽음.
- vendor/llm-token-tracker — BRIEF 재료 레포지만 ORDER의 필수 조사 대상에 없어 이번 조사에서 제외.
- 우리 `src/adapters/*.rs` 구현부(claude.rs/codex.rs/opencode.rs/grok.rs)는 라인 수만 확인, 실제 파싱/캐싱 로직은 안 읽음 — 그래서 §5의 "이미 어느 정도 빠른가"는 추정.
- 각 도구의 실제 라이선스 파일 원문은 ccusage(MIT)·tokscale(MIT)·AIUsage(Apache-2.0) 3개만 확인, 나머지는 GitHub 요약 문구 기반 추정.
