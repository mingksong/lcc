# 04_TOKSCALE — tokscale reverse

HEAD: `72a8ea0fba5249a8163c46e3bdd961b20e6477c5` (`vendor/tokscale`, 4.13.0, MIT)
범위: `vendor/tokscale`만. cargo build / 구현 / 다른 vendor / 실기기 `~/.claude` 실파일 미실시.
예산: 열어본 tokscale 파일 약 28개 (상한 45).

---

## 1. 4소스 로컬 경로

질문: tokscale은 CC / Codex / OpenCode / Cursor 토큰을 **어느 파일에서** 읽는가.

| 소스 | STATUS | tokscale가 읽는 경로 | 파서 | 비고 |
| --- | --- | --- | --- | --- |
| Claude Code | **found** | `$CLAUDE_CONFIG_DIR/projects/**/*.jsonl` (기본 `~/.claude/projects/`) + sibling `transcripts/` + `~/.cc-mirror/*/…/projects/` | `sessions/claudecode.rs` `parse_claude_file*` :407 | `ClientId::Claude` `clients.rs:414-426`. extra: `scanner.rs:614-633` |
| Codex | **found** | `$CODEX_HOME/sessions/**/*.jsonl` (기본 `~/.codex/sessions/`) + `archived_sessions/**/*.jsonl` + headless `<root>/codex/*.jsonl` | `sessions/codex.rs` `parse_codex_file_incremental` | `ClientId::Codex` `clients.rs:427-438`. scan: `scanner.rs:1681-1715` |
| OpenCode | **found** | XDG `~/.local/share/opencode/opencode.db` 및 `opencode-<channel>.db` (1.2+) + legacy `~/.local/share/opencode/storage/message/**/*.json`. extra: `scanner.opencodeDbPaths` (`OPENCODE_DB`가 기본 밖일 때) | `sessions/opencode.rs` + `opencode_schema.rs` | `ClientId::OpenCode` `clients.rs:404-413`. dbs: `scanner.rs:1578-1621`, `discover_opencode_dbs:767` |
| Cursor | **found** (네이티브 세션은 **not_found**) | tokscale 캐시 `~/.config/tokscale/cursor-cache/usage*.csv` (레거시 `~/.tokscale/cursor-cache/`). **`~/.cursor`를 읽지 않음** | `sessions/cursor.rs` `parse_cursor_file` :153 | `parse_local: false` `clients.rs:440-448`. CSV는 CLI가 Cursor API에서 받아 씀 |

Cursor 한 줄: tokscale는 Cursor 로컬 세션을 파싱하지 않는다. CLI가 `https://cursor.com/api/dashboard/export-usage-events-csv?strategy=tokens` 를 때려 CSV를 캐시한 뒤 그걸 읽는다 (`tokscale-cli/src/cursor.rs:50-51`, `wrapped.rs` / `main.rs:1481` 문구 동일: “does not parse local `~/.cursor` session data”).

Claude 보조 경로:

- `transcripts/` — `projects`의 sibling, `CLAUDE_CONFIG_DIR`를 따라감 (`scanner.rs:615-628`).
- `~/.cc-mirror/<variant>/config/projects` — cc-switch/미러 변형 (`cc_mirror.rs:22-40`). 클라이언트 id는 `cc-mirror/<name>`.
- headless `*.json`도 같은 파서가 시도 (`claudecode.rs:461-473`).
- `subagents/**/journal.jsonl`은 명시적으로 버림 (`claudecode.rs:140-146`).

OpenCode 보조:

- 채널별 DB: `opencode.db` / `opencode-stable.db` / `opencode-nightly.db` … (`scanner.rs:796-811`, README 표).
- WAL/SHM sidecar 제외.
- 레거시 JSON → SQLite 이전 완료면 `<config>/cache/opencode-migration.json`으로 JSON 스캔 스킵 (`opencode.rs:115-137`).

---

## 2. 토큰 필드 매핑 + 날짜 키

공통 내부 모델 `TokenBreakdown { input, output, cache_read, cache_write, reasoning }` (`lib.rs:249-255`). 일 키는 `UnifiedMessage::date` = unix **ms** → 로컬(또는 핀된 IANA) `YYYY-MM-DD` (`sessions/mod.rs:1014-1025`, `rebucket_date` `mod.rs:408-426`).

