# 05_SYNTH — slim architecture

Date: 2026-08-18
Inputs only: BRIEF + 4 RE reports (`01`–`04`). vendor 재조사 없음. 코드 없음.
HEAD pointers (from RE): ccusage `60272eab` · AIUsage `1894ccb2` · tracker `263ec2ff` · tokscale `72a8ea0f`

판정 어휘: **port** = 그 레포 모듈을 스펙으로 슬림 재구현 (crate/앱 벤더 금지). **idea** = 경로·필드·공식만 참고. **drop** = 쓰지 않음.

---

## 1. 소스 × 레포 채택 표

| 소스 \ 레포 | ccusage | AIUsage | llm-token-tracker | tokscale |
| --- | --- | --- | --- | --- |
| **Claude Code** | **port** `adapters/claude` 경로+JSONL+sidechain/advisor. CC 정본에 가장 가깝고 픽스처 있음. `01` §2, §4 SLIM | **drop** 프록시 아카이브만. JSONL 스캔 없음. BRIEF 로컬-only와 충돌. `02` §2, §4 DROP | **drop** `~/.claude` 미참조. 4소스 매치 0. `03` §2 | **idea** 경로 보강(`transcripts/`, `$CLAUDE_CONFIG_DIR`) + `message.id`/`requestId` 머지. crate 금지. `04` §1–2, §6 TAKE |
| **Codex** | **port** `adapters/codex` `{paths,parser}` — `event_msg`/`token_count` + `last_token_usage` 델타. `replay.rs`/`speed.rs`는 v1 생략. `01` §2, §4 SLIM | **idea** cache⊂input (`cached=min(cached,input)`, `input-=cached`). Swift/프록시 금지. `02` §2 Codex 토큰, §4 TAKE | **drop** 세션 JSONL 없음. `03` §2 | **idea** `archived_sessions/` + 포크/역행 스냅샷 메모. `cache_write=0`. crate 금지. `04` §2 Codex, §6 TAKE 선택 |
| **OpenCode** | **port** `adapters/opencode` `{paths,loader,parser}` — `opencode.db` `message.data`. 채널 DB·레거시 JSON은 후순위. `01` §2, §4 SLIM | **idea** `tokens.{input,output,cache.read,cache.write}` + `reasoning`은 합에 안 넣음. 프록시 아카이브 금지. `02` §2 OpenCode, §4 TAKE | **drop** DB/JSON 미참조. `03` §2 | **idea** v1/v2 SQL + `strict_cache` + `time.created`. `cost>0` 재가격 스킵은 v1에서 **따르지 않음**(아래 §3 A6). `04` §2 OpenCode |
| **Cursor** | **drop** 어댑터·CLI·문서 전부 없음. `01` §2 Cursor **not_found**, §4 DROP | **drop** 계정 API/%만. 로컬 토큰 파일 없음. `02` §2 Cursor, §4 DROP | **drop** 없음. `03` §2 | **idea** CSV 컬럼 맵만 (`Input w/o Cache Write` 등). login/sync/`~/.config/tokscale/cursor-cache` HTTP **drop**. `04` §1, §5–6 |

한 줄 결론: **본진은 ccusage 3어댑터 슬림 포트. tokscale은 경로/엣지 치트시트. AIUsage는 cache 정규화·일키 아이디어만. tracker는 레포 단위 drop.** Cursor는 네 레포 모두 로컬 진실이 없다 → v1은 **빈 값 + 경로 힌트**, 수동 CSV가 있으면 tokscale 컬럼으로만 파싱.

교차 모듈 (소스 칸 밖):

