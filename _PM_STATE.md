# _PM_STATE — llm_cost_checker

> 상태가 바뀌면 이 문서를 먼저 고치고 작업한다.
> 재접속·세션 교체 시 대화를 믿지 말고 이 파일만 읽는다.

## 목표

매일 쓰는 코딩 에이전트(Claude Code, Codex, OpenCode, Cursor, Grok)의 **모델별 실제 토큰량**을 로컬에서 읽고, API 정가 환산액과 **구독 대비 본전**을 보여주는 가벼운 CLI `lcc`.

## 문서 지도

| 문서 | 역할 |
| --- | --- |
| `_PM_STATE.md` | 진입점 · Ledger · 현재 상태 |
| `_planning/BRIEF.md` | 제품 헌법 |
| `_planning/PLAN.md` | v1 웨이브 (W1–W5 **닫힘**) |
| `_planning/research/` | UX 리서치 원본 2안 |
| `_planning/RUBRIC.md` | 조사 웨이브 채점 |
| `_planning/orders/` · `reports/` | 발주서 · 회신 |
| `vendor/` | 업스트림 클론 (gitignore, 읽기 전용) |

충돌: BRIEF > 발주서 > 워커 산출물.

## 현재 상태

- **PLAN v1 끝** (W1–W5). 워커 탭 없음.
- 브랜치 `dev/w1-trust` **HEAD `b5c0835`**. main=`6b99bb7`.
- Orca Run `run_d9aecdbe1be2`.
- `cargo test --offline` **161 passed** (lib 117 + integ 44), 2026-08-18.
- 구현·조사 전부 **grok-4.6** (D14).
- 다른 워크트리 `design/w3-output`는 W3 설계 잔여. 본진과 섞지 않음.

### 되는 것 (`lcc`)

| 영역 | 기능 |
| --- | --- |
| 읽기 | Claude JSONL, Codex JSONL(포크 리플레이 제거), OpenCode DB, Grok `updates.jsonl` |
| Cursor | `--cursor-csv` / `CURSOR_CSV` / tokscale 캐시 CSV. 없으면 빈 칸. HTTP 없음 |
| 화면 | `daily` 날짜 행 · `weekly` 그 주 · `monthly` 그달+주별. 제조사/모델/구독 본전 바 |
| 진단 | `lcc doctor` + 헤더 `읽음 n` / `없음` |
| 정가 | `prices.toml`. 각주 `정가 = 가격표`. reasoning·stored cost 무시 |
| 필터 | `--since` `--until` `--last Nd` `--source`/`--vendor` `--timezone` `--breakdown` |
| 출력 | `--json` · `--compact` · 폭<100 열 드롭 · 파이프 플레인 · `--no-color` |
| 속도 | 파일 캐시. 실측 2회 38.27s → 1.55s |
| 영속 | 일별 장부. 원본 지워도 지난 날 합계 남음. 라이브가 같은 날을 이김 |
| 기타 | `--group-by workspace` (Claude slug) · `lcc blocks` (Claude 5h) · `--watch N` |

### 안 하는 것 (백로그)

세션 단위 리포트 · Kilo/Kiro 등 · 벤더 쿼터 API · 웹/프록시/리더보드 · Cursor 로그인 sync.

## 에이전트 명부

전부 grok-4.6. 탭 닫음.

| 역할 | effort | 상태 |
| --- | --- | --- |
| 총괄 | 이 탭 | 대기 (v1 닫힘) |
| clone · 4RE · synth · DEV-1 · UX 2안 | med/xhigh/high | PASS |
| W1–W5 | xhigh/high | PASS · reports `30`–`70` |

배정: D5+D14. 교차 하네스 금지.

## 운영 지식

- CLI: `/opt/homebrew/bin/orca`. 커스텀 effort = `terminal create --command` + `dispatch --inject`.
- 워커: `grok --model grok-4.6 --effort <medium\|high\|xhigh> --always-approve --no-subagents`
- 끝난 워커는 같은 턴에 `--tab` 닫기. 이 총괄 탭·다른 집 탭은 닫지 않음.
- repo `913e6343-ab72-4199-9bef-d1617c6e017e`. GitHub 포크 안 함.

