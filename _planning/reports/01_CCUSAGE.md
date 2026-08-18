# 01_CCUSAGE — ccusage reverse (vendor only)

HEAD: `60272eab3c9174485cbc0c5a21980d352db30bbf` (`vendor/ccusage`, shallow).
조사 범위: `vendor/ccusage` 파서·가격·CLI 엔트리. 다른 vendor / 구현 / vendor 수정 없음.

---

## 1. 레포 한 줄

TypeScript 런타임 어댑터는 없고, **Rust 2024 워크스페이스**(`rust/adapters/*` + `rust/crates/*`)가 본문이다. npm `ccusage`(`apps/ccusage/src/cli.js`)는 플랫폼 네이티브 바이너리 런처일 뿐이다. 엔트리: `apps/ccusage/src/cli.js` → `rust/crates/ccusage/src/main.rs:25`. 라이선스: `vendor/ccusage/LICENSE` (MIT, © 2025 ryoppippi).

---

## 2. 소스 4열 — 로컬 토큰 실측

| 소스 | STATUS | 로컬 경로 (글로브 / env) | 파서 path:line | 토큰 필드명 | 날짜 필드 |
| --- | --- | --- | --- | --- | --- |
| **Claude Code** | **found** | `CLAUDE_CONFIG_DIR` (콤마 구분, 각 경로에 `projects/` 필요). 기본: `~/.config/claude/projects/**/*.jsonl` **그리고** `~/.claude/projects/**/*.jsonl`. 재귀 `.jsonl` (`adapters/common/src/lib.rs:14-16`). | `rust/adapters/claude/src/paths.rs:12-44` (경로). `rust/adapters/claude/src/lib.rs:254-272` (`read_usage_file`: `"usage":{` 마커 → `UsageEntry`). daily 좁은 파서 `daily.rs:256-267` (`DailyUsageLine`, agent-progress 래퍼 포함). | JSONL `message.usage`: `input_tokens`, `output_tokens`, `cache_creation_input_tokens` **또는** `cache_creation.ephemeral_5m_input_tokens` + `ephemeral_1h_input_tokens`, `cache_read_input_tokens`, 선택 `speed` (`standard`/`fast`). 사전계산 `costUSD`. advisor: `message.usage.iterations[]` where `type=="advisor_message"`. | 라인 루트 `timestamp` (ISO-8601). `types.rs:11`. daily agent-progress는 `data.message.timestamp`. |
| **Codex** | **found** | `CODEX_HOME` (콤마 구분). 기본: `~/.codex`. 실제 스캔: `{home}/sessions/**/*.jsonl` 와 `{home}/archived_sessions/**/*.jsonl`. 같은 상대경로면 **active `sessions/` 승**. 둘 다 없으면 home 자체. | `rust/adapters/codex/src/paths.rs:104-116, 20-52`. 파서 `parser.rs:156-368` (`visit_codex_session_file`). 이벤트: `type=="event_msg"` + `payload.type=="token_count"`. | `payload.info.last_token_usage` (턴 델타) 우선, 없으면 `total_token_usage` 누적 차분 (`parser.rs:320-332, 1063-1083`). 필드: `input_tokens`, `cached_input_tokens` (input에 min clip), `output_tokens`, `reasoning_output_tokens`, `total_tokens`. 모델은 직전 `turn_context` / info; 없으면 `gpt-5` 폴백 + `isFallbackModel`. | 세션 이벤트 `timestamp`. 헤드리스는 `timestamp` / `created_at` / `createdAt` (`types.rs:108-114`). |
| **OpenCode** | **found** | `OPENCODE_DATA_DIR` (콤마 구분). 기본: `~/.local/share/opencode`. 1순위 `opencode.db`, 없으면 `opencode-*.db` (채널 DB). 폴백: `storage/message/**/*.json` (DB id와 중복이면 파일 스킵). | 경로 `opencode/src/paths.rs:5-28`. DB `loader.rs:158-176, 409-420` (`SELECT id, session_id, data FROM message`). 매핑 `parser.rs:73-90`. | 메시지 JSON `tokens.input` → `input_tokens`, `tokens.output` → `output_tokens`, `tokens.cache.write` → `cache_creation_input_tokens`, `tokens.cache.read` → `cache_read_input_tokens`, `tokens.total` (폴백). 사전계산 `cost`. 모델: `modelID` + `providerID`. | `time.created` (epoch **ms**). `parser.rs:67-71, 103-108`. |
| **Cursor** | **not_found** | 없음. | `rust/crates/ccusage/src/adapter/mod.rs:1-17` 어댑터 목록에 cursor 없음. `main.rs:36-50` CLI 서브커맨드에도 없음. `docs/guide/` cursor 0건. grep `cursor`는 JSON 파서 오프셋 변수뿐. | — | — |

공유 정규화 타입: `rust/crates/ccusage-core/src/types.rs:28-48` (`TokenUsageRaw`). Claude/OpenCode는 이 형태로 모은 뒤 `cost.rs`로 간다. Codex는 `CodexRawUsage`를 유지하고 `report.rs`에서 별도 산식.

