# ORDER 04 — tokscale reverse

작업 전에 반드시 읽어라:
- `/Users/mksong/Documents/llm_cost_checker/_planning/BRIEF.md`
- `/Users/mksong/Documents/llm_cost_checker/_planning/RUBRIC.md`
- `/Users/mksong/Documents/llm_cost_checker/vendor/tokscale/` (없으면 그 경로만 클론. 다른 3레포는 보지 마라)

## 정확한 질문

tokscale은 Claude Code / Codex / OpenCode / Cursor의 로컬 토큰을 **각각 어느 파일에서** 읽는가?
각 소스 found / not_found / inconclusive.

부질문:
- 어댑터 모듈 경계는? (우리가 4개만 남기고 잘라낼 수 있는가)
- 가격·구독 비교가 있는가?
- 리더보드/네트워크가 코어에 묶여 있는가, 분리 가능한가?
- 중량(98MB 디스크)의 정체는 소스인가 에셋/락인가?

## 이 답이 먹이는 결정

멀티 에이전트 수집의 본진을 tokscale 어댑터에서 포트를 할지, 경로 표만 훔칠지.

## 산출물

`/Users/mksong/Documents/llm_cost_checker/_planning/reports/04_TOKSCALE.md`
필수 절 6개 + “자를 면” (v1 4소스만 남기면 어떤 crate/모듈이 사라지는지).

## 비범위

- 다른 vendor, cargo build, 리더보드 계정, 우리 CLI 구현, vendor 수정.

## 예산

- 최대 45 파일. `adapters`/`collectors`/`providers` 우선. UI·리더보드·웹은 엔트리만.

## 완료 보고 (worker_done body — 이 스키마만)

```
STATUS      found | not_found | inconclusive
ANSWER      5줄 이하 (4소스 상태 포함)
EVIDENCE    _planning/reports/04_TOKSCALE.md 절대경로
CONFIDENCE  high | medium | low
NOT_CHECKED 범위 안이었지만 보지 않은 것 (없으면 "없음")
```
