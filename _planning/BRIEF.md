# BRIEF — llm_cost_checker

제정: 2026-08-18. 총괄이 고치면 같은 턴에 발주서·게이트를 갱신한다.

## 사용자가 원하는 것

1. 매일, **모델별 실제 토큰량** (input / output / cache read / cache write 가 보이면 분리).
2. 무겁지 않은 **CLI**. 대시보드·리더보드·프록시·계정 관리 불필요.
3. 토큰 × 모델 단가 = **API 정가 환산 예상 금액**.
4. 사용자는 **구독제**. 어떤 구독인지 물은 뒤, 구독료 대비 환산액이 얼마나 더/덜인지 표시.
5. v1 어댑터: **Claude Code, Codex, OpenCode, Grok**. Cursor는 로컬 장부 없음 → CSV sync(예외) 전까지 빈 칸.
6. Kilo/Kiro/Hermes/Qwen 등 나머지 CLI, **세션 단위 리포트**(`session --id`, top-sessions)는 백로그.

개발 순서 정본: `_planning/PLAN.md` (2026-08-18, UX 리서치 승격. 세션 단위만 백로그에 남김).

## 하지 않는 것

- 웹 UI / Swift 네이티브 앱 / 글로벌 리더보드
- 프록시·미들웨어로 트래픽을 가로채 계측
- 종량제 API 키 과금이 주 경로인 것처럼 설계
- v1에서 Gemini/Amp/Droid/OpenClaw/Kilo/Kiro 등 구현 (Grok는 구현됨)
- 세션 단위 리포트 (`lcc session`, top-sessions)
- 업스트림 전체를 우리 트리에 벤더링해 재배포 (라이선스·중량)

## 재료 레포 (분석 대상, 본진 아님)

| 레포 | 왜 보나 | 예상 가져갈 것 | 예상 버릴 것 |
| --- | --- | --- | --- |
| [ccusage/ccusage](https://github.com/ccusage/ccusage) | Claude Code 세션 파서·가격표의 사실상 표준 | JSONL/세션 경로, 모델 단가, 일별 집계 | 무거운 TUI, 다중 리포트 표면, npm 호환 레이어 |
| [sylearn/AIUsage](https://github.com/sylearn/AIUsage) | 구독/쿼터 관점 | 구독 플랜 모델, 대비 표시 아이디어 | Swift 앱, 프록시, 계정 관리 |
| [wn01011/llm-token-tracker](https://github.com/wn01011/llm-token-tracker) | 가장 작은 구현 | 비용 산식, MCP 아이디어(백로그) | API 미들웨어가 v1 주경로가 되는 것 |
| [junhoyeo/tokscale](https://github.com/junhoyeo/tokscale) | 멀티 에이전트 로컬 수집 | Codex/OpenCode/Cursor 데이터 소스 | 리더보드, 소셜, 98MB 중량 |

## 제품 스케치 (분석 전 가설 — 확정 아님)

```
adapters/          # 로컬 파일만 읽음. 네트워크 계측 없음
  claude-code/
  codex/
  opencode/
  cursor/
pricing/           # 모델 단가 테이블 (수동 갱신 가능)
subscription/      # 사용자 플랜 (config). 환산액 − 월정액 = 델타
cli/               # daily / weekly / monthly — 모델별 토큰·캐시히트가 본화면
```

출력: ccusage식 박스+표. 본화면은 **모델별 입력/출력/캐시읽기/캐시쓰기/히트/정가**.
구독 줄은 `정가 $X / 월 $Y  ↑본전|↓아직`. slice$/delta$/n/a 금지.

구독 비교의 분모(월을 일로 나눌지, 캘린더/롤링, 멀티 구독 합산)는 분석 후 결정.

## 구독 정본 (사용자 2026-08-18)

| 제품 | 플랜 | 월 | v1 어댑터 |
| --- | --- | --- | --- |
| Claude Code | $200 × 2계정, **2026-09-13부터 1계정** | $400 → $200 | 예 |
| Codex | $200 | $200 | 예 |
| Cursor | Ultra | $200 | 예 |
| OpenCode Go | $10 | $10 | 예 |
| Grok Superheavy | $300 | $300 | 예 (`~/.grok/sessions/**/updates.jsonl`) |

현재 합계 $1,110 / 9/13 이후 $910.

구독 대비 표시는 소스→구독 귀속이 기본 (CC 환산액 vs Claude $200×N, Codex vs $200, Cursor vs $200, OpenCode vs $10). 전체 합산은 옵션.

## 정본이 아직 없는 것 (워커가 메우지 말 것 — 보고만)

- (해소) 구현 언어 = **Rust** (사용자 2026-08-18)
- (해소) GitHub 포크 안 함. `vendor/` 클론만.
- (해소) 일할 = 캘린더 days_in_month
- Cursor v1은 BRIEF “로컬만”의 **유일한 예외**: tokscale식 `cursor.com` usage CSV sync. 쿠키/데스크톱 파싱은 최소 인증만.

## 성공 기준 (v1)

- `today` 한 명령으로 네 소스의 모델별 토큰+환산액이 나온다.
- 소스 파일이 없으면 그 소스만 빈 값 + 경로 힌트. 전체 실패 아님.
- 설정 파일에 구독 목록이 있으면 vs-sub 한 줄이 나온다.
- 의존성·바이너리가 “터미널에서 바로 도는 작은 도구” 수준.
