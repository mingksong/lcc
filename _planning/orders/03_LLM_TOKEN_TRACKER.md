# ORDER 03 — llm-token-tracker reverse

작업 전에 반드시 읽어라:
- `/Users/mksong/Documents/llm_cost_checker/_planning/BRIEF.md`
- `/Users/mksong/Documents/llm_cost_checker/_planning/RUBRIC.md`
- `/Users/mksong/Documents/llm_cost_checker/vendor/llm-token-tracker/` (없으면 그 경로만 클론. 다른 3레포는 보지 마라)

## 정확한 질문

이 레포는 코딩 에이전트 로컬 세션을 읽는가, 아니면 API 미들웨어/MCP로 호출을 가로채는가?
CC / Codex / OpenCode / Cursor 각각 found / not_found / inconclusive.

부질문:
- 비용 산식과 모델 단가 테이블이 얼마나 작은가? (경량 참고 가치)
- MCP가 v1에 필요한가, 백로그인가?

## 이 답이 먹이는 결정

작은 TS 구현을 뼈대로 쓸지, 산식만 볼지, 전부 DROP인지.

## 산출물

`/Users/mksong/Documents/llm_cost_checker/_planning/reports/03_LLM_TOKEN_TRACKER.md`
필수 절 6개 (01과 동일).

## 비범위

- 다른 vendor, npm install, 서버 실행, 우리 CLI 구현, vendor 수정.

## 예산

- 이 레포는 작다. 전 소스 가능. 최대 30 파일.

## 완료 보고 (worker_done body — 이 스키마만)

```
STATUS      found | not_found | inconclusive
ANSWER      5줄 이하
EVIDENCE    _planning/reports/03_LLM_TOKEN_TRACKER.md 절대경로
CONFIDENCE  high | medium | low
NOT_CHECKED 범위 안이었지만 보지 않은 것 (없으면 "없음")
```
