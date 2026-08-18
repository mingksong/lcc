# 02_AIUSAGE — vendor/AIUsage reverse

Date: 2026-08-18
Scope: `vendor/AIUsage` only. HEAD `1894ccb222de6196e51ac1db2954fa80e02fba5b`.
Budget: Models / Services / QuotaBackend providers. Views 스토리보드 스킵. 앱·프록시 미실행.

---

## 1. 레포

| | |
| --- | --- |
| 언어 | Swift 5 / SwiftUI macOS 앱 + SPM `QuotaBackend` (프록시·프로바이더 엔진) |
| 엔트리 | `vendor/AIUsage/AIUsage/AIUsageApp.swift` · `vendor/AIUsage/QuotaBackend/Sources/QuotaServer/` |
| 레지스트리 | `QuotaBackend/.../Engine/ProviderRegistry.swift:8-21` — `claude`, `codex`, `codex-cost`, `cursor`, `opencode` + 그 외 공식 쿼터 프로바이더 |
| 카탈로그 | `AIUsage/Models/AppState.swift:27-40` — `kind: .official`(구독 쿼터) vs `kind: .costTracking`(로컬 비용 장부) |
| 라이선스 | Apache-2.0 · `vendor/AIUsage/LICENSE` · Copyright 2026 AIUsage contributors |
| 정본 문서 | `vendor/AIUsage/docs/USAGE_AND_BILLING.md` (코드와 일치) |

한 줄: **구독 잔량은 계정 API, 토큰/비용은 AIUsage 프록시 아카이브(+Codex JSONL / OpenCode SQLite).** Claude 공식 구독 미터는 없다.

---

## 2. 소스 4열 (CC / Codex / OpenCode / Cursor)

