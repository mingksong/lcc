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
| `_planning/PLAN.md` | v1(W1–W5 닫힘) · W6 배포 |
| `_planning/research/` | UX 2안 · Cursor 조사 `cursor_usage_20260818/` |
| `_planning/RUBRIC.md` | 조사 웨이브 채점 |
| `_planning/orders/` · `reports/` | 발주서 · 회신 |
| `vendor/` | 업스트림 클론 (gitignore, 읽기 전용) |

충돌: BRIEF > 발주서 > 워커 산출물.

## 현재 상태

- **이 회차 닫힘.** `lcc init` 착륙 · `v0.2.0` Latest. 워커 탭 없음.
- origin `mingksong/lcc` · HEAD `2b1ceff` on `dev/w1-trust` = `main`. author `landor82@gmail.com`.
- 릴리스 https://github.com/mingksong/lcc/releases/tag/v0.2.0 · 자산 7개. 노트는 Release 본문. README 미기재 (D30).
- Cursor 조사 산출물 `_planning/research/cursor_usage_20260818/` · 발주 `90`–`92` 는 워킹트리 untracked. `v0.2.0` 트리에 없음.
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
| 구독 | `lcc init` (대화형 또는 `--claude-code 200x2`). 없으면 daily/weekly/monthly 거절. TTY면 첫 실행이 바로 물음 |

### 안 하는 것 (백로그)

세션 단위 리포트 · Kilo/Kiro 등 · 벤더 쿼터 API · 웹/프록시/리더보드 · Cursor 로그인 sync.

## 에이전트 명부

| 역할 | effort | 상태 |
| --- | --- | --- |
| 총괄 | 이 탭 | 대기 (회차 닫힘) |
| C-OFFICIAL | luna high | PASS inconclusive · 헤더=픽스처 · 탭 닫음 |
| C-LOCAL | terra high | PASS not_found · 탭 닫음 |
| C-COMMUNITY | flash max | PASS found · DB 장부 3/3 아님 · 탭 닫음 |
| W6-0 조사 | grok high | PASS 100 · 탭 닫음 |
| W6-SEC 감사 | grok high | PASS · SECRET 0 · PII BLOCK 3 · 탭 닫음 |
| W6-DEV 1~3 | grok xhigh | PASS · 탭 닫음 · `cargo test --offline` 161 exit 0 (총괄 재실행) |
| clone · 4RE · synth · DEV-1 · UX 2안 | med/xhigh/high | PASS |
| W1–W5 | xhigh/high | PASS · reports `30`–`70` |

배정: D5+D14가 기본. Cursor 조사 한 번만 교차 하네스(사용자). 다시 Grok만.

## 운영 지식

- CLI: `/opt/homebrew/bin/orca`. 커스텀 effort = `terminal create --command` + `dispatch --inject`.
- 워커: `grok --model grok-4.6 --effort <medium\|high\|xhigh> --always-approve --no-subagents`
- 끝난 워커는 같은 턴에 `--tab` 닫기. 이 총괄 탭·다른 집 탭은 닫지 않음.
- repo `913e6343-ab72-4199-9bef-d1617c6e017e`. 업스트림 GitHub 포크 안 함 (D2). **이 레포 자체 공개는 W6.**
- origin `https://github.com/mingksong/lcc.git`. 업로드 identity는 항상 `landor82 <landor82@gmail.com>` (D25).
- W6 워커: `grok --model grok-4.6 --effort high --always-approve --no-subagents` + `dispatch --inject`. host=grok이지만 D14가 충돌칸을 덮어씀.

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
| D11 | Cursor = 사용자가 준 CSV만. 쿠키/HTTP sync 없음. **재확인** | 사용자 + W4-2 + 2026-08-18 조사 | BRIEF · `61_W4_2` · D27 |
| D12 | 업스트림 포크 안 함 | = D2 | 이 파일 |
| D13 | 세션 단위만 백로그 | 사용자 | PLAN |
| D14 | **Grok만.** 다른 하네스 발주 금지 | 쇼케이스 | 사용자 2026-08-18 |
| D15 | 일/주/월 화면은 period를 따름. **닫힘** | W5 | `70_W5.md` |
| D16 | 숫자 틀림·이중합산·잘린 달러는 출시 불가 | 쇼케이스 품질 | 사용자 2026-08-18 |
| D17 | W6 목표: 낯선 사람이 GitHub에서 **한 줄 설치** 후 `lcc`가 PATH에 있고 `lcc monthly`가 돈다. crates.io 안 함 (`publish = false` 유지). vendor/ 안 실음 | 사용자 2026-08-18 | 이 파일 |
| D18 | 가격표는 바이너리에 박힘 (`include_str!`). 구독 예제도 바이너리에 있으나 **라이브 기본값이 아님** (D29) | 포인터 검증 | `src/pricing.rs:7` · `src/subscription.rs:10` |
| D19 | **푸시 전 게이트:** 커밋 트리에 비밀·env·비밀번호·이 머신 절대경로가 있으면 origin을 만들지 않는다. W6-SEC가 통과해야 W6-5 | 사용자 2026-08-18 | 이 파일 |
| D20 | 대상 OS = macOS + Linux. Windows 백로그 | 사용자 | 이 파일 |
| D21 | `_planning/` 공개 유지. README 최상단에 올리지 않음 | 사용자 | 이 파일 |
| D22 | 낯선 사람 설치 = `curl -fsSL …/releases/latest/download/install.sh \| sh`. rustc 없음. crates.io 없음 | W6-0 | `80_W6_0.md` |
| D23 | 푸시 전 `example.lcc.toml` 일반화 (`accounts=1`, 9/13 주석 삭제). 바이너리 기본값이 개인 구독이면 안 됨 | W6-SEC | `81_W6_SEC.md` |
| D24 | 루트 `_PM_STATE.md` FACTS 구독 포트폴리오 줄은 푸시 전 치환. `_planning/` 안 구독 표는 D21로 유지 | W6-SEC + 사용자 | 이 파일 FACTS |
| D25 | 업로드 git identity는 항상 `landor82 <landor82@gmail.com>`. noreply 금지 | 사용자 2026-08-18 | 이 파일 |
| D26 | GitHub 레포 = `mingksong/lcc` public | 사용자 Q6 | 이 파일 |
| D27 | Cursor 로컬 토큰 장부 없음. lcc는 `--cursor-csv` / `CURSOR_CSV` / tokscale `usage*.csv`만. `state.vscdb`·`~/.cursor`·쿠키 파서 추가 금지 | 조사 2026-08-18 | `cursor_usage_20260818/outputs/` |
| D28 | tokscale Cursor = 데스크톱 `state.vscdb`에서 **auth만** 읽고, 사용량은 `cursor.com` export API → CSV 캐시. CLI `~/.cursor`는 안 읽음. 계정 전체 사용량 | tokscale 코드 | `vendor/tokscale` `cursor.rs:50-51,300-321` · `clients.rs:440-448` |
| D29 | 구독은 `lcc init`(또는 첫 TTY 실행)이 묻는다. 설정 파일 없이 bundled 개인 플랜을 쓰지 않음 | 사용자 2026-08-19 | `src/init.rs` · BRIEF §4 |
| D30 | 릴리즈 노트는 GitHub Release 본문. README에 히스토리 절 금지 | 사용자 2026-08-19 | `gh release view v0.2.0` |

