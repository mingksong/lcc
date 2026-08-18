# ORDER 02 — AIUsage reverse

작업 전에 반드시 읽어라:
- `/Users/mksong/Documents/llm_cost_checker/_planning/BRIEF.md`
- `/Users/mksong/Documents/llm_cost_checker/_planning/RUBRIC.md`
- `/Users/mksong/Documents/llm_cost_checker/vendor/AIUsage/` (없으면 그 경로만 클론. 다른 3레포는 보지 마라)

## 정확한 질문

AIUsage는 구독/쿼터/비용을 어떤 데이터로 채우는가?
Claude Code / Codex / OpenCode / Cursor 각각: 로컬 파일 파싱인가, 프록시/계정 API인가, 없는가?
found / not_found / inconclusive.

부질문:
- 구독 플랜 모델(이름, 월정액, 포함량)이 코드에 하드코딩되어 있는가?
- “구독 대비 얼마나 더 썼는가”에 재사용 가능한 산식이 있는가?
- Swift 앱/프록시를 버리고도 남을 개념이 있는가?

## 이 답이 먹이는 결정

우리 `subscription/` 모듈이 이 앱을 본뜰지, 플랜 표만 훔칠지, 버릴지.

## 산출물

`/Users/mksong/Documents/llm_cost_checker/_planning/reports/02_AIUSAGE.md`

필수 절: 01과 동일한 6절 (레포 / 4소스 표 / 가격·구독 / TAKE-DROP-SLIM / 라이선스 / NOT_CHECKED).
구독 플랜 식별자·가격이 코드에 있으면 표로.

## 비범위

- 다른 vendor, Xcode 빌드, 앱 실행, 프록시 기동, 우리 CLI 구현, vendor 수정.

## 예산

- 최대 40 파일. Models / Services / 구독·usage 관련 우선. UI 스토리보드는 스킵.

## 자율 / 되묻기

- 프록시가 유일한 계측이면 그렇게 적고, v1(로컬 파일만)에는 DROP이라고 명시.
- 총괄에게 앱 실행 허가를 묻지 마라. 소스만.

## 완료 보고 (worker_done body — 이 스키마만)

```
STATUS      found | not_found | inconclusive
ANSWER      5줄 이하
EVIDENCE    _planning/reports/02_AIUSAGE.md 절대경로
CONFIDENCE  high | medium | low
NOT_CHECKED 범위 안이었지만 보지 않은 것 (없으면 "없음")
```
