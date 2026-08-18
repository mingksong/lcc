# _PM_STATE — llm_cost_checker

> 상태가 바뀌면 이 문서를 먼저 고치고 작업한다.
> 재접속·세션 교체 시 대화를 믿지 말고 이 파일만 읽는다.

## 목표

매일 쓰는 코딩 에이전트(Claude Code, Codex, OpenCode, Cursor)의 **모델별 실제 토큰량**을 로컬에서 읽고, API 정가 기준 **예상 금액**과 **구독제 대비 초과/절약**을 보여주는 **가벼운 CLI**.

한 문장: 구독 사용자용 경량 토큰·비용 장부.

## 문서 지도

| 문서 | 역할 |
| --- | --- |
| `_PM_STATE.md` | 진입점 · Ledger · 현재 상태 |
| `_planning/BRIEF.md` | 제품 헌법 (무엇을 만들지) |
| `_planning/PLAN.md` | 다음 개발 웨이브 (세션 단위 제외 UX 전부) |
| `_planning/research/` | UX 리서치 원본 2안 (합치지 않음) |
| `_planning/RUBRIC.md` | 웨이브 채점기준 |
| `_planning/orders/` | 발주서 정본 |
| `vendor/` | 업스트림 클론 (읽기 전용, gitignore) |

폐기된 문서: 없음.

충돌 시 우선순위: BRIEF > 발주서 > 워커 산출물.

## 현재 상태

- Orca Run `run_d9aecdbe1be2` (이 탭이 coordinator).
- 브랜치 `dev/w1-trust` @ `e8d0ff8`. main=`6b99bb7`.
- 웨이브 0 clone **PASS**. 4RE **PASS**. synth **PASS**. DEV-1 **PASS**. UX 2안 **PASS**.
- `e8d0ff8`가 W1-2 `lcc doctor` + W1-3 정가 출처를 착륙.
- W1-1 **PASS** (`task_bcda29e4fd2a`, 워커 탭 닫음). 리포트 `_planning/reports/30_W1_1.md`. `cargo test` 44 ok.
- 2026-08 비(lcc/ccu): Claude in 0.539 / cacheR 0.949. Codex 0.99985 / 0.99990. OpenCode 0.9995 / 0.9993. Grok 1.000 / 1.000. 전부 < 2.
- Codex 픽스: 포크 세션이 부모 `token_count` 접두어를 다시 써서 픽스 전 3.59×. `stitch_replay`로 ~1.000.
- Claude 입력 과소는 sidechain/advisor 미전개. 과대 아님. W2는 이 숫자를 고정한다.
- 다른 워크트리 `design/w3-output` 는 W3 설계용. 만지지 않음.
- W2-1·W2-2 **PASS** (`task_2cf36c44166a`, 탭 닫음). `40_W2_1.md`. 실측 38.27s → 1.55s (재사용 3599). `cargo test` 51 ok.
- W2-3 `--json` 침묵은 W3-3과 같이.
- W3-1·W3-2 **PASS** (`task_3d44d60674e5`, 탭 닫음). `50_W3_1.md`. 기본 픽스처 stdout 바이트 동일. `cargo test` 57 ok.
- W3-3·W2-3 **PASS** (`task_6792d54ccf5c`, 탭 닫음). `51_W3_3.md`. `--json` 한 객체, stdout 무음. `cargo test` 62 ok.
- W3-4 **PASS** (`task_8c72808578f2`, 탭 닫음). `52_W3_4.md`. `--timezone Asia/Seoul` 제목+JSON. UTC 23:30→서울 다음날. parser v2. `cargo test` 72 ok.
- worker_done body는 서사였으나 리포트에 NOT_CHECKED 있음. 재발주 안 함.
- W3-5 **PASS** (`task_b64e54f263f7`, 탭 닫음). `53_W3_5.md`. 기본 화면 불변. `--breakdown`만 `└─`. 테스트 82 ok.
- W3-6·W3-7 **PASS** (`task_911c27f22fb6`, 탭 닫음). `54_W3_6.md`. `--compact`/폭<100 열 드롭. 비tty 플레인. 테스트 97 ok. **W3 닫힘.**
- W4-1 **PASS** (`task_4abb901aacde`, 탭 닫음). `60_W4_1.md`. 삭제된 날 유지, 남은 날은 라이브. 이중합산 테스트 잠금. 테스트 101 ok.
- W4-2 **PASS** (`task_588168e1a250`, 탭 닫음). `61_W4_2.md`. CSV 있으면 Cursor 1.5M/25.875$, 없으면 빈 칸. HTTP 0. Cost 컬럼 무시. 테스트 110 ok.
- W4-3 **PASS** (`task_84bd6706e92d`, 탭 닫음). `62_W4_3.md`. `--group-by workspace`. 슬러그 없으면 그 소스만 스킵. 기본 화면 불변. 테스트 123 ok.
- W4-4 **PASS** (`task_7bfc9bbe18d2`, 탭 닫음). `63_W4_4.md`. 픽스처 2창. `--watch` 거절. 테스트 137 ok.
- W4-5 **PASS** (`task_7c5b7f773ca5`, 탭 닫음). `64_W4_5.md`. `--watch N`≥1. 기본 한 번. `--json --watch` exit 2. 테스트 145 ok.
- W4-6 **PASS** (`task_02d3db3485b0`, 탭 닫음). `65_W4_6.md`. 로컬 바. Cursor 무데이터는 바 없음. 테스트 151 ok.
- **W1–W4 닫힘.** 사용자 2026-08-18 `계속진행` → W5 착수.
- W5 **PASS** (`task_21887bc0f2ec`, 탭 닫음). `70_W5.md`. daily 주 칸 없음, weekly 그달 4~5주 없음, monthly만 주별. 테스트 161 ok. **D15 닫힘. PLAN v1 끝.**

