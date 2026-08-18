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
D14가 살아있는 동안은 재발주도 grok — effort만 올리거나 발주서를 고친다.

## W6-0 배포 조사 — 100점, 70 미만 REJECT

| 항목 | 점 | BLOCK |
| --- | --- | --- |
| STATUS + NOT_CHECKED + 스키마 한 장 | 15 | 누락 → 회신 거절 |
| 후보 4개 각각: 낯선 사람 한 줄 명령 · Rust 필요 여부 · 유지비 한 줄 · 이 레포 제약(publish=false, rusqlite bundled, vendor gitignore)과의 충돌 | 40 | 명령이 추측이고 문서/실측 포인터 없음 |
| 권고 1안 + 탈락 3줄 | 20 | “다 괜찮다” |
| 클린 PATH 검증 절차 (명령+기대 exit) | 15 | “설치되면 된다” |
| 공개 트리에 넣으면 안 되는 것 (vendor, 비밀, 내부 문서) | 10 | 없음 → FIX |

## W6-SEC 비밀 감사 — 100점, 80 미만 REJECT

| 항목 | 점 | BLOCK |
| --- | --- | --- |
| STATUS + NOT_CHECKED + 스키마 | 15 | 누락 → 회신 거절 |
| `git ls-files`가 모집단. vendor/target 추측 금지 | 20 | untracked/vendor를 본진처럼 채점 |
| 4종(SECRET/ABS_PATH/PII/ENV_FILE) 각각 훑음. 0건도 명시 | 35 | 한 종을 안 봄 |
| 런타임 vs 문서/테스트 경로를 구분 | 20 | 테스트 `CARGO_MANIFEST_DIR`를 런타임 유출로 오판 |
| 푸시 전 조치 목록 (구현 없이) | 10 | “조심하라”만 |

## W6 구현 — 100점, 75 미만 REJECT

| 항목 | 점 | BLOCK |
| --- | --- | --- |
| 낯선 사람 경로가 README 최상단 한 블록 | 25 | `cargo run`만 |
| LICENSE 파일 ↔ Cargo.toml license 일치 | 15 | 불일치 |
| 릴리스 산출물에 vendor/ 없음 | 20 | vendor 포함 |
| 소스 없는 환경에서 `lcc --version` 실측 | 25 | 소스 트리에서만 돌려봄 |
| D16: 산식·화면 숫자 변경 없음 | 15 | 숫자/버킷 손대면 BLOCK |