## Ledger

### DECISIONS

| id | 결정 | 근거 | 증거 |
| --- | --- | --- | --- |
| D1 | 신규 경량 CLI. 업스트림 포크 본진 금지 | 경량 | BRIEF |
| D2 | `vendor/` 클론만. GitHub 포크 안 함 | DEV-1 | 이 파일 |
| D3 | v1 소스: Claude/Codex/OpenCode/Grok + Cursor CSV | 사용자 + W4-2 | BRIEF, `61_W4_2.md` |
| D4 | API 정가 환산 + 구독 대비 델타 | 종량제 아님 | BRIEF |
| D5 | 모델: grok-4.6 medium/high/xhigh | 사용자 오버라이드 | 사용자 |
| D6 | ccusage 3어댑터 슬림 재구현. crate 벤더 금지 | synth | `05_SYNTH.md` |
| D7 | tracker·AIUsage 앱/프록시 DROP. tokscale은 경로+Cursor CSV 컬럼 | synth + W4-2 | `05_SYNTH` · `61_W4_2` |
| D8 | api$ − sub$×\|D\|/days(M). 소스별 귀속 | 신규 | `05_SYNTH` §3 |
| D9 | 일할=캘린더. Grok $300은 합계. Cursor 무데이터 delta 없음. reasoning·stored cost·티어 제외 | synth | `05_SYNTH` §3.4 |
| D10 | Rust. bin=`lcc` | 사용자 | 이 파일 |
| D11 | Cursor = 로컬 CSV만. 쿠키/HTTP sync 없음 | 사용자 + W4-2 | BRIEF · `61_W4_2.md` |
| D12 | 업스트림 포크 안 함 | = D2 | 이 파일 |
| D13 | 세션 단위만 백로그 | 사용자 | PLAN |
| D14 | **Grok만.** 다른 하네스 발주 금지 | 쇼케이스 | 사용자 2026-08-18 |
| D15 | 일/주/월 화면은 period를 따름. **닫힘** | W5 | `70_W5.md` |
| D16 | 숫자 틀림·이중합산·잘린 달러는 출시 불가 | 쇼케이스 품질 | 사용자 2026-08-18 |

### OPEN

없음. Q1–Q5 해소.

### FACTS

| 주장 | 포인터 | 확신 | 검증 |
| --- | --- | --- | --- |
| HEAD `b5c0835` on `dev/w1-trust` | `git log -1` | high | 예 |
| tests 161 ok | `cargo test --offline` 2026-08-18 | high | 예 |
| 구독: CC $200×2→1(9/13), Codex $200, Cursor $200, OC $10, Grok $300. 합 $1110→$910 | 사용자 | high | 예 |
| 2026-08 lcc/ccusage 토큰 비 < 2. Codex ~1.000. Claude in 0.539 과소 | `30_W1_1.md` | high | 예 |
| 캐시 2회 38.27s→1.55s | `40_W2_1.md` | high | 예 |
| Cursor CSV 픽스처: in 1.5M · api $25.875. HTTP 0 | `61_W4_2.md` | high | 예 |

### UNKNOWNS

- Cursor 데스크톱 네이티브 로컬 토큰 스키마
- reasoning ⊂ output 실세션
- Claude advisor/sidechain을 켜면 ccusage 305k에 붙는지
- 실기기 Cursor 공식 export CSV (픽스처만 잠김)

## 다음 할 일

PLAN v1에 남은 티켓 없음.

선택 (사용자 지시 후):

1. 실사용 다듬기 — 캡션 `Cursor 경유분은 로컬 장부 없음` (CSV 있어도 문구 잔여)
2. 배포 — 바이너리/README/GitHub
3. 백로그 — 세션 리포트, 다른 어댑터 (BRIEF 밖)
