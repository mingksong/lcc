# ORDER 81 — W6-SEC 푸시 전 비밀·경로 감사

작업 전에 읽어라:
- `/Users/mksong/Documents/llm_cost_checker/_PM_STATE.md` D19·D21
- `/Users/mksong/Documents/llm_cost_checker/.gitignore`
- `git ls-files` 결과만 대상. `vendor/`·`target/`·untracked는 커밋 안 되면 EXCLUDE로만 한 줄.

같은 워크트리 `dev/w1-trust`. D14: Grok만. **파일 수정 금지. 커밋·푸시·gh 금지.**

host=grok role=개별조사 agent=grok command=`grok --model grok-4.6 --effort high --always-approve --no-subagents` reason=D14

## 정확한 질문

지금 커밋된 트리를 그대로 `git push`하면 비밀·개인정보·이 머신 경로가 새는가?

- `found` = 새는 항목이 1개 이상. 표에 path:line
- `not_found` = 추적 파일에서 아래 4종을 다 훑었고 0건
- `inconclusive` = 추적 파일을 다 못 봄

## 이 답이 먹이는 결정

총괄이 origin을 만들지 말지, 무엇을 지우고/치환한 뒤에만 W6-5를 열지 결정한다.

## 찾을 것 (4종)

1. **SECRET** — API key, token, password, `.env`, 쿠키, 인증서, `sk-`/`ghp_`/`xox` 형태
2. **ABS_PATH** — `/Users/mksong`, 다른 홈 절대경로, 이 머신 전용 경로가 **런타임 코드**에 박힘
3. **PII** — 실명, 메일, 구독 계정 수·금액처럼 이 사용자만의 사실이 공개 README/예제에 박힘. `_planning/`은 D21로 남겨도 됨 — 그래도 **목록은 적어라** (총괄이 README/example만 붉힐지 판단)
4. **ENV_FILE** — 추적 중인 `.env*`, 자격 파일

`CARGO_MANIFEST_DIR`는 테스트 픽스처면 ABS_PATH 아님. 런타임 `include_str!` 기본값도 ABS_PATH 아님.

## 산출물

`/Users/mksong/Documents/llm_cost_checker/_planning/reports/81_W6_SEC.md`

필수 절:
1. 방법 (`git ls-files` + 패턴). 명령+exit
2. 발견 표: 등급(SECRET/ABS_PATH/PII/ENV_FILE) · path:line · 한 줄 · 푸시 BLOCK 여부
3. 런타임 코드에 절대경로가 박혔는지 따로 yes/no
4. 푸시 전 조치 목록 (구현하지 말 것)
5. NOT_CHECKED

## 비범위

- 파일 수정, 커밋, 푸시, vendor 안 읽기, 설치 설계(W6-0)

## 예산

- `git ls-files` 전량 검색. 히트 파일만 연다. 리포트 1개.
- 최대 20파일 정독.

## 완료 보고 (worker_done body — 이 스키마만)

```
STATUS      found | not_found | inconclusive
ANSWER      5줄 이하. BLOCK 건수와 런타임 절대경로 yes/no
EVIDENCE    /Users/mksong/Documents/llm_cost_checker/_planning/reports/81_W6_SEC.md
CONFIDENCE  high | medium | low
NOT_CHECKED 범위 안이었지만 보지 않은 것 (없으면 "없음")
```