| 소스 | STATUS | 무엇을 채우나 | 로컬 경로 (글로브) | 파서 path:line | 토큰 필드 | 날짜 키 |
| --- | --- | --- | --- | --- | --- | --- |
| **Claude Code** | **found** (프록시 장부만). 공식 구독 쿼터 **not_found**. JSONL 스캔 **not_found** (폐기) | `kind: .costTracking`. 토큰+동결 비용. 5h/주간 쿼터 창 없음 | `~/.config/aiusage/usage-archive/proxy-usage-claude-v1.json` | `ClaudeProvider.swift:28-35` `fetchUsage` → `ClaudeProvider+ProxyArchive.swift:35-47` | 아카이브: `inputTokens`, `outputTokens`, `cacheReadTokens`, `cacheCreateTokens`, `costUSD` (`+ProxyArchive.swift:16-20`). 합 = 네 필드 가산 (`:53`) | `days["yyyy-MM-dd"]` 로컬 TZ (`ClaudeProvider+DateUtils.swift:69` 패턴, Codex와 동일 `yyyy-MM-dd`) |
| **Codex 구독** | **found** (계정 API) | `kind: .official`. 잔여% 창. 토큰 장부 아님 | 자격: `~/.codex/auth.json` (또는 가져온 auth). 쿠키/세션 JSONL 아님 | `CodexProvider.swift:34-36` `fetchUsage` → `512-521` `https://chatgpt.com/backend-api/wham/usage` → `586-619` `parseResponse` | 토큰 없음. `rate_limit.primary_window.used_percent` / `secondary_window` / `code_review_rate_limit` (`:594-616`). 플랜: API `plan_type` 또는 JWT `chatgpt_plan_type` | 창 `reset_at` unix → ISO8601 (`:634-636`). 일별 토큰 키 없음 |
| **Codex 토큰** | **found** (이중 트랙) | `id: "codex-cost"`. Proxy 비용 + Non-Proxy 토큰 | Proxy: `~/.config/aiusage/usage-archive/proxy-usage-codex-v1.json`. Non-Proxy: `$CODEX_HOME` 또는 `~/.codex/sessions/**/*.jsonl` + `archived_sessions/**/*.jsonl`. 동결: `.../codex-non-proxy-usage-v2.json` (구 `codex-subscription-usage-v*.json` 마이그레이션) | Discovery `CodexCostProvider+Discovery.swift:6-12`. 본문 `CodexCostProvider.swift:53-84`. JSONL `+FileParsing.swift:98-109`. Proxy `+ProxyArchive.swift:33-39`. 비프록시 아카이브 `CodexNonProxyUsageArchiveStore.swift:14-16` | JSONL: `input_tokens`, `output_tokens`, `cached_input_tokens` 또는 `cache_read_input_tokens` (`+FileParsing.swift:295-303`). **cache ⊂ input**: `cached = min(delta.cached, delta.input)`, `inputTokens = input - cached` (`:99-107`). 비용 0. Proxy 아카이브: Claude와 동일 4필드 + `costUSD`. `model_provider == "aiusage-proxy"` JSONL 행은 버림 (`+Pricing.swift:57-63`) | `dayKey` = `yyyy-MM-dd` 로컬 TZ (`CodexCostProvider+DateUtils.swift:93-95`). 파일명 `YYYY-MM-DD` 또는 `sessions/YYYY/MM/DD/*.jsonl` |
| **OpenCode** | **found** (로컬 DB + 프록시 아카이브). 구독 쿼터 **not_found** | `kind: .costTracking`. 토큰+동결 비용. 윈도우 없음 | DB: `$XDG_DATA_HOME/opencode/opencode.db` → `~/.local/share/opencode/opencode.db` → `~/Library/Application Support/opencode/opencode.db`. Proxy: `~/.config/aiusage/usage-archive/proxy-usage-opencode-v1.json`. 동결: `OpenCodeUsageArchiveStore` | Discovery `OpenCodeCostProvider+Discovery.swift:16-29`. SQL `+Database.swift:31` `SELECT session_id, time_created, data FROM message`. 파서 `+Parsing.swift:47-75`. Proxy `+ProxyArchive.swift:37-39` | `tokens.input`, `tokens.output`, `tokens.cache.read`, `tokens.cache.write`, `cost` (`+Parsing.swift:14-34,57-62`). **reasoning = output 부분집합, 합에 안 넣음** (`+Parsing.swift:5`). `providerID == "aiusage"`(글로벌 프록시) DB 행 제외 (`:52-55`). OAuth 구독 `cost` 항 0 = 미가격이 아님 (`:7`, Normalizer `:81`) | `time_created` epoch ms → `yyyy-MM-dd` (`+Parsing.swift:65-67`) |
| **Cursor** | **found** (계정 API만). 로컬 토큰 파일 **not_found** | `kind: .official`. 멤버십 잔여% + included/on-demand USD | 자격만: Chromium Cookie DB (`~/Library/Application Support/{Chrome,Edge,Brave,Cursor}/.../Cookies`) 또는 `CURSOR_COOKIE_HEADER` / 저장된 쿠키. **토큰 JSONL/DB 없음** | `CursorProvider.swift:15-17` `https://cursor.com/api/usage-summary`, `/api/auth/me`, `/api/usage?user=`. `fetchWithCookie` `:93-110`. `parseResponse` `:330-394` | 토큰 없음. `individualUsage.plan.used/limit`(센트→USD `/100`, `:423`), `autoPercentUsed`, `apiPercentUsed`, `totalPercentUsed`, on-demand `used`. 레거시 `gpt-4.numRequests` | `billingCycleEnd` (`:331,387`). 일별 토큰 키 없음 |

프록시가 유일한 Claude 계측이다. BRIEF v1(로컬 파일만, 프록시 없음)에서 **Claude Code 어댑터를 이 레포로 채울 수 없다 → DROP**.

---

## 3. 가격 · 구독

### 3.1 단가 테이블

**하드코딩 모델 단가표 없음.** 프록시 비용은 노드에 사용자가 넣은 $/1M.

공식:

```
(input * in + output * out + cacheCreate * cacheW + cacheRead * cacheR) / 1_000_000
```

`vendor/AIUsage/AIUsage/Models/ProxyConfiguration.swift:155-161` (`ModelPricing.costForTokens`). `input`은 비캐시만. CNY는 `AppSettings.cnyPerUSD`(기본 7)로 USD 환산 (`:139-153`).

요청 시점에 `estimatedCostUSD`로 동결. 이후 통계는 합산만 (`USAGE_AND_BILLING.md:7`, `ProxyUsageArchive.swift:7-8`). 개가는 과거를 고치지 않음.