### Claude Code — found

와이어: JSONL `type == "assistant"` + `message.usage` (`claudecode.rs:588-708`).

| 우리 버킷 | 와이어 |
| --- | --- |
| input | `usage.input_tokens` |
| output | `usage.output_tokens` |
| cache_read | `usage.cache_read_input_tokens` |
| cache_write | `usage.cache_creation_input_tokens` |
| reasoning | **항상 0** (구조체에 필드 없음, `utils.rs:549-566`, 적용 `claudecode.rs:703-708`) |

날짜: `entry.timestamp` RFC3339 → ms (`claudecode.rs:875-878`). 없으면 파일 mtime. 가능하면 직전 user/tool_result 시각을 요청 시작으로 씀 (`:687-688`).

dedup: `message.id` + `requestId` (`:629-631`). 스트리밍 중복은 필드별 max 머지.

### Codex — found

와이어: JSONL `event_msg` + `payload.type == "token_count"` (`codex.rs:333-335`, `:504-529`).

| 우리 버킷 | 와이어 |
| --- | --- |
| input | `last_token_usage.input_tokens` − cached (cached는 input을 넘지 않게 clamp) |
| output | `output_tokens` |
| cache_read | `cached_input_tokens` 와 `cache_read_input_tokens` 중 큰 값 |
| cache_write | **항상 0** (`into_tokens` `codex.rs:191-201`) |
| reasoning | `reasoning_output_tokens` |

증분: `last_token_usage`가 1차 소스. `total_token_usage`는 단조/dedup만 (`:524-527`). 포크·리플레이·역행 스냅샷 처리가 상태기계.

날짜: 엔트리 `timestamp` 문자열 (`CodexEntry.timestamp`) + `task_started.started_at`(초). 없으면 파일 mtime (`lib.rs:809-866` fallback).

세션 id: `session_meta` 내용에서 유도. 경로가 아님 — `sessions/`와 `archived_sessions/`에 같은 세션이 있어도 1회 (`codex.rs:1-10`).

### OpenCode — found

SQLite v2: `session_message` where `type='assistant'` and `$.tokens` (`opencode_schema.rs:327-335`).
SQLite v1: `message` where `$.role='assistant'` (`:349-372`).
레거시 JSON: 파일 1개 = 메시지 1개, `role == "assistant"` (`opencode.rs:30-44`).

| 우리 버킷 | 와이어 |
| --- | --- |
| input | `tokens.input` |
| output | `tokens.output` |
| cache_read | `tokens.cache.read` |
| cache_write | `tokens.cache.write` |
| reasoning | `tokens.reasoning` (없으면 0) |

OpenCode는 `strict_cache: true` — cache 객체 없거나 read/write 빠지면 메시지 drop (`opencode_schema.rs:226-228`, `opencode.rs:60-63`).

날짜: `time.created` (보통 ms float) (`opencode_schema.rs:159-165`, JSON 경로 `opencode.rs:84`).

비용: payload `cost` > 0 이면 `CostSource::ProviderReported` — LiteLLM 재가격 안 탐 (`opencode.rs:100-107`, `lib.rs:4156-4161`).

모델: v1 `modelID`/`providerID`, v2 중첩 `model.id`/`model.providerID`.

### Cursor — found (CSV 캐시만)

일별 집계 행. 메시지 단위 아님.

| 우리 버킷 | CSV |
| --- | --- |
| input | `Input (w/o Cache Write)` |
| cache_write | `Input (w/ Cache Write)` − `Input (w/o Cache Write)` (`cursor.rs:252-255`) |
| cache_read | `Cache Read` |
| output | `Output Tokens` |
| reasoning | **항상 0** (`:268`) |

날짜: CSV `Date` (ISO 또는 date-only) → ms → 로컬 `YYYY-MM-DD`. session_id = `cursor-{account}-{date_str}` (`:257-261`). 계정은 파일명 `usage.csv` / `usage.<account>.csv`.

비용: CSV `Cost` (`$` 제거). `"Included"` / `"-"` → 0 (`:131-146`).

v1/v2/v3 헤더 분기 `cursor.rs:176-198`.

---

## 3. 어댑터 모듈 경계 — 4개만 남기고 자를 수 있나

