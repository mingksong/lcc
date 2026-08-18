# ORDER 00 — vendor clone

## 정확한 질문

4개 업스트림이 `vendor/`에 클론되고, 각 HEAD SHA와 기본 언어/엔트리 파일이 기록되었는가? (found / not_found / inconclusive)

## 이 답이 먹이는 결정

웨이브 1 RE 워커가 어느 경로를 읽을지.

## 담당

- 읽기: 이 파일, `_planning/BRIEF.md`
- 쓰기: `vendor/{ccusage,AIUsage,llm-token-tracker,tokscale}/`, `.gitignore`, `_planning/reports/00_CLONE.md`
- git init은 이 폴더가 repo가 아닐 때만. 커밋하지 마라.

## 할 일

1. `/Users/mksong/Documents/llm_cost_checker`에서 `git status`로 repo 여부 확인. 아니면 `git init`만.
2. `.gitignore`에 최소: `vendor/`, `node_modules/`, `target/`, `.env`, `*.log`
3. shallow clone (`--depth 1`) :

```
https://github.com/ccusage/ccusage.git            → vendor/ccusage
https://github.com/sylearn/AIUsage.git            → vendor/AIUsage
https://github.com/wn01011/llm-token-tracker.git  → vendor/llm-token-tracker
https://github.com/junhoyeo/tokscale.git          → vendor/tokscale
```

4. GitHub에 fork 하지 마라.
5. vendor 안을 수정하지 마라.
6. `_planning/reports/00_CLONE.md`에 각 레포: remote, HEAD SHA, default branch, 디스크 크기, 최상위 파일 10개, 엔트리로 보이는 파일 경로.

## 비범위

- 코드 분석, 가격 조사, 포크, 커밋, README 작성, 의존성 설치.

## 예산

- 파일 쓰기: `.gitignore` + 리포트 1개.
- 네트워크: git clone 4회.
- 턴: 적게. 클론이 실패하면 SHA 없이 실패 이유만 적고 종료.

## 자율 / 되묻기

- 디렉터리가 이미 있으면 fetch하지 말고 있는 SHA를 기록.
- gh fork / 원격 추가 금지.
- 총괄에게 클론 경로를 묻지 마라.

## 완료 보고 (worker_done body — 이 스키마만)

```
STATUS      found | not_found | inconclusive
ANSWER      5줄 이하
EVIDENCE    _planning/reports/00_CLONE.md 절대경로 + 각 vendor HEAD
CONFIDENCE  high | medium | low
NOT_CHECKED 범위 안이었지만 보지 않은 것 (없으면 "없음")
```