## 에이전트 명부

| 역할 | harness | 모델 | 상태 |
| --- | --- | --- | --- |
| 총괄 | grok | grok-4.6 (이 탭) | 진행 중 |
| clone | grok medium | PASS · 탭 닫음 |
| RE-ccusage | grok xhigh | PASS · `01_CCUSAGE.md` |
| RE-AIUsage | grok xhigh | PASS · `02_AIUSAGE.md` |
| RE-tracker | grok xhigh | PASS · `03_LLM_TOKEN_TRACKER.md` |
| RE-tokscale | grok xhigh | PASS · `04_TOKSCALE.md` |
| synth | grok high | PASS · `05_SYNTH.md` |
| W1-trust (로컬) | grok | PASS 코드 · `e8d0ff8` (W1-2/W1-3) |
| W1-1 | grok xhigh | PASS · `30_W1_1.md` · 탭 닫음 |
| W2-1 | grok high | PASS · `40_W2_1.md` · 탭 닫음 |
| W3-1 | grok high | PASS · `50_W3_1.md` · 탭 닫음 |
| W3-3 | grok high | PASS · `51_W3_3.md` · 탭 닫음 |
| W3-4 | grok high | PASS · `52_W3_4.md` · 탭 닫음 |
| W3-5 | grok high | PASS · `53_W3_5.md` · 탭 닫음 |
| W3-6 | grok high | PASS · `54_W3_6.md` · 탭 닫음 |
| W4-1 | grok high | PASS · `60_W4_1.md` · 탭 닫음 |
| W4-2 | grok high | PASS · `61_W4_2.md` · 탭 닫음 |
| W4-3 | grok high | PASS · `62_W4_3.md` · 탭 닫음 |
| W4-4 | grok high | PASS · `63_W4_4.md` · 탭 닫음 |
| W4-5 | grok high | PASS · `64_W4_5.md` · 탭 닫음 |
| W4-6 | grok high | PASS · `65_W4_6.md` · 탭 닫음 |
| W5 | grok high | PASS · `70_W5.md` · 탭 닫음 |

배정 근거: D5+D14. 단순=medium, 고차원=high, 코드분석/RE=xhigh. 전부 grok-4.6.
DEFAULT-ASSIGNMENT의 교차 하네스·“grok 자식 금지”는 이 레포에서 **적용하지 않음**.

## 운영 지식

- Orca CLI: `/opt/homebrew/bin/orca` (skills get 로 가이드).
- 커스텀 effort는 `worker-start --agent grok`로 못 박음 → `terminal create --command` + `dispatch --inject`.
- 워커 커맨드: `grok --model grok-4.6 --effort <medium|high|xhigh> --always-approve --no-subagents`
- 끝난 워커 탭은 같은 턴에 `orca terminal close --terminal <h> --tab --json`.
- 이 폴더는 Orca repo `913e6343-ab72-4199-9bef-d1617c6e017e`, worktree current.
- gh: `mingksong` 로그인됨. GitHub 포크는 아직 안 함 (클론만).
- 다른 집 탭(HouseHunter, mullet 등)을 닫지 말 것.

## Ledger

### DECISIONS