픽스처로 확인한 원본 한 줄:

- CC: `apps/ccusage/test/fixtures/claude/projects/project-alpha/session-alpha/chat.jsonl:1` — `timestamp`, `sessionId`, `message.usage.input_tokens|output_tokens|cache_creation_input_tokens|cache_read_input_tokens`, `costUSD`.
- Codex: `apps/ccusage/test/fixtures/codex/sessions/project-alpha/session-alpha.jsonl:2` — `event_msg` / `token_count` / `last_token_usage` + `total_token_usage`.

---

## 3. 가격

### 단가 테이블 (어디에 있나)

라이브가 아니라 **빌드 임베드 + 런타임 선택적 fetch**.

| 층 | path:line | 역할 |
| --- | --- | --- |
| LiteLLM 스키마 | `rust/crates/ccusage-core/src/pricing.rs:51-52, 221-233` | URL `BerriAI/litellm/.../model_prices_and_context_window.json`. 필드: `input_cost_per_token`, `output_cost_per_token`, `cache_creation_input_token_cost`, `cache_read_input_token_cost`, `*_above_200k_tokens`. |
| LiteLLM 적재 | `pricing.rs:700-732` | 커밋된 JSON 없음. `build.rs:6-32`가 `CCUSAGE_PRICING_JSON_PATH` 또는 `--features fetch-litellm-pricing`으로 받아 deflate 임베드. |
| models.dev 스냅샷 | `rust/crates/ccusage-core/src/models-dev-pricing.json` (커밋됨), `pricing.rs:19-20, 53, 906-921` | fallback. 단가는 **$/1M** → `/ 1_000_000` 해서 per-token. |
| Fast 배수 | `rust/crates/ccusage-core/src/fast-multiplier-overrides.json:1-14` | 예: `gpt-5.6-terra` 2.0, `claude-opus-4-6` prefix 6.0. |
| 산식 (공유) | `rust/crates/ccusage-core/src/cost.rs:9-32, 80-192` | 모드 `auto` / `calculate` / `display`. |
| 산식 (Codex) | `rust/adapters/codex/src/report.rs:85-87, 131-219` | cache는 create 없음. long-context는 요청 단위 272K 버킷. |

### cache / reasoning

- **cache write (create)**: 표에 없으면 `input * 1.25` (`pricing.rs:67, 719-721, 918`).
- **cache read**: 표에 없으면 `input * 0.1` (`pricing.rs:722`). Codex는 explicit 아니면 **cache read = input 정가** (`report.rs:188-192`) — Claude 기본 0.1x와 다름.
- **1h ephemeral cache write**: `input * 2.0` (`cost.rs:7, 109`). 5m는 `cache_create` 레이트.
- **200k / long-context**: LiteLLM 기본은 200K **한계 초과분만** 다른 단가 (`cost.rs:151-179`, `tiered_cost`). 모델에 `long_context_threshold`가 있으면 **요청 전체**가 그 티어 (`cost.rs:114-148`). Codex는 long-context 요청을 별 버킷으로 전액 고단가 (`report.rs:193-218`).
- **reasoning**: Codex `reasoning_output_tokens`는 **정보용**. 빌링은 `output_tokens`에 이미 포함 (`adapters/codex/src/README.md:42-43`, `report.rs:95`). 공유 `TokenUsageRaw`에 reasoning 필드 없음.
- **Fast**: usage `speed==fast`면 `Pricing.fast_multiplier` (`cost.rs:91-96`). Claude 모델명에 `-fast` suffix (`lib.rs:285-288`).
- **사전계산 비용**: Claude `costUSD`, OpenCode `cost`. `display`는 그것만, `auto`는 있으면 사용·없으면 토큰 계산, `calculate`는 항상 토큰×단가 (`cost.rs:26-32`). OpenCode는 `cost>0`이면 모드를 무시하고 stored cost (`parser.rs:162-172`).

### 구독 개념 유무

**없음 (API 종량제만).** 사용자 플랜·월정액·vs-sub 델타를 읽는 코드가 없다.

- `docs/guide/monthly-reports.md:164-215`의 “Subscription Value”는 **종량제 환산액을 보고 구독을 고민하라**는 문서 문장일 뿐, 플랜 테이블이 아니다.
- `pricing.rs:866-870`: `kimi-for-coding`처럼 구독 카탈로그가 단가 0을 올리면 **그 엔트리를 버린다** (무료로 찍히지 않게). 구독 비교가 아니다.
- Claude `usage_limit_reset_time` (`lib.rs:280-281`, `types.rs:121`)은 API 에러 라인의 리셋 시각. 쿼터/구독 대비 아님.

우리 BRIEF의 “구독료 대비 환산액”은 **이 레포에서 빌리면 안 된다.**

---

## 4. TAKE / DROP / SLIM

BRIEF “하지 않는 것”에 묶음: 웹 UI / 리더보드 / 프록시 / 업스트림 통째 벤더링 / v1에서 Gemini·Grok 등 구현 금지.

### TAKE — 아이디어만 (코드 복사 금지)

