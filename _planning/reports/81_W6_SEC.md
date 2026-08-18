# 81_W6_SEC — 푸시 전 비밀·경로 감사

창: 2026-08-18. 브랜치 `dev/w1-trust`. HEAD `e427ae54dc90874a24d26591ddb9605fd737cd3e`.
대상: **커밋된 트리만** (`git ls-files` / `git ls-tree HEAD`). 워킹트리 더티·untracked는 EXCLUDE.
파일 수정·커밋·푸시 없음.

ANSWER: **found**

커밋된 트리에 SECRET/ENV_FILE/비밀번호는 0. 런타임 코드에 `/Users/mksong` 없음.
다만 공개 예제·루트 장부·git author에 이 사용자 구독·실명이 있고, `_planning/`에 홈 절대경로 83히트.

D19(비밀·env·비밀번호·런타임 절대경로)만 보면 origin 가능. D19+PII(예제/루트/author)로 보면 **푸시 전 치환 필요**.

---

## 1. 방법

`git ls-files` 88파일. `vendor/`·`target/` 추적 0. 히트 파일만 정독 (14). 패턴은 `HEAD`에 걸었다 (워킹트리 `_PM_STATE.md` 등이 이미 다름).

| # | 명령 | exit |
| --- | --- | --- |
| 1 | `git rev-parse HEAD` → `e427ae54dc90874a24d26591ddb9605fd737cd3e` | 0 |
| 2 | `git ls-tree -r --name-only HEAD \| wc -l` → 88 | 0 |
| 3 | `git ls-tree -r --name-only HEAD \| rg -i '\.env\|credentials\|\.pem$\|\.key$\|\.p12\|id_rsa\|id_ed25519\|netrc'` | 1 (0건) |
| 4 | `git grep -nI -E 'sk-[A-Za-z0-9_-]{10,}\|ghp_\|github_pat_\|xox[baprs]-\|AKIA[0-9A-Z]{16}\|BEGIN (RSA \|OPENSSH \|EC )?PRIVATE KEY\|sk-ant-\|sk-proj-\|xai-[A-Za-z0-9]{20,}\|AIza[0-9A-Za-z_-]{20,}' HEAD` | 1 (0건) |
| 5 | `git grep -nI -iE '(api[_-]?key\|password\|secret\|token\|authorization\|bearer)\s*[:=]' HEAD` | 0 — `TokenBucket` 필드만. 자격 리터럴 0 |
| 6 | `git grep -c '/Users/mksong' HEAD` | 0 — **25파일 83히트**, 전부 `_planning/` |
| 7 | `git grep -n -E '/Users/\|/home/' HEAD -- src tests README.md fixtures example.lcc.toml Cargo.toml prices.toml` | 0 — `/home/me`·`/Users/me` 테스트 픽스처만 |
| 8 | `git grep '/Users/mksong' HEAD -- src tests README.md fixtures example.lcc.toml Cargo.toml prices.toml` | 1 (0건) |
| 9 | `git grep -n -E '[A-Za-z0-9._%+-]+@[A-Za-z0-9.-]+\.[A-Za-z]{2,}' HEAD` | 1 (트리 안 메일 0) |
| 10 | `git grep -n 'mingksong' HEAD` | 1 (커밋 트리에 gh 핸들 0) |
| 11 | `git grep -n -E '2계정\|accounts = 2\|2026-09-13\|\$1,110\|\$1110\|\$910' HEAD` | 0 — PII 히트 |
| 12 | `git log --format='%an <%ae>' \| sort \| uniq -c` | 0 — `20 MinKoo Song <mksong@mac.lan>` |
| 13 | `git log --all --diff-filter=A --summary -- '*.env' '.env*'` | 0 — 과거에도 `.env` 추가 없음 |
| 14 | `git log -G '/Users/mksong' --oneline -- src tests README.md fixtures example.lcc.toml` | 0 — 런타임 경로 이력 없음 |

`.gitignore` 추적 중: `vendor/` `node_modules/` `target/` `.env` `*.log`.

### EXCLUDE (한 줄)

`vendor/`·`target/` 디렉터리 존재·gitignore·추적 0. untracked `_planning/orders/80_W6_0.md` `81_W6_SEC.md` `_planning/reports/80_W6_0.md`. dirty `_PM_STATE.md` `_planning/PLAN.md` `_planning/RUBRIC.md` — **HEAD만 봄**. 워킹트리 `mingksong` 줄은 아직 커밋 안 됨.

---

## 2. 발견 표

BLOCK = 푸시하면 공개 표면(예제·루트 문서·git author)에 이 사용자만의 사실이 나감. D21 `_planning/` 유지는 BLOCK=no, 목록은 적음.