| id | 결정 | 근거 | 증거 |
| --- | --- | --- | --- |
| D1 | 제품은 신규 경량 CLI. 업스트림 하나를 포크해 본진으로 쓰지 않음 | 사용자는 “필요한 기능만 붙인 경량”을 원함. 4레포는 재료 | BRIEF |
| D2 | 분석용으로 `vendor/`에 클론. GitHub 포크 안 함 | 추출이 목적. 사용자 DEV-1 선택으로 확정 | 이 파일 |
| D3 | v1 소스: Claude Code, Codex, OpenCode, Grok. Cursor는 CSV 전 빈 칸 | 사용자 + 이후 Grok 구현 | BRIEF |
| D4 | 과금 모델: API 정가 환산 + 구독 대비 델타 | 사용자는 종량제가 아님 | BRIEF |
| D5 | 모델 배정: grok-4.6 medium/high/xhigh | 사용자 명시 오버라이드 | 사용자 메시지 |
| D14 | 이 제품은 **Grok만**으로 만든다. 총괄·조사·DEV·검수 전부 grok-4.6. Codex/Claude/Cursor/sol/opus/flash 발주 금지 | 사용자 2026-08-18: Opus·Sol보다 못하다는 말에 대해 Grok 기술만으로 전세계에 보여 주려 함 | 이 대화 |
| D6 | 본진은 ccusage 3어댑터 슬림 재구현. crate 벤더 금지 | 4 RE + synth | `_planning/reports/05_SYNTH.md` §1 |
| D7 | tracker·AIUsage 앱/프록시 DROP. tokscale는 경로 치트시트만 | 4소스 로컬 리더가 ccusage에 있음. Cursor만 공백 | 05_SYNTH §1–2 |
| D8 | 구독 산식: api$(토큰×수동단가) − sub$×\|D\|/days(M). 소스별 귀속 | 네 레포 모두 vs-sub 없음. 신규 | 05_SYNTH §3, 사용자 구독표 |
| D9 | 일할=캘린더(A1). Grok $300은 포트폴리오 합계만(A3). Cursor 무데이터는 delta 계산 안 함(A4). reasoning 과금 제외(A5). stored cost 무시(A6). 티어 생략(A8) | synth 권고 채택 | 05_SYNTH §3.4 |
| D10 | 구현 언어 Rust. 바이너리 가칭 `lcc` | 사용자 확정 | 이 파일 |
| D11 | Cursor v1 = tokscale식 API→CSV sync. 로컬-only의 유일한 예외 | 사용자 확정 | BRIEF |
| D12 | 업스트림 GitHub 포크 안 함 | 사용자 DEV-1 선택 | 이 파일 |
| D13 | 세션 단위만 백로그. 리서치 UX 나머지 전부 PLAN 승격 | 사용자 2026-08-18 | PLAN.md |
| D15 | 일/주/월 **화면이 기간과 어긋남**은 W5에서 닫음. daily=일, weekly=그 주, monthly=주 칸 | 사용자 2026-08-18 → ORDER 70 | `_planning/reports/70_W5.md` |
| D16 | 이 CLI는 Grok 쇼케이스. 숫자 틀림·이중합산·잘린 달러는 출시 불가. 겉만 번지르르하면 안 됨 | 사용자 2026-08-18: 잘 되면 Grok·xAI 홍보 | 이 대화 |

### OPEN

| id | 질문 | 담당 | 상태 |
| --- | --- | --- | --- |
| Q1 | Claude / Codex / Cursor / OpenCode 각각 무슨 구독·월 얼마? | 사용자 | 해소 — FACTS 참고 |
| Q2 | GitHub 포크 | 사용자 | 해소 — 안 함 (DEV-1 선택, 포크 옵션 거절) |
| Q3 | CLI 구현 언어 | 사용자 | 해소 — Rust |
| Q4 | Cursor v1 | 사용자 | 해소 — API sync까지 v1 (로컬-only 예외) |
| Q5 | DEV-1 착수 | 사용자 | 해소 — 바로 |

### FACTS

| 주장 | 포인터 | 확신 | 검증 |
| --- | --- | --- | --- |
| ccusage: Rust, 17984★, 16MB, “npx ccusage” | `gh repo view ccusage/ccusage` | high | 예 |
| AIUsage: Swift, 502★, 구독/쿼터/프록시 대시보드 | `gh repo view sylearn/AIUsage` | high | 예 |
| llm-token-tracker: TS, 4★, 209KB, OpenAI/Claude API+MCP | `gh repo view wn01011/llm-token-tracker` | high | 예 |
| tokscale: Rust, 5019★, 98MB, claude/codex/cursor/opencode 포함 | `gh repo view junhoyeo/tokscale` | high | 예 |
| “aiserve”가 어느 패키지인지는 미확인 | — | low | 추측 |
| Claude Code 구독 $200 × 2계정, 2026-09-13부터 1계정 | 사용자 답 2026-08-18 | high | 예 |
| Codex 구독 $200 | 사용자 답 2026-08-18 | high | 예 |
| Cursor Ultra $200 | 사용자 답 2026-08-18 | high | 예 |
| OpenCode Go $10 | 사용자 답 2026-08-18 | high | 예 |
| Grok Superheavy $300 (v1 어댑터 밖, 본인 사용) | 사용자 답 2026-08-18 | high | 예 |
| 월 구독 합계 현재 $1110, 9/13 이후 $910 (200+300+200+200+10) | CALC from 위 | high | 예 |
| `lcc doctor` 2026-08-18: Anthropic 903파일, OpenAI 2530, OpenCode 1, xAI 162, Cursor 없음 | `cargo run -- doctor` | high | 예 |
| 2026-08 lcc/ccusage 토큰 비 < 2. Codex 픽스 후 ~1.000. Claude in 0.539는 과소 | `_planning/reports/30_W1_1.md` | high | 예 |
| 파일 캐시 2회: 38.27s→1.55s, 재사용 3599 | `_planning/reports/40_W2_1.md` | high | 예 |

### UNKNOWNS

- Cursor 네이티브 로컬 토큰 스키마 (4레포 모두 없음)
- reasoning ⊂ output 실세션 대조
- Claude advisor/sidechain을 켜면 입력이 ccusage 305k에 붙는지

## 다음 할 일

1. PLAN v1 기능 닫힘 (W1–W5 됨)
2. 커밋은 발주 밖 — 총괄 판단
