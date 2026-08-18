# 03 — llm-token-tracker reverse

조사일: 2026-08-18
HEAD: `263ec2ff311f10315089c07e17e74677c44af7d7` (`vendor/llm-token-tracker`, shallow clone)
범위: `vendor/llm-token-tracker/`만. 다른 vendor 미열람. 미실행(npm/서버).

---

## 1. 레포 한 줄

TypeScript npm 라이브러리 + MCP 서버. **코딩 에이전트 로컬 세션을 읽지 않는다.** OpenAI / Anthropic / Gemini **SDK를 wrap**해 응답 `usage`를 기록하거나, MCP 툴로 토큰을 **수동 보고**받는다.

| | |
| --- | --- |
| 언어 | TypeScript (ES2022 / Node16), Node ≥20 |
| 버전 | 2.4.0 (`package.json:3`) |
| 라이브러리 엔트리 | `package.json:6` `main` → `dist/index.js` ← `src/index.ts` (`TokenTracker` re-export) |
| CLI/MCP 엔트리 | `package.json:7-9` `bin.llm-token-tracker` → `./dist/mcp-server.js` ← `src/mcp-server.ts:1` (`#!/usr/bin/env node`) |
| 라이선스 파일 | `vendor/llm-token-tracker/LICENSE` (MIT, Copyright 2025 wn01011) |
| 크기 | src 9파일 / 2168줄 TS. clone 508K (`00_CLONE.md`) |

호출 경로 두 개:

1. **라이브러리 미들웨어** — `TokenTracker.wrap(client)` (`src/tracker.ts:52-68`)가 생성자 이름에 `openai` / `anthropic|claude` / `gemini|google`가 있으면 각각 `providers/*.ts` 프록시로 바꾼다. 응답의 `usage`를 `endTracking`에 넣는다.
2. **MCP 서버** — stdio (`src/mcp-server.ts:409-412`). 툴 `track_usage`가 `input_tokens`/`output_tokens`를 **호출자가 넘긴 숫자**로 기록한다 (`src/mcp-server.ts:178-188`). 에이전트 세션 파일을 열지 않는다.

자체 저장은 홈의 `~/.llm-token-tracker/sessions.json` (`src/storage.ts:24-33`). 에이전트 JSONL이 아니다.

---

## 2. 소스 4열 표 (CC / Codex / OpenCode / Cursor)

`src/` 전파일 + README + examples + `.claude/learning.txt`에서 `claude code`, `codex`, `opencode`, `cursor`, `jsonl`, `~/.claude`, `session file` 검색: **매치 0**.
`providers/`는 `openai.ts` / `anthropic.ts` / `gemini.ts` 셋뿐. MCP `provider` enum은 `openai | anthropic | gemini` (`src/mcp-server.ts:56-58`).

| 소스 | STATUS | 로컬 경로(글로브) | 파서 path:line | 토큰 필드명 | 날짜 필드 |
| --- | --- | --- | --- | --- | --- |
| Claude Code | **not_found** | 없음. `~/.claude/**` 미참조. Claude Desktop MCP 설정 경로만 README에 등장 (`~/Library/Application Support/Claude/claude_desktop_config.json`) — CC 세션 리더 아님 | 없음 | 없음 | 없음 |
| Codex | **not_found** | 없음 | 없음 | 없음 | 없음 |
| OpenCode | **not_found** | 없음 | 없음 | 없음 | 없음 |
| Cursor | **not_found** | 없음 | 없음 | 없음 | 없음 |

이 레포가 **자체로** 쓰는 토큰/날짜 (API 래핑·수동 기록 전용 — 4소스와 무관):