| 등급 | path:line | 한 줄 | BLOCK |
| --- | --- | --- | --- |
| SECRET | — | `sk-`/`ghp_`/`xox`/`AKIA`/PEM/쿠키 리터럴 0. `tokens:`는 `TokenBucket` | — |
| ENV_FILE | — | 추적 `.env*`·자격 파일 0. 이력에도 추가 없음 | — |
| ABS_PATH | `src/**` `tests/**` `README.md` `example.lcc.toml` | `/Users/mksong` 0. 런타임은 `HOME`/`XDG_*`/`LCC_CACHE_DIR` | **no** |
| ABS_PATH | `src/adapters/claude.rs:296,303,313,321,333` | 테스트 `/home/me`·`/Users/me` 가상 경로. 이 머신 홈 아님 | no |
| PII | `example.lcc.toml:2` | `# 2026-09-13: set claude_code.accounts = 1.` — 이 사용자 계정 축소일 | **yes** |
| PII | `example.lcc.toml:5` | `accounts = 2` + 이 사용자 5구독 기본값. `include_str!`로 바이너리 기본 config | **yes** |
| PII | `_PM_STATE.md:104` | `CC $200×2→1(9/13) … 합 $1110→$910`. 루트. D21 밖 | **yes** |
| PII | `_planning/BRIEF.md:52-62` | 구독 정본 표·합계. D21 유지 | no |
| PII | `_planning/orders/05_SYNTH.md:27` | 같은 2계정·9/13 | no |
| PII | `_planning/orders/10_DEV1.md:41` | 예제와 같은 `accounts = 2` 블록 | no |
| PII | `_planning/reports/05_SYNTH.md:149,151` | `$1,110` / 9/13 후 `$910` | no |
| PII | `tests/w3_4_timezone.rs:25-29` | 테스트용 구독 복제. 예제 치환 시 같이 | no |
| ABS_PATH | `_planning/orders/*` 22파일 76히트 | 발주 읽기 경로 `/Users/mksong/Documents/llm_cost_checker/...` | no |
| ABS_PATH | `_planning/reports/00_CLONE.md:4,136-139` | 부모 레포·vendor 클론 절대경로 5 | no |
| ABS_PATH | `_planning/reports/40_W2_1.md:16` | `/Users/mksong/Library/Caches/lcc/scan/v1/...` 실측 캐시 루트 | no |
| ABS_PATH | `_planning/reports/60_W4_1.md:16` | `/Users/mksong/Library/Caches/lcc/ledger/v1/local.json` + 18740B/38일/192엔트리 | no |
| PII | `git log` author (트리 밖, 푸시됨) | 20커밋 `MinKoo Song <mksong@mac.lan>` — 실명 + LAN 호스트 | **yes** |

`README.md` 구독 금액·실명·메일·절대경로 없음.

`_PM_STATE.md:66` `/opt/homebrew/bin/orca`는 홈브루 관용 경로. 홈 절대경로 아님.

픽스처(`fixtures/*.json` `*.csv` `*.jsonl`)는 합성 숫자. 실세션·쿠키 없음.

---

## 3. 런타임 절대경로

**no**

- `src/`·`tests/`·`README.md`·`example.lcc.toml`·`Cargo.toml`·`prices.toml`·`fixtures/`에 `/Users/mksong` 0.
- `CARGO_MANIFEST_DIR` / `include_str!("../prices.toml")` / `include_str!("../example.lcc.toml")` — 발주: ABS_PATH 아님.
- 캐시/설정은 `HOME` + `Library/Caches/lcc` 또는 `XDG_*` (`src/adapters/cache.rs:90-105`, `ledger.rs:84-99`, `subscription.rs:98-105`).

---

## 4. 푸시 전 조치 (구현하지 않음)

D19 게이트(비밀·env·비밀번호·런타임 절대경로): **통과**. 이것만이면 origin 가능.

PII까지 포함하면 origin 전에:

1. **`example.lcc.toml`** — `accounts = 1`로 일반화. `2026-09-13` 주석 삭제. 공개 단가($200/$10/$300)는 제품 정가면 유지 가능. `src/subscription.rs` `include_str!` 기본값이 같이 바뀜. `tests/w3_4_timezone.rs:25` 동기화.
2. **`_PM_STATE.md:104`** — 개인 포트폴리오 한 줄 삭제 또는 `N계정`으로 치환. (루트. D21 비적용.)
3. **git author** — `git filter-repo`/`git rebase`로 `MinKoo Song <mksong@mac.lan>` → 공개용 이름·메일. 안 하면 푸시 순간 실명+호스트 유출. (ls-files 밖이지만 `git push`에 포함.)
4. **`_planning/` 83경로·구독 표** — D21대로 남겨도 됨. 더 붉히려면 `Library/Caches` 실측 2줄(`40_W2_1.md:16`, `60_W4_1.md:16`)과 BRIEF 구독 표를 우선.
5. 워킹트리 `_PM_STATE.md`의 `mingksong`은 **아직 커밋되지 않음**. 커밋하면 추가 PII.

W6-5 `gh repo create`는 1–3 후.

---

## 5. NOT_CHECKED

- `vendor/` 내용 (발주 금지. 추적 0)
- `target/`
- `Cargo.lock` 크레이트 체크섬 육안 (비밀 패턴 0)
- `_planning/research/ux-*.md` 전량 정독 (비밀·메일·`/Users/mksong` 패턴 0)
- 워킹트리 더티 3파일의 HEAD 대비 신규 줄 (푸시 대상 아님)
- git notes / stash / reflog