**예. 세션 파서는 파일 단위로 이미 잘려 있다.** 레지스트리·디스패처가 한 덩어리라 *우리 트리에 벤더 crate를 가져와 4개만 켜는* 비용은 크고, *경로+필드만 베껴 새로 쓰는* 비용은 작다.

경계:

| 층 | 위치 | 4소스 자르기 |
| --- | --- | --- |
| 레지스트리 | `clients.rs` `define_clients!` — **47 클라이언트** (OpenCode=0 … Dsh=46) | 매크로 한 곳. 4줄만 남기면 컴파일은 되지만 `scanner`/`lib` match가 나머지를 부름 |
| 디스커버리 | `scanner.rs` (~3k줄) 클라이언트가 분기로 박힘 | 4소스 가드만 남기려면 대수술 |
| 파싱 디스패치 | `lib.rs` `parse_all_messages_with_pricing_*` (~4k줄+) | Claude/Codex/OpenCode/Cursor 레인만 남길 수 있음 (`:1635`, `:1767`, `:1807`, `:1919`) |
| 파서 | `sessions/<client>.rs` 53개 | **파일 삭제만으로 잘림** |
| 가격 | `pricing/` | 클라이언트 비의존. 유지 가능 |
| 제출/리더보드 | CLI `submit`/`autosubmit` + frontend | 로컬 파싱과 분리됨 (`submit_default`는 플래그일 뿐) |

`parse_local` (`clients.rs:356-358`): Claude/Codex/OpenCode = true, Cursor = **false**. Cursor는 동기화 없이 빈 캐시.

---

## 4. 가격 · 구독 비교

**가격: 있다 (API 정가 환산).**  
**구독료 대비 델타: 없다.** BRIEF가 원하는 “환산액 − 월정액”은 tokscale에 없음.

산식 (`pricing/lookup.rs` `compute_cost` :1755-1873):

```
cost = tier(input) + tier(output + reasoning) + tier(cache_read) + tier(cache_write)
```

단가 소스 (네트워크, 캐시 `~/.config/tokscale/cache/`):

1. LiteLLM `model_prices_and_context_window.json` (`pricing/litellm.rs:6-7`)
2. OpenRouter
3. models.dev
4. Cursor 하드코드 override (`pricing/mod.rs:109-171`) — Composer/GPT-5.3 등

캐시 할인: 별도 “% off” 아님. `cache_read_input_token_cost` / `cache_creation_input_token_cost`가 입력보다 낮은 단가. 128k/200k/256k/272k 티어.

구독 $0 행은 **버린다** (`EXCLUDED_LITELLM_PREFIXES = github_copilot/`, `pricing/mod.rs:24-26`, `filter_litellm_data:91-102`). 구독을 모델로 쓰지 않고 노이즈로 취급.

`tokscale-cli/src/commands/usage/` 는 **쿼터 창 %** (Claude `api.anthropic.com/api/oauth/usage` + `~/.claude/.credentials.json`, Codex `plan_type`/`rate_limit`). `UsageOutput.plan`은 플랜 이름/잔여 윈도우이지 vs-sub 달러가 아님 (`usage/mod.rs:75-90`, `usage/claude.rs:8-34`, `usage/codex.rs:55-66`).

OpenCode `cost`가 양수면 재가격하지 않음 (`lib.rs:4160-4161`).

---

## 5. 리더보드 / 네트워크 — 코어에 묶여 있나

**로컬 수집과 리더보드는 분리 가능하다.** 리더보드는 코어 파서에 컴파일 타임 의존이 없다.

묶인 것 (DROP):

| 표면 | 위치 | 역할 |
| --- | --- | --- |
| 웹 리더보드 | `packages/frontend/src/app/(main)/leaderboard/` (`page.tsx` → `getLeaderboardData`, Drizzle/`DATABASE_URL`) | `/leaderboard`, groups |
| DESIGN.md | 제품 정본이 프로필·리더보드·임베드 | 로컬 CLI 아님 |
| `tokscale submit` / `autosubmit` | `tokscale-cli` `commands/autosubmit.rs`, `main.rs` | 사용량을 tokscale.ai로 POST |
| 제출 안전 가격 | `covers_usage` / `is_submission_safe` (`pricing/mod.rs:428-447`) | 리더보드에 잘못된 단가 안 올리기 |
| Cursor sync | `tokscale-cli/src/cursor.rs` HTTP 15s | **Cursor 데이터가 네트워크 필수** |
| 가격 fetch | LiteLLM/OpenRouter URL | 단가 테이블. 토큰 수집과 별개 |