OpenCode 직행: `opencode.db`의 `cost`를 그대로 씀 (models.dev가 OpenCode가 얼린 값). 재계산 없음 (`OpenCodeCostProvider+Parsing.swift:7,62`).

Codex 비프록시 JSONL: **비용 항상 0** (`CodexCostProvider+Tracks.swift:26`, `USAGE_AND_BILLING.md:66`).

`CodexCostProvider+Pricing.swift:7-28`의 `knownModels`는 **날짜 접미사 정규화용 이름 집합**이지 단가표가 아니다.

### 3.2 cache / reasoning

| 경로 | 처리 |
| --- | --- |
| Claude/Anthropic 프록시 | `input` / `cache_read_input_tokens` / `cache_creation_input_tokens` 독립. double-count 없음 (`USAGE_AND_BILLING.md:31`) |
| Codex/OpenAI 프록시 | `input_tokens_details.cached_tokens ⊂ input_tokens`. `input = rawInput - cached` (`CodexProxyService.swift:203-211`) |
| Codex JSONL | 동일 부분집합 정규화 (`+FileParsing.swift:99-107`) |
| OpenCode db | `tokens.input`이 이미 비캐시. `reasoning`은 output 부분집합, 합·과금에 미사용 (`+Parsing.swift:5-6`) |

### 3.3 구독 플랜 표 (코드에 있는 것)

**월정액·포함량 숫자는 코드에 없다.** 있는 것은 **표시 이름 맵**과 **API가 내려주는 잔량**이다.

#### Codex 표시명 — `CodexProvider.swift:780-792`

| raw (`plan_type` / JWT `chatgpt_plan_type`) | 표시 |
| --- | --- |
| `free` | Free |
| `go` | Go |
| `plus` | Plus |
| `pro` | Pro |
| `team`, `self_serve_business_usage_based`, `business` | Business |
| `enterprise_cbp_usage_based`, `enterprise`, `hc` | Enterprise |
| `education`, `edu` | Edu |
| 기타 | raw 그대로 |

워크스페이스: free/go/plus/pro → Personal, 그 외 Business/Enterprise/Edu (`:797-807`).  
CPA 쪽 복제 맵: `CLIProxyGatewayModels.swift:1353-1374` (`team`+codex → Business, `edu` → Education). **가격 없음.**

#### Cursor 표시명 — `CursorProvider.swift:406-414`

| raw `membershipType` | 표시 |
| --- | --- |
| `enterprise` | Enterprise |
| `pro` | Pro |
| `hobby` | Hobby |
| `team` | Team |
| 기타 (예: `ultra`) | `capitalized` → Ultra |

포함액/한도: API 센트 `individualUsage.plan.used/limit` → USD (`:337-338,389-390`). Ultra $200 같은 상수는 **없음**.

공통 뱃지(쿼터 카드용, 가격 없음): `UsageNormalizer.swift:544-560` — Ultra / Enterprise / Business / Team / Premium / Pro / Plus / Max / Free / Hobby / Local.

#### Claude 공식 플랜

프로바이더 없음. 카탈로그의 `claude`는 Gateway 장부뿐 (`AppState.swift:38`). `ScienceVirtualLogin.swift`의 `"subscription_type": "max"`는 가상 로그인 페이로드, 플랜표 아님.

#### OpenCode 플랜

구독 윈도우 없음. OAuth 사용분은 `cost == 0`으로만 표시 (`UsageNormalizer+OpenCode.swift:81`).

### 3.4 “구독 대비 얼마나 더 썼는가”

**재사용 산식 없음 (not_found).**

- 공식 카드: `remainingPercent = 100 - used_percent` (Codex 창, Cursor plan %).
- 로컬 카드: today/week/month/overall `estimatedCostUsd` 합. 월정액 분모·델타·일할 없음.
- Cursor `includedPlan.usedUsd / limitUsd`는 **공식 포함 크레딧 소진**, API 정가 환산 − 구독료가 아님.

BRIEF의 `api-equivalent − today's slice of sub`는 이 레포에 없다. synth가 가정만 제시해야 한다.

---

## 4. TAKE / DROP / SLIM (BRIEF에 묶음)

BRIEF: CLI, 로컬 파일, 토큰×단가, 사용자 선언 구독 대비. 웹/Swift/리더보드/프록시/종량제 주경로 금지.