| 모듈 | 채택 | 포인터 |
| --- | --- | --- |
| ccusage `cost.rs` `calculate_cost_from_pricing` / `tiered_cost` | **port (slim)** — in/out/cacheR/cacheW. `PricingMap`·fuzzy·LiteLLM fetch **drop** | `01` §3, §4 SLIM |
| ccusage `TokenUsageRaw` | **idea** — 4필드 정규 모델 | `01` §2 `types.rs:28-48` |
| AIUsage `costForTokens` | **idea** — 같은 4항 `/1e6`. Swift 불필요 | `02` §3.1 `:155-161` |
| tracker `calculateCost` | **drop** (테이블·in/out-only). 2줄 공식은 위와 중복 | `03` §3, §4 DROP 테이블 |
| tokscale `compute_cost` + LiteLLM 라이브 | **drop** 네트워크 카탈로그. 필드명만 idea | `04` §4, §6 DROP crate |
| AIUsage 쿼터 엔진 / Codex·Cursor 공식 API | **drop** 계정·쿠키·네트워크. 구독 대비 산식 **없음** | `02` §3.4, §4 DROP |
| tokscale `commands/usage/**` 쿼터 % | **drop** vs-sub 달러 아님 | `04` §4, §6 DROP |

라이선스: ccusage MIT · tokscale MIT · tracker MIT · AIUsage Apache-2.0. 슬림 재구현+고지. 통째 벤더링은 BRIEF 금지 (`01` §5, `02` §5, `03` §5, `04` 라이선스).

---

## 2. v1 모듈 경계

BRIEF 스케치 유지. 언어는 추천만 (§5). 디렉터리 이름은 논리 경계다.

```
adapters/           # 로컬 파일만. 네트워크 계측 없음
  claude-code/      # port: ccusage claude paths+JSONL
  codex/            # port: ccusage codex token_count 델타
  opencode/         # port: ccusage opencode SQLite
  cursor/           # stub: 파일 없으면 빈 값+힌트. 수동 CSV면 tokscale 컬럼 idea
pricing/            # 수동 단가 테이블 (쓰는 모델만). 런타임 fetch 없음
subscription/       # 사용자 config (플랜명+월정액+계정 수). 라이브 잔여% 아님
cli/                # today / daily / by-model / vs-sub
```

실패  isol: 소스 파일 없음 → 그 소스만 빈 결과 + 경로 힌트. 전체 실패 아님 (`01` §4 TAKE, BRIEF 성공 기준).

### 명시적 DROP (v1에 넣지 말 것)

- 웹 UI / SwiftUI / 메뉴바 / 리더보드 / submit·autosubmit / Wrapped
- 프록시·미들웨어 계측 (AIUsage QuotaServer, tracker `TokenTracker.wrap`)
- 업스트림 crate/모노레포 벤더 (`tokscale-core`, ccusage 워크스페이스, QuotaBackend)
- Cursor HTTP login/sync, 쿠키, `cursor.com/api/*`
- 공식 쿼터 창 % (Claude oauth usage, Codex wham/usage, Cursor usage-summary)
- LiteLLM/OpenRouter/models.dev 라이브 fetch, 3000줄 PricingMap
- Fast multiplier / 1h ephemeral 2.0x / 200k·272k 티어 (v1 단순 정가. 백로그)
- Codex `replay.rs` 포크 재생, CC agent-progress daily 래퍼, `cc_mirror`
- Grok/Gemini/Amp/Droid/OpenClaw 외 §4 백로그 클라이언트
- MCP 서버, KRW 환율, webhook, 계정 관리

---

## 3. 구독 대비 산식 초안

네 레포 모두 **환산액 − 월정액 델타 없음** (`01` §3.3, `02` §3.4 **not_found**, `03` §3 구독 없음, `04` §4). 아래는 BRIEF 표 + 사용자 구독으로 **신규 초안**. 숫자는 가정이 바뀌면 같이 바뀐다.

### 3.1 기호

소스 `s ∈ {claude-code, codex, opencode, cursor}`.
모델 `m`. 일 `d` (로컬 `yyyy-MM-dd`, AIUsage/tokscale/ccusage 공통 관례).