안 묶인 것: `sessions/*` 로컬 파서는 오프라인으로 `UnifiedMessage`를 만든다. `--client claude` 등으로 레인 제한 가능 (`lib.rs:185-200`).

Cursor만 예외: 로컬 진실이 없고 캐시 CSV가 네트워크의 그림자.

---

## 6. 중량 — 98MB의 정체

이 체크아웃 `du -sh vendor/tokscale` = **49M** (00_CLONE과 같음). BRIEF의 98MB는 이 SHA에서 **재현 안 됨** (풀 클론·node_modules·target 이 없는 shallow).

| 덩어리 | 크기 | 정체 |
| --- | --- | --- |
| `.git` | 19M | shallow 객체 |
| `.github/assets` | 11M | 히어로/TUI 스크린샷 PNG |
| `packages/frontend` | 11M | Next 앱 (`public` 6.9M + `src` 2.5M). lock/소스 아님 |
| `crates/` | 6.7M | Rust. core 3.9M + cli 2.8M |
| `sessions/` | 1.9M | 53 파서 |
| `pricing/lookup.rs` | 296K | 테스트가 대부분 |
| `Cargo.lock` | 104K | 락 아님 |
| `bun.lock` | 172K | 락 아님 |

**정체: 소스 전부가 아니라 git + 마케팅 에셋 + 프론트엔드.** 4소스 파서+경로+가격 골격만이면 수 MB.

---

## 자를 면 (v1 4소스만)

우리 트리에 tokscale crate를 넣지 않는다는 전제. “지우면 사라지는 모듈”은 업스트림 기준.

**KEEP (아이디어/매핑)**

- `sessions/claudecode.rs`
- `sessions/codex.rs`
- `sessions/opencode.rs` + `opencode_schema.rs` (SQLite 스키마·쿼리)
- `sessions/cursor.rs` — CSV 컬럼 매핑만. login/sync는 유지 금지(BRIEF: 로컬만)
- `sessions/utils.rs` `AnthropicUsage`
- `clients.rs`의 4 `ClientDef` 경로 표
- `scanner.rs`의 4소스 경로 분기 (표로 추출)
- `pricing/mod.rs` `compute_cost` + LiteLLM 필드 이름 (구현은 수동 단가표로 대체 가능)
- `TokenBreakdown` / `YYYY-MM-DD` 버킷

**DROP (crate/패키지/모듈)**

- crate `tokscale-cli` 전체 (TUI, submit, wrapped, auth, usage 쿼터)
- crate를 가져올 경우에도 CLI TUI (`crates/tokscale-cli/src/tui/`)
- `packages/frontend` 전체 + `packages/cli*` 네이티브 바이너리 래퍼
- `packages/tokscale` npm launcher
- `sessions/` 나머지 ~45 파서: amp, antigravity, antigravity_cli, augment, cherrystudio, cline, codebuddy, codebuff, commandcode, copilot*, crush, devin, droid, dsh, freebuff, gemini, gjc, goose, grok, hermes, jcode, junie, kilo, kilocode, kimchi, kimi, kiro, micode, mux, openclaw, opencodereview, pi, prime_agent, qwen, reasonix, roocode, senpi, synthetic, tencent_buddy, trae, warp, workbuddy, zcode, zed
- `cc_mirror.rs` (v1 불필요 — 경로 힌트만)
- `commands/autosubmit.rs`, `commands/wrapped.rs`, `auth.rs`, `device.rs`
- `commands/usage/**` (쿼터 API — vs-sub 아님. 백로그)
- `wiki.rs`, `mcp.rs`, `content_extractor.rs` (수집 본진 아님)
- docker-compose, Dockerfile*, frontend drizzle

`tokscale-core`를 통째로 의존하면 47-클라이언트 매크로·거대 `lib.rs`·rusqlite/rayon/reqwest가 따라온다. **core crate 통째 KEEP 금지.**

---

## TAKE / DROP / SLIM (BRIEF에 묶음)

결정 대상: 멀티에이전트 수집 본진을 포트할지, 경로표만 훔칠지.

