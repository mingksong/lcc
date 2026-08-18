# UX 리서치 — 비교용 원본

같은 발주서(`_planning/orders/20_UX_RESEARCH.md`)를 **서로 다른 모델이 따로** 수행했다.
합치지 않았다. 다음 스프린트 전에 이 둘을 나란히 읽으면 된다.

| 파일 | 모델 | 하네스 |
| --- | --- | --- |
| [ux-terra.md](./ux-terra.md) | gpt-5.6-terra high | Codex |
| [ux-sonnet.md](./ux-sonnet.md) | sonnet 5 high | Claude Code |

교차로 겹치는 말 (총괄이 파일만 훑고 적음, 재조사 아님):
- 기간/소스 필터
- 소스별 진단(경로·건수·실패)
- JSONL 증분 캐시 / 스트리밍
- `--json`
- 리더보드·프록시·쿠키 계정관리는 가져오지 말 것

서로 다른 강조:
- terra: 정가 산출 근거(`auto/calculate/display`), 데이터 신선도, cdxusage 파일 캐시
- sonnet: `lcc doctor`, 터미널 폭에서 컬럼 드롭, 상류 로그 삭제 후에도 월간 합계 보존