```
tokens(s,m,d) = { in, out, cacheR, cacheW }     # reasoning은 표시만 (A5)

api$(s,m,d) = (
    in    * price_in(m)
  + out   * price_out(m)
  + cacheR * price_cr(m)
  + cacheW * price_cw(m)
) / 1_000_000

api$(s,d)   = Σ_m api$(s,m,d)
api$(s,D)   = Σ_{d∈D} api$(s,d)                 # D = 하루 | MTD | 달
```

Codex 정규화 (idea, 포트 전 적용): `cacheR = min(cached, raw_in)`, `in = raw_in - cacheR` (`02` `+FileParsing.swift:99-107`, `01` Codex 필드, `04` `codex.rs:191-201`).

### 3.2 구독 귀속 (기본 = 소스별)

BRIEF: 소스→구독이 기본. 전체 합산은 옵션.

| 소스 | config 키 | 월정액 `sub$(s)` (2026-08-18) | 9/13 이후 |
| --- | --- | --- | --- |
| claude-code | Claude Code | `$200 × accounts` (지금 2 → **400**) | accounts=1 → **200** |
| codex | Codex | 200 | 200 |
| cursor | Cursor Ultra | 200 | 200 |
| opencode | OpenCode Go | 10 | 10 |
| *(어댑터 없음)* | Grok Superheavy | 300 — **합계 옵션만** | 300 |

`accounts`는 config. 9/13 자동 스위칭은 v1 필수 아님 — 사용자가 숫자를 내리면 된다.

### 3.3 일할 · 델타

```
days(M)        = <가정 A1>
slice$(s, D)   = sub$(s) * |D| / days(M)

delta$(s, D)   = api$(s, D) − slice$(s, D)
                 # + 이면 정가 환산이 구독 슬라이스보다 큼 (구독이 이득)
                 # − 이면 환산 < 슬라이스 (데이터 공백일 수 있음 — A4)
```

표시 기본:

```
vs-sub per source:   api$(s,today)  vs  slice$(s, {today})
vs-sub portfolio:    Σ_s api$(s,today)  vs  Σ_s slice$(s, {today})   # Grok는 A3
```

MTD 옵션: `D = {1..today}` , `slice$ = sub$ × day_of_month / days(M)`.

### 3.4 가정 (총괄이 고를 것)

| id | 항목 | 권고 | 대안 | 왜 가정인가 |
| --- | --- | --- | --- | --- |
| **A1** | 일할 분모 | **캘린더** `days_in_month(d)` (8월=31) | 고정 30 · 롤링 30 | BRIEF가 synth에 가정만 맡김. 레포에 분모 없음 |
| **A2** | 귀속 | **소스별** (표 3.2). 포트폴리오는 한 줄 옵션 | 전부 한 분모에 몰기 | BRIEF 정본 |
| **A3** | Grok $300 | **포트폴리오 합계에만** (`include_in_total: true`). 어댑터·per-source 줄 없음 | 합계 제외 / (비권고) 가짜 소스 줄 | v1 어댑터 밖. 넣으면 오늘 슬라이스 +$9.68(31일) |
| **A4** | Cursor 무데이터 | `api$=null` 표시 **"no local data"** — `delta$`를 $0−slice$로 **계산하지 않음** | 0으로 넣고 “절약”처럼 보이게 | 로컬 파서 없음 (`01`/`02`/`04`) |
| **A5** | reasoning | **과금 합에 안 넣음.** 컬럼만 | tokscale식 `out+reasoning` | ccusage: reasoning ⊂ output 빌링 (`01` §3). tokscale는 더함 (`04` §4). 더하면 이중계상 위험 |
| **A6** | 사전계산 `costUSD` / OpenCode `cost` | v1은 항상 **calculate** (우리 표). stored cost는 참고 컬럼 | `auto`(있으면 stored) | 구독 세션 stored가 0이면 환산이 사라짐 (`01` §3, `02` OpenCode cost=0) |
| **A7** | cache 기본 배율 | 표에 없으면 write=`in×1.25`, read=`in×0.1` (ccusage). Codex write=0 | 미지 모델은 cache 항 0 | 슬림 표에 구멍 날 때 |
| **A8** | 장기 컨텍스트 티어 | **v1 생략** (단일 단가) | 200k/272k | 중량. 백로그 |

