# RUBRIC — 웨이브 채점

발주 전에 확정. 산출물에 기준을 맞추지 않는다.

## 조사(RE) 워커 — 100점, 70 미만 REJECT

| 항목 | 점 | BLOCK 조건 |
| --- | --- | --- |
| STATUS가 found/not_found/inconclusive 이고 worker_done body가 스키마 한 장 | 15 | 스키마 누락 또는 NOT_CHECKED 없음 → 회신 거절 |
| v1 4소스(CC/Codex/OpenCode/Cursor) 각각: 로컬 데이터 경로 + 파서 위치 path:line, 없으면 not_found | 30 | 경로를 추측만 하고 파일을 안 연 경우 |
| 토큰 필드 매핑 (in/out/cache/reasoning) + 날짜 키 | 15 | “토큰이 있다”만 있고 필드명이 없음 |
| 가격 계산 방식 (단가 테이블 위치, cache 할인, 구독 개념 유무) | 15 | 가격 언급이 문서 복붙뿐이고 코드 포인터 없음 |
| TAKE / DROP / SLIM 권고가 우리 BRIEF에 묶임 | 15 | 업스트림을 통째로 가져오자는 결론만 |
| 라이선스·재사용 제약 한 줄 | 10 | 없음 → FIX (BLOCK 아님) |

포인터 없는 주장은 추측으로 채점하고 점수에서 뺀다.

## 클론 워커 — 100점, 80 미만 REJECT

| 항목 | 점 | BLOCK |
| --- | --- | --- |
| 4레포가 `vendor/<name>`에 있고 HEAD SHA가 리포트에 있음 | 50 | 하나라도 비어 있으면 |
| `.gitignore`에 vendor/ | 20 | vendor가 커밋 대상이면 |
| 산출물 `_planning/reports/00_CLONE.md` | 20 | 없음 |
| 업스트림을 수정하지 않음 | 10 | vendor 안을 고치면 BLOCK |

## 종합(synth) 워커 — 100점, 75 미만 REJECT

| 항목 | 점 | BLOCK |
| --- | --- | --- |
| 소스별 채택 표: 어느 레포의 어느 모듈을 아이디어만/포트를 할지 | 25 | 모호한 “참고하자” |
| v1 모듈 경계 + 하지 않을 것 | 25 | 리더보드/앱을 슬며시 포함 |
| 구독 대비 산식 초안 (가정 명시) | 20 | 가정 없이 숫자 |
| 백로그 CLI 목록 | 15 | v1에 몰래 포함 |
| 구현 언어 추천 + 근거 3줄 (결정은 총괄) | 15 | 없음 → FIX |

REJECT 재발주는 **다른 하네스**(표: Codex terra). 같은 grok xhigh에 재시도 금지.