| 계층 | in | out | cache read | cache write | reasoning | 날짜 |
| --- | --- | --- | --- | --- | --- | --- |
| 정규 모델 `TokenUsage` | `inputTokens?` `src/index.ts:9` | `outputTokens?` `src/index.ts:10` | **필드 없음** | **필드 없음** | **필드 없음** | `timestamp: Date` `src/index.ts:16` — 기록 시각 `new Date()` (`src/tracker.ts:121`). 세션 파일의 사용일 아님 |
| OpenAI wrap | `response.usage.prompt_tokens` `src/providers/openai.ts:81` | `completion_tokens` `:82` | 없음 (`cached_tokens` 미읽음) | 없음 | 없음 | 응답에 `_tokenUsage.timestamp` ISO (`openai.ts:95`) |
| Anthropic wrap | `response.usage.input_tokens` `src/providers/anthropic.ts:59` | `output_tokens` `:60` | 없음 (`cache_read_input_tokens` 등 미읽음) | 없음 | 없음 | 동일 (`anthropic.ts:73`) |
| Gemini wrap | `usageMetadata.promptTokenCount` `src/providers/gemini.ts:109` | `candidatesTokenCount` `:110` | 없음 | 없음 | 없음 | 래퍼가 timestamp를 안 붙임. tracker가 `endTracking`에서 `new Date()` |
| MCP `track_usage` | 인자 `input_tokens` `src/mcp-server.ts:185` | `output_tokens` `:186` | 스키마에 없음 (`:65-72`) | 없음 | 없음 | tracker `timestamp` |
| 집계 `UserUsage` | 분리 안 함. `totalTokens`만 (`src/index.ts:32`) | 동일 | 없음 | 없음 | 없음 | `lastUsed: Date` (`src/index.ts:39`) |

`customPricing`은 `TrackerConfig`에만 있고 (`src/index.ts:27`) `src/`에서 **사용처 0**.
`tiktoken`은 `package.json:37` 의존이지만 `src/`에 import 0. 추정은 `text.length / 4` (`src/pricing.ts:286-299`).

---

## 3. 가격

### 단가 테이블

`src/pricing.ts:13-94` `PRICING` — provider 키 `openai` / `anthropic` / `gemini`. 단위 **USD / 1,000 tokens**. 주석 "2025 updated".

텍스트 모델 엔트리 형태:

```ts
'claude-sonnet-4.5-20250929': { input: 0.003, output: 0.015 }
```

OpenAI만 예외: DALL-E(장당), Whisper(분), TTS(글자) (`src/pricing.ts:43-55`, 분기 `:112-144`).

우리 BRIEF 스케치의 `claude-opus-4.6` / `gpt-5.6-terra` / cache 단가 **없음**. 최신 Claude는 `claude-opus-4.1-20250805`, `claude-sonnet-4.5-20250929`.

### 산식 (작다)

핵심 두 줄 (`src/pricing.ts:171-173`, Anthropic `:215-217`, Gemini `:263-264`):

```
inputCost  = (inputTokens  / 1000) * modelPricing.input
outputCost = (outputTokens / 1000) * modelPricing.output
return inputCost + outputCost
```

시그니처 `calculateCost(provider, model, inputTokens, outputTokens)` (`src/pricing.ts:99-104`). **cache/reasoning 인자 없음.**

모델명 정규화: `4.5` → `4-5` (`src/pricing.ts:7-10`). includes 매칭 후 키를 다시 점으로 되돌림 (`:203-211`). 미매칭 시 프로바이더 기본값(OpenAI `gpt-3.5-turbo`, Anthropic `claude-3-sonnet-20240229`, Gemini `gemini-1.5-flash`). 미지 프로바이더는 `(in+out)*0.001` (`:277-279`).

KRW: `costUSD * rate`. rate는 `~/.llm-token-tracker/exchange-rate.json` 또는 fallback **1380** (`src/tracker.ts:175-190`, `src/exchange-rate.ts:18`).

### cache / reasoning

- **코드: 미구현.** `calculateCost`가 in/out만 받는다.
- README:196 "Batch API offers 50% discount. Prompt caching can reduce costs by up to 90%." — **문서만. 코드 분기 없음.**
- o1/o3/o4는 출력 단가가 높을 뿐 (`src/pricing.ts:25-29`). reasoning 토큰 분리 과금 없음.

### 구독 개념

**없음.** 종량제 API 정가 × 토큰. 플랜/월정액/쿼터달러 타입 없음.

MCP `get_current_session`의 `total_budget` 기본값 **190000 토큰** (`src/mcp-server.ts:92-95, :207`)은 대화 토큰 예산 게이지이지 구독료가 아니다.

