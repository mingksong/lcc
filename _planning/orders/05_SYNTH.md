# ORDER 05 — slim architecture synthesis

작업 전에 반드시 읽어라:
- `/Users/mksong/Documents/llm_cost_checker/_planning/BRIEF.md`
- `/Users/mksong/Documents/llm_cost_checker/_planning/RUBRIC.md`
- `/Users/mksong/Documents/llm_cost_checker/_PM_STATE.md` (구독 FACTS)
- `/Users/mksong/Documents/llm_cost_checker/_planning/reports/01_CCUSAGE.md`
- `/Users/mksong/Documents/llm_cost_checker/_planning/reports/02_AIUSAGE.md`
- `/Users/mksong/Documents/llm_cost_checker/_planning/reports/03_LLM_TOKEN_TRACKER.md`
- `/Users/mksong/Documents/llm_cost_checker/_planning/reports/04_TOKSCALE.md`

vendor 소스를 다시 훑지 마라. 네 리포트 + BRIEF만. 리포트가 비어 있으면 inconclusive.

## 정확한 질문

v1 경량 CLI는 어느 레포의 어느 모듈을 (아이디어 / 포트 / DROP) 하고, 구독 대비 산식은 무엇이어야 하는가?
found / not_found / inconclusive.

## 이 답이 먹이는 결정

총괄이 구현 언어·모듈 경계·1차 DEV 발주를 확정한다. 너가 언어를 확정하지 마라 — 추천만.

## 구독 입력 (사용자 확정 2026-08-18)

| 제품 | 플랜 | 월 |
| --- | --- | --- |
| Claude Code | $200 × 2계정 (2026-09-13부터 1계정) | $400 → $200 |
| Codex | $200 | $200 |
| Cursor | Ultra | $200 |
| OpenCode Go | $10 | $10 |
| Grok Superheavy | $300 | $300 (v1 어댑터 밖, 합계에는 넣을지 선택지를 제시) |

## 산출물

`/Users/mksong/Documents/llm_cost_checker/_planning/reports/05_SYNTH.md`

필수 절:
1. 소스×레포 채택 표 (CC/Codex/OpenCode/Cursor × 4레포) — 칸마다 idea / port / drop + 한 줄 이유 + 리포트 포인터
2. v1 모듈 경계 (adapters / pricing / subscription / cli) + 명시적 DROP 목록
3. 구독 대비 산식 초안. 가정 나열 (일할 계산? 소스별 구독 귀속? Grok를 합계에 넣을지 옵션)
4. 백로그 CLI 목록 (tokscale/ccusage가 지원하는 나머지)
5. 구현 언어 추천 1안 + 탈락 이유 (결정은 총괄)
6. 1차 DEV를 3개 티켓으로 쪼갠 제안 (구현하지 말 것)
7. NOT_CHECKED

## 비범위

- 코드 작성, vendor 수정, 새 조사, 패키지 스캐폴드.

## 예산

- 읽기: 위 문서만. 파일 쓰기: 리포트 1개.

## 완료 보고 (worker_done body — 이 스키마만)

```
STATUS      found | not_found | inconclusive
ANSWER      5줄 이하
EVIDENCE    _planning/reports/05_SYNTH.md 절대경로
CONFIDENCE  high | medium | low
NOT_CHECKED 범위 안이었지만 보지 않은 것 (없으면 "없음")
```