### 3.5 숫자 스케치 (A1=캘린더 31, A3=두 줄)

2026-08 슬라이스/일:

| 묶음 | 월 | /31 |
| --- | --- | --- |
| 4소스 (Grok 제외) | $810 | $26.13 |
| + Grok | $1,110 | $35.81 |
| 9/13 이후 4소스 | $610 | (그 달 days로) |
| 9/13 이후 + Grok | $910 | |

BRIEF 스케치 `$41.20 today`: 4소스 대비 delta `41.20−26.13 = +$15.07`. Grok 포함 `41.20−35.81 = +$5.39`. (입력이 가설 금액 — 실측 아님.)

---

## 4. 백로그 CLI (v1 아님)

v1 명령만: `today` · `daily` · `by-model` · `vs-sub`.

### 4.1 업스트림이 지원하는 나머지 클라이언트

교집합 + 합집합. v1 4소스 제외.

| 출처 | 클라이언트 |
| --- | --- |
| ccusage `adapter/mod.rs` (`01` §4 DROP) | Amp, Droid, Gemini, Grok, Copilot, Kimi, OpenClaw, Pi, Goose, Qwen, Hermes, Kilo, Codebuff |
| tokscale `sessions/*` (`04` §6 DROP, ~45) | amp, antigravity(+cli), augment, cherrystudio, cline, codebuddy, codebuff, commandcode, copilot*, crush, devin, droid, dsh, freebuff, gemini, gjc, goose, **grok**, hermes, jcode, junie, kilo, kilocode, kimchi, kimi, kiro, micode, mux, openclaw, opencodereview, pi, prime_agent, qwen, reasonix, roocode, senpi, synthetic, tencent_buddy, trae, warp, workbuddy, zcode, zed |

Grok는 구독은 있어도 어댑터는 여기.

### 4.2 업스트림 표면 → 우리 백로그 명령

| 후보 명령 | 출처 | v1에 안 넣는 이유 |
| --- | --- | --- |
| `weekly` / `monthly` / `session` | ccusage reports, AIUsage 카드 | BRIEF는 today+daily |
| `blocks` / live | ccusage live blocks | 모니터링 중량 |
| `statusline` | ccusage | 셸 프롬프트, 비범위 |
| `quota` / remaining % | tokscale `usage/`, AIUsage official | 네트워크·쿠키. vs-sub 아님 |
| `cursor-sync` | tokscale CLI HTTP CSV | BRIEF 로컬만 |
| `export` csv/json | tokscale cursor CSV, 일반 | 있으면 나중에 |
| `mcp` | tracker MCP, tokscale `mcp.rs` | BRIEF 백로그 |
| `submit` / leaderboard / wrapped | tokscale | BRIEF 하지 않는 것 |
| Fast / 200k 티어 / 1h cache | ccusage cost.rs | A8 |
| KRW / webhook / userId | tracker | 무관 |

---

## 5. 구현 언어 추천 (결정 ≠ 이 문서)

**1안: Rust** (신규 바이너리. ccusage/tokscale crate 의존 금지).

근거:

1. 포트 스펙이 Rust 모듈이다 (`01` `adapters/{claude,codex,opencode}`, `cost.rs`). 필드·엣지를 같은 언어로 옮기는 게 치트시트와 1:1.
2. BRIEF 성공 기준 “터미널에서 바로 도는 작은 도구” — 런타임 없는 단일 바이너리. OpenCode는 SQLite라 rusqlite 하나면 끝.
3. TS 본문은 ccusage가 런처만 남겼고 (`01` §1), tracker TS는 아키텍처가 반대라 (`03` §4) 언어 이점이 없다.

탈락:

| 후보 | 탈락 이유 |
| --- | --- |
| TypeScript | 쓸 만한 TS 파서 없음. Node 런타임. tracker를 뼈대로 쓰면 wrap/MCP가 남음 (`03` §4) |
| Swift | AIUsage뿐이고 앱/프록시 DROP (`02` §4) |
| Python | 재료 파서 없음. stdlib로 프로토타입은 빠르나 배포·픽스처 재현에서 Rust만 못함 |
| Go | 재료 0. 단일 바이너리 이점은 Rust가 이미 줌 |

총괄이 Q3에서 확정. 이 문서의 `adapters/` 이름은 언어 중립.

---

## 6. 1차 DEV — 3 티켓 (구현하지 말 것)

의존: DEV-1 → (DEV-2 ∥ 가격 테스트) → DEV-3. 코드·스캐폴드 이 웨이브에서 금지.

### DEV-1 — `pricing` + `subscription` + bin 뼈대

- 수동 단가 JSON/TOML (사용자가 쓰는 모델만: opus/sonnet/terra 등).
- `api$` 4항, A5–A8 고정. 픽스처 단위 테스트 (숫자 고정).
- 구독 config: 표 3.2 + `accounts` + `include_in_total`(Grok).
- `slice$` / `delta$` (A1 캘린더를 기본, 분모 상수로 갈아끼울 자리).
- 어댑터 없음. `today`는 가짜 tokens로 vs-sub 한 줄이 나오면 통과.

완료: `pricing::cost` · `subscription::delta` 테스트 그린 + 빈 CLI 헬프.

### DEV-2 — 로컬 어댑터 3 + Cursor stub

- `claude-code`: `01` 경로 (`~/.config/claude/projects/**/*.jsonl` + `~/.claude/projects/**/*.jsonl`, `CLAUDE_CONFIG_DIR`). 필드 `01` §2. sidechain/advisor는 과대계상 방지 최소만.
- `codex`: `~/.codex/sessions` + `archived_sessions`, `last_token_usage` 우선. cache⊂input.
- `opencode`: `opencode.db` `message.data.tokens.*`. 없으면 경로 힌트.
- `cursor`: 항상 성공, 데이터 없으면 A4. `CURSOR_CSV` 또는 지정 경로 CSV만 선택 파싱 (`04` 컬럼).
- 파일 없음 ≠ process fail.

완료: 픽스처 JSONL/DB(ccusage 픽스처 형태를 **재작성**)로 모델별 in/out/cache가 나옴. vendor 파일 복사 금지 — 최소 fixture 신규.

### DEV-3 — CLI 표면 연결

- 명령: `today` · `daily` · `by-model` · `vs-sub`.
- 표: model / in / out / cacheR / cacheW / api$ / source.
- 합계 줄 + 소스별 vs-sub + 포트폴리오 (Grok 옵션).
- Cursor no-data 행이 “절약”으로 안 보이게.

완료: 픽스처 홈을 가리킨 한 커맨드가 BRIEF 출력 스케치와 같은 열을 냄.

비범위 (3티켓 공통): vendor 수정, 네트워크, 나머지 클라이언트, TUI, MCP.

---

## 7. NOT_CHECKED

- 이 머신 실경로 존재 (`~/.claude`, `~/.codex`, `opencode.db`, `~/.cursor`). 4 RE도 미실시.
- Cursor 네이티브 로컬 DB/로그 — 네 리포트 모두 없음. 별도 조사 없이 stub 유지.
- reasoning ⊂ output 여부 실세션 대조 (A5는 ccusage 문서 따름. tokscale과 충돌 미해소).
- `00_CLONE.md` · vendor 소스 · 테스트 실행 — 발주 금지.
- ccusage `pricing.rs` fuzzy/200k 본문, Codex `replay.rs` 전체 (`01` NOT_CHECKED).
- 일할 분모·Grok 합계·언어(Q3)·GitHub 포크(Q2) — 총괄/사용자. 가정만 제시.
- RE 리포트 채점·SHA와 vendor HEAD 재검증.