- 경로 관례와 env: `CLAUDE_CONFIG_DIR`, `CODEX_HOME`, `OPENCODE_DATA_DIR` + 위 기본 홈. 파일 없으면 그 소스만 빈 결과.
- 토큰 필드 맵 (CC snake_case usage, Codex `last_token_usage` vs 누적 차분, OpenCode `tokens.{input,output,cache}`).
- API 정가 = 토큰 × per-token. cache 기본 1.25 / 0.1, 1h write 2.0x. **우리 v1은 `calculate`에 해당** (구독 사용자는 `costUSD`/`display`가 0이거나 “공식 비용”이라 환산 목적과 어긋날 수 있음).
- 오프라인 소형 단가 테이블 개념 (라이브 LiteLLM 전체는 가져가지 않음).
- 소스 하나 실패 ≠ 전체 실패.

### SLIM — 포트 검토 (모듈만, 크레이트 통째 금지)

| 모듈 | 왜 | v1에서 얼마나 |
| --- | --- | --- |
| `adapters/claude/src/{paths,lib,daily}.rs` 의 **경로+JSONL 스캔+필드 맵** | CC가 v1 주 소스. 픽스처 형태가 곧 실측 스키마. | **포트를 검토.** sidechain/`isSidechain` 중복 제거, `advisor_message` 분리는 과대계상 방지라 유지 후보. agent-progress 래퍼(`daily.rs:141-161`)는 daily-only — 필요하면 나중에. |
| `ccusage-core/src/types.rs` `TokenUsageRaw` + `cost.rs` `calculate_cost_from_pricing` / `tiered_cost` | 산식이 짧고 BRIEF의 “토큰×단가”와 일치. | **슬림 포트 검토.** `PricingMap` 3000줄·fuzzy·catalog rules는 빼기. |
| `adapters/codex/src/{paths,parser}.rs` 의 token_count 델타 | Codex 실측의 정본에 가깝다. | **핵심만 검토.** `replay.rs` 포크/서브에이전트 재생, `speed.rs` Fast 티어는 v1에서 생략 가능(과대계상 리스크만 주석). |
| `adapters/opencode/src/{paths,loader,parser}.rs` SQLite `message.data` | OpenCode 정본이 DB. | **슬림 포트 검토.** `storage/message` JSON 폴백만 있어도 되고, 채널 DB(`opencode-*.db`)는 후순위. |

### DROP — 가져가지 말 것 (BRIEF와 정면)

- 레포 통째 / npm 네이티브 패키지 6종 / docs 사이트 / statusline / live `blocks` 모니터링 / HTTP 프라이싱 fetch.
- `adapter/mod.rs`의 Amp, Droid, Gemini, Grok, Copilot, Kimi, OpenClaw, Pi, Goose, Qwen, Hermes, Kilo, Codebuff — BRIEF v1 제외 + “하지 않는 것”.
- **Cursor**: 여기 없음. Cursor 소스는 tokscale 웨이브에 맡긴다.
- 구독 플랜 모델: 없음. AIUsage 쪽.
- LiteLLM 전체 카탈로그를 바이너리에 넣는 중량. v1은 우리가 쓰는 모델만 수동 테이블.

**먹이는 결정 (권고, 확정 아님):** v1 Claude Code 어댑터는 **경로+JSONL 필드+sidechain/advisor 규칙만 재구현**하고, 가격표는 **LiteLLM 파이프가 아니라 작은 수동 테이블**로 새로 둔다. ccusage `pricing.rs`/`PricingMap`은 빌리지 않는다.

---

## 5. 라이선스 재사용

MIT (`vendor/ccusage/LICENSE`). 코드를 가져가면 저작권 고지 유지. BRIEF는 업스트림 통째 벤더링을 금지하므로 **아이디어·슬림 재구현**이 맞고 트리 복사는 안 맞다.

---

## 6. NOT_CHECKED

- 이 머신 `~/.claude` / `~/.codex` / `~/.local/share/opencode` 실파일 존재 여부 (발주: 선택).
- `pricing.rs` ~950줄 이후: fuzzy 매칭, models.dev catalog rules, exact-only 키, override 스케일.
- LiteLLM 스냅샷 내용 (커밋 없음, 빌드 타임 fetch).
- `model_aliases.rs`, config `pricing_overrides` 스키마.
- Codex `replay.rs` / `speed.rs` 전체, 헤드리스 `CodexLogEntry` 전 분기.
- OpenCode 다중 `opencode-*.db` 선택 규칙 외 채널 의미, `time_created` 단위 이상 시 풀스캔.
- 나머지 13 어댑터 구현 (목록만 `adapter/mod.rs`로 확인).
- 테스트 실행, 네이티브 바이너리 빌드, TS 구버전 파서 (현재 `apps/ccusage/src`는 런처뿐).
- Windows 경로 / XDG 이외 OS.

---

## 파일 예산

연 파일 ~35 (파서·경로·가격·엔트리·픽스처·라이선스·관련 문서). 테스트 스위트·웹·타 어댑터 본문은 열지 않음.