| | 권고 | 이유 |
| --- | --- | --- |
| **TAKE** | 4소스 **경로 표** + 필드 매핑 (이 문서 §1–2) | BRIEF v1 어댑터와 1:1. 로컬 파일만. |
| **TAKE (선택, 얇게)** | CC/Codex/OpenCode의 *엣지*만 메모: CC `messageId:requestId` 머지, Codex `last_token_usage` 델타+포크, OpenCode v1/v2 SQL + `strict_cache` | 직접 짜면 한두 주 재발할 버그. 코드 통째 복사는 불필요. |
| **SLIM** | 자체 `adapters/{claude-code,codex,opencode,cursor}` + 수동 `pricing/` | BRIEF 스케치와 동일. LiteLLM 라이브 fetch는 선택. |
| **DROP** | tokscale crate/모노레포 벤더 | 47 어댑터, TUI, submit, 프론트, 11M 에셋. BRIEF “업스트림 전체 벤더링 금지”. |
| **DROP** | Cursor login/sync (`cursor.rs` HTTP, credentials) | BRIEF: 로컬 파일만, 프록시/네트워크 계측 없음. Cursor는 **경로표만으로 토큰이 안 나옴**. |
| **DROP** | 리더보드, autosubmit, Wrapped, usage 쿼터 TUI | BRIEF 하지 않는 것. |
| **DROP** | 구독 $0 LiteLLM 행을 “플랜 모델”로 쓰는 발상 | tokscale은 그걸 버린다. 우리 구독 대비는 config의 월정액. |

Cursor v1 선택지 (이 워커가 고르지 않음, 보고만):

1. v1에서 Cursor 어댑터를 **빈 값 + 힌트**로 두고, 사용자가 CSV를 수동 떨어뜨리면 파싱 (tokscale 컬럼 매핑 TAKE).
2. 별도 조사로 `~/.cursor` 실제 로컬 DB/로그를 찾는다 — **이 레포에는 없음**.
3. 네트워크 sync를 예외로 허용 — BRIEF와 충돌. 총괄 결정.

---

## 라이선스

MIT (`vendor/tokscale/LICENSE`, `Cargo.toml` `license = "MIT"`). 경로표·필드명 재작성은 제약 낮음. **파서 상당량을 베껴 재배포하면 저작권 고지 필요.** 통째 벤더링은 BRIEF가 이미 금지.

---

## 결정 권고 (한 줄)

**경로표(+필드 매핑)만 훔친다. 멀티에이전트 수집 본진·crate·Cursor 네트워크 스택은 포트하지 않는다.**  
CC/Codex/OpenCode는 로컬 파일이 있다. Cursor는 tokscale 안에서는 API-CSV뿐이라 v1 “로컬 파일 어댑터”가 성립하지 않는다.

---

## 파일 예산 (열어본 tokscale)

README.md, LICENSE, DESIGN.md, Cargo.toml, crates/tokscale-core/{Cargo.toml,src/lib.rs,clients.rs,paths.rs,scanner.rs,cc_mirror.rs,pricing/{mod.rs,lookup.rs,litellm.rs},sessions/{mod.rs,claudecode.rs,codex.rs,opencode.rs,opencode_schema.rs,cursor.rs,utils.rs}}, crates/tokscale-cli/src/{cursor.rs,main.rs(grep),commands/usage/{mod.rs,claude.rs,codex.rs},commands/wrapped.rs(grep)}, packages/frontend/src/app/(main)/leaderboard/page.tsx

---

## NOT_CHECKED

- 사용자 머신 실경로 (`~/.claude`, `~/.codex`, `~/.local/share/opencode`, `~/.cursor`) 존재/스키마 실측
- Cursor 데스크톱이 남기는 네이티브 DB/로그 (`~/.cursor` 자체 — tokscale가 안 읽어서 이 레포만으로는 불가)
- `message_cache.rs` / `aggregator.rs` 전체, TUI 데이터 파이프
- frontend `lib/leaderboard/*` SQL 스키마
- cargo test / tokscale 실행
- 나머지 45개 세션 파서 본문 (목록·레지스트리만)
- 가격 fetch 라이브 응답
- 00_CLONE 이후 디스크가 98M가 되는 다른 산출(풀히스토리·target)