### OPEN

| id | 질문 | 담당 | 상태 |
| --- | --- | --- | --- |
| Q6 | `mingksong/lcc` public | 사용자 | 잠김 |
| Q10 | author = `landor82 <landor82@gmail.com>`. 이미 올린 커밋도 재작성 | 사용자 | 잠김 |
| Q7 | 대상 OS = macOS + Linux. Windows 백로그 | 사용자 | 잠김 |
| Q8 | `_planning/` 공개 트리에 남김. README에는 안 띄움 | 사용자 | 잠김 |
| Q9 | 설치 = GitHub Releases 바이너리 + `install.sh`. cargo-dist/brew 탈락. `cargo install --git`은 개발자 폴백 | W6-0 PASS | 잠김 |

### FACTS

| 주장 | 포인터 | 확신 | 검증 |
| --- | --- | --- | --- |
| HEAD `2b1ceff` on `dev/w1-trust` / `main` | `git log -1` | high | 예 |
| origin `mingksong/lcc` public · `v0.2.0` Latest · 자산 7개 | `gh release view v0.2.0` | high | 예 |
| `lcc init` · 설정 없으면 monthly 거절 · TTY면 첫 실행이 물음 | `src/init.rs` · `src/main.rs` | high | 예 |
| `gh` 사용자 `mingksong` | `gh api user` | high | 예 |
| `prices.toml`·`example.lcc.toml`은 `include_str!` | `src/pricing.rs:7` · `src/subscription.rs:10` | high | 예 |
| 설정 기본 경로 `~/.config/lcc/lcc.toml` | `src/subscription.rs:98-105` | high | 예 |
| 커밋 트리 SECRET/ENV 0. src에 `/Users/mksong` 0 | `81_W6_SEC.md` · `git grep` | high | 예 |
| 업로드 author는 `landor82 <landor82@gmail.com>` | D25 | high | 예 |
| tests 173 ok | `cargo test --offline` 2026-08-19 | high | 예 |
| 구독 플랜 표는 BRIEF. 공개 예제 기본값은 accounts=1 | BRIEF · D23 | high | 예 |
| 2026-08 lcc/ccusage 토큰 비 < 2. Codex ~1.000. Claude in 0.539 과소 | `30_W1_1.md` | high | 예 |
| 캐시 2회 38.27s→1.55s | `40_W2_1.md` | high | 예 |
| Cursor CSV 픽스처: in 1.5M · api $25.875. HTTP 0 | `61_W4_2.md` | high | 예 |
| 이 맥 Cursor SQLite에 in/out/cache 컬럼 없음 | `local.md` · `sqlite3 ai-code-tracking.db .schema` | high | 예 |
| tokscale/ccusage/AIUsage 전부 데스크톱 DB를 장부로 안 씀 | `community.md` | high | 예 |
| 2026 포럼 CSV 헤더 10칸 = `fixtures/cursor-usage.csv` | `official.md` · 픽스처 1행 | medium | 예 (원본 export는 미수령) |

### UNKNOWNS

- (해소) Cursor 데스크톱 네이티브 토큰 장부 — 이 맥 not_found. `cursor_usage_20260818`
- reasoning ⊂ output 실세션
- Claude advisor/sidechain을 켜면 ccusage 305k에 붙는지
- 실기기 Cursor 공식 export CSV (픽스처만 잠김)

## 다음 할 일

없음. 이 회차 종료.

선택(다음 지시 후): README Cursor Export 절 · CSV 있을 때 캡션 숨김 · 실기기 공식 CSV 헤더 대조 · untracked Cursor 조사 커밋 여부.

백로그: 세션 리포트 · 다른 어댑터 · Windows · Cursor 로그인 sync(D11·D27).