| 권고 | 대상 | 이유 |
| --- | --- | --- |
| **DROP** | `subscription/`을 AIUsage 쿼터 엔진으로 본뜨기 | Codex/Cursor는 쿠키·OAuth·공식 API. BRIEF가 금지한 계정 관리·네트워크 계측. Claude 공식 쿼터는 여기 없음 |
| **DROP** | QuotaServer / GlobalProxy / CPA / SwiftUI / 메뉴바 | BRIEF “하지 않는 것”. Claude 토큰의 **유일한** 소스라 v1 CC 어댑터에도 못 씀 |
| **DROP** | Cursor를 이 레포에서 토큰 어댑터로 쓰기 | 로컬 토큰 파일 없음. 남는 것은 membership % |
| **SLIM** | 플랜 **이름** 맵만 | ~15줄 switch. 월정액 없음. 우리 정본은 BRIEF 표(Claude $200×N, Codex $200, Cursor Ultra $200, OpenCode Go $10)가 이미 있음 → **훔칠 가격이 없음** |
| **TAKE (아이디어)** | `costForTokens` 4필드 공식 | `ProxyConfiguration.swift:157-161`. 구현은 10줄이면 됨. Swift 포트 불필요 |
| **TAKE (아이디어)** | Codex JSONL 필드·cache⊂input | `+FileParsing.swift:99-107`. 경로 `~/.codex/sessions/**/*.jsonl`. 실제 파서는 tokscale/ccusage와 교차 확인 (본 워커는 다른 vendor 안 봄) |
| **TAKE (아이디어)** | OpenCode `opencode.db` | `message.data.tokens.*` + 동결 `cost`. v1 로컬 어댑터에 맞음 |
| **TAKE (개념만)** | official-quota vs local-ledger 분리 | `ProviderCategory.quota` vs `local-cost` (`ProviderSummary.swift:9-12`). 우리 CLI는 ledger + 사용자 config 구독만 |
| **DROP** | 프록시 아카이브 JSON 포맷을 진실원으로 | `~/.config/aiusage/...`는 **이 앱을 돌릴 때만** 생긴다 |

**먹이는 결정 (권고):**

1. `subscription/` — **본뜨지 말 것.** 사용자 config(플랜 이름 + 월정액) + 환산액 델타. 라이브 잔여%  entripoints 복제 금지.
2. 플랜 표 — **가격 표는 훔칠 게 없다.** 이름 맵은 선택(낮음).
3. 구독 대비 산식 — **이 레포에서 가져오지 말 것.** 없음.
4. Swift/프록시를 버려도 남는 것: 토큰 4필드, cache 정규화, 일 키 `yyyy-MM-dd`, “동결 단가 vs 공식 미터는 다른 물건” 구분.

---

## 5. 라이선스 재사용

Apache-2.0 (`vendor/AIUsage/LICENSE`). 아이디어·짧은 공식 재구현은 가능. QuotaBackend/앱을 벤더링·재배포하면 NOTICE 의무 + BRIEF “업스트림 전체 벤더링 금지”에 걸림. **포트하지 말고 필드명만 참고.**

---

## 6. NOT_CHECKED

- `QuotaHTTPServer+{Claude,Codex,OpenCode}Proxy.swift` 요청 루프 (캐시 정규화는 `CodexProxyService.swift:203-211`만 확인).
- Call Analytics (`QuotaBackend/.../CallAnalytics/*`) — 로컬 세션에서 MCP/스킬 카운트. 구독/비용 아님.
- Views / 대부분 ViewModels (카탈로그는 `AppState.swift`만).
- ProviderAuth 로그인 플로우 본문 (Cursor 쿠키 경로는 `CursorProvider.swift`로 충분).
- `OpenCodeNodeStatsFetcher.swift`, Claude Desktop / Science 부가 경로.
- 이 머신에 `~/.codex/sessions` · `opencode.db` · `~/.config/aiusage/`가 실제로 있는지는 확인하지 않음 (발주: 선택).
- 다른 vendor (`ccusage`, `tokscale`, `llm-token-tracker`).
- 앱 실행, Xcode 빌드, 프록시 기동.

파일 오픈 수: 발주 예산 40 이하. 우선순위 Models / QuotaBackend Providers / USAGE_AND_BILLING / LICENSE.
