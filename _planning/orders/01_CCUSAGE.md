# ORDER 01 — ccusage reverse

작업 전에 반드시 읽어라:
- `/Users/mksong/Documents/llm_cost_checker/_planning/BRIEF.md`
- `/Users/mksong/Documents/llm_cost_checker/_planning/RUBRIC.md`
- `/Users/mksong/Documents/llm_cost_checker/vendor/ccusage/` (없으면 `_planning/reports/00_CLONE.md` 확인 후 그 경로만 클론. 다른 3레포는 보지 마라)

## 정확한 질문

ccusage는 Claude Code / Codex / OpenCode / Cursor 각각의 **로컬 토큰 실측**을 어디서 읽는가?
각 소스에 대해 found / not_found / inconclusive.

부질문:
- 모델별 단가와 비용 산식은 코드 어디에 있는가?
- 구독제 비교가 있는가, 아니면 API 종량제만인가?
- 우리 경량 CLI가 **아이디어만** 가져갈 모듈 vs 포트를 검토할 모듈은?

## 이 답이 먹이는 결정

v1 Claude Code 어댑터와 가격표를 이 레포에서 얼마나 빌려올지.

## 산출물

`/Users/mksong/Documents/llm_cost_checker/_planning/reports/01_CCUSAGE.md`

필수 절:
1. 레포 한 줄 (언어, 엔트리, 라이선스 파일 경로)
2. 소스 4열 표: CC / Codex / OpenCode / Cursor → STATUS, 로컬 경로(글로브), 파서 path:line, 토큰 필드명, 날짜 필드
3. 가격: 단가 테이블 path:line, cache/reasoning 처리, 구독 개념 유무
4. TAKE / DROP / SLIM (BRIEF의 “하지 않는 것”에 묶을 것)
5. 라이선스 재사용 한 줄
6. NOT_CHECKED

## 비범위

- 다른 vendor 레포
- 코드 수정, 의존성 설치, 벤치, 우리 CLI 구현
- README만 읽고 끝난 척하기. 파서는 소스 파일을 열어라.

## 예산

- 최대 40 파일. 깊이: 파서·가격·CLI 엔트리 우선. 테스트/웹/문서 사이트는 필요할 때만.
- vendor 수정 금지.

## 자율 / 되묻기

- 경로가 홈 디렉터리 관례(`~/.claude` 등)면 코드의 기본값을 인용하고, 이 머신에 파일이 있는지는 선택.
- 정본(BRIEF)과 모순되면 묻지 말고 NOT_CHECKED/리스크로 적어라.

## 완료 보고 (worker_done body — 이 스키마만)

```
STATUS      found | not_found | inconclusive
ANSWER      5줄 이하 (4소스 각각 한 단어 상태 포함)
EVIDENCE    _planning/reports/01_CCUSAGE.md 절대경로
CONFIDENCE  high | medium | low
NOT_CHECKED 범위 안이었지만 보지 않은 것 (없으면 "없음")
```