`.claude/learning.txt`는 이 패키지 기획 메모(SaaS 사용자 과금, Helicone 프록시 비교). CC 세션 리더가 아니다. 구현된 `getUserUsage`에 today/week/month 필터도 없다 (`src/tracker.ts:230-232`).

---

## 4. TAKE / DROP / SLIM

BRIEF 묶음: v1은 **로컬 파일 어댑터 + 단가×토큰 + 구독 대비**. "하지 않는 것"에 **프록시·미들웨어로 트래픽 가로채 계측**, 재료란에 **「API 미들웨어가 v1 주경로가 되는 것」 버릴 것**.

| 권고 | 대상 | BRIEF 이유 |
| --- | --- | --- |
| **DROP (뼈대)** | `TokenTracker.wrap`, `providers/*`, MCP 서버, `FileStorage`, 환율, 웹훅, `saveToDatabase` 스텁 | 아키텍처가 우리 스케치(`adapters/`가 로컬만 읽음)의 **반대**. 미들웨어가 v1 주경로가 되는 것을 BRIEF가 금지. 작은 TS라도 뼈대로 쓰면 wrap/MCP 경로가 남는다. |
| **DROP (테이블 통째)** | `PRICING` 객체 | 2025 스냅샷, cache/reasoning 단가 없음, BRIEF 예시 모델 없음. 포팅 가치 < 직접 작성. |
| **SLIM (아이디어만)** | 산식 `(in/1000)*inRate + (out/1000)*outRate` | 경량 참고. 우리 쪽은 cacheR/cacheW/reasoning 항을 **추가**해야 함. 코드를 복사할 필요는 없음 (2줄). |
| **백로그 (v1 아님)** | MCP (`src/mcp-server.ts`) | BRIEF: "MCP 아이디어(백로그)". v1 `today` CLI에 불필요. Claude Desktop 연동도 비범위. |
| **백로그** | KRW 환율, userId 과금, webhook, DALL-E/Whisper/TTS | 구독 대비 CLI와 무관. |

**먹이는 결정: 작은 TS를 뼈대로 쓰지 말 것. 산식만 볼 것. 레포 단위는 DROP에 가깝다.**

---

## 5. 라이선스 재사용

MIT (`LICENSE`). 고지 유지 시 복제·개변·재배포 가능. BRIEF가 업스트림 전체 벤더링을 금지하므로, 산식 아이디어만 가져와도 vendor 트리를 우리 배포에 넣지 않는다.

---

## 6. NOT_CHECKED

- `package-lock.json` 의존성 트리 (tiktoken이 lock에만 있고 src 미사용인 점은 `src/` grep으로 확인)
- `tsconfig.examples.json`, `.npmignore`
- 이 머신에 `~/.llm-token-tracker/`가 있는지는 확인하지 않음 (자체 저장소일 뿐, 4소스와 무관)
- npm install / `tsc` / MCP 실행 (발주 비범위)
- 다른 vendor (발주 금지)

---

## 부록 — 파일 역할 (예산 안)

| 파일 | 줄 | 역할 |
| --- | ---: | --- |
| `src/index.ts` | 47 | 공개 타입 + re-export |
| `src/tracker.ts` | 378 | wrap / 수동 세션 / 집계 / 저장 호출 |
| `src/pricing.ts` | 379 | `PRICING` + `calculateCost` |
| `src/mcp-server.ts` | 442 | bin, 6개 MCP 툴 |
| `src/storage.ts` | 153 | `~/.llm-token-tracker/sessions.json` |
| `src/exchange-rate.ts` | 178 | USD→KRW, 24h 파일 캐시 |
| `src/providers/openai.ts` | 260 | chat/embed/image/audio wrap |
| `src/providers/anthropic.ts` | 217 | messages/completions wrap |
| `src/providers/gemini.ts` | 114 | generateContent Proxy |
| `examples/gemini-example.js` | 116 | 수동 `endTracking` 예시 |
| `.claude/learning.txt` | — | 패키지 기획 메모 (미구현 SaaS/대시보드) |
