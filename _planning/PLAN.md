# PLAN — lcc 다음 개발

제정: 2026-08-18. 근거: `research/ux-terra.md` + `research/ux-sonnet.md`.  
사용자 확정: **세션 단위만 백로그**. 나머지 UX 항목은 이 계획이 정본.

충돌 시: BRIEF > 이 파일 > 리서치 원본.

바이너리: `lcc`. 웹/상시 TUI/프록시/리더보드 없음.

---

## 이미 된 것 (다시 만들지 않음)

- 로컬 어댑터: Claude JSONL, Codex JSONL, OpenCode DB, Grok `updates.jsonl`
- `daily` / `weekly` / `monthly`
- 제조사별 → 모델별 → 기간 버킷(period별) → 구독 본전
  - **W5 됨.** daily=날짜 행, weekly=그 주 날짜, monthly만 주 칸 (`70_W5.md`)
- 캐시히트 배지, k/M/B, B 강조색
- stderr 스캔 단계 문구
- Cursor: 사용자 CSV/`CURSOR_CSV`/tokscale 캐시가 있으면 제조사 행. 없으면 빈 칸

---

## 백로그에 남는 것 (이 계획 밖)

| 남기는 것 | 이유 |
| --- | --- |
| `lcc session --id` / `--top-sessions` / session group-by | 사용자: 세션 단위는 빼라 |
| Kilo, Kiro, Hermes, Qwen, Amp… 어댑터 | 제품 범위 밖 |
| 벤더 쿼터 API (`Session 85% left`) | 쿠키/OAuth. 로컬 원칙과 충돌. 아래 W4-6은 **로컬 본전 바만** |
| 리더보드, 프록시, 상시 TUI, LLM 요약, 낭비 탐지 | BRIEF 금지 |

---

## 웨이브

의존: **W1 → W2 → (W3 ∥ W4-2부터는 W2 이후)**. W3 안은 병렬 가능. W4-1은 W2 위.

### W1 — 숫자 신뢰

목표: 8월 합계가 `bunx ccusage monthly`의 Claude/Codex/OpenCode/Grok 행과 **자릿수가 비슷**.

| ID | 할 일 | 완료 |
| --- | --- | --- |
| W1-1 | Codex: totals가 안 바뀌면 `last_token_usage` 무시(이미 일부). Claude: message.id+requestId max 머지 검증. ccusage 같은 달과 표로 대조 | **됨** `_planning/reports/30_W1_1.md` — 네 소스 input/cacheR 비 < 2. Codex 포크 리플레이 픽스 후 ~1.000 |
| W1-2 | `lcc doctor` + 리포트 헤더 한 줄. 소스마다 `읽음 n` / `없음 <path>` / `오류 n` | **됨** `e8d0ff8` `src/adapters/probe.rs` · `lcc doctor` 실측 2026-08-18 |
| W1-3 | 정가 출처: `가격표` / `원장` / `단가없음`. 지금은 전부 가격표 | **됨** `e8d0ff8` `src/pricing.rs` PriceOrigin · 각주 `정가 = 가격표` |

### W2 — 스캔이 안 멈추게

목표: 두 번째 `lcc monthly`가 **초 단위**. 첫 실행은 진행이 보임.

| ID | 할 일 | 완료 |
| --- | --- | --- |
| W2-1 | 파일별 캐시: path, size, mtime, parser 버전, 줄 offset/요약. 안 바뀐 파일은 재파싱 없음 | **됨** `_planning/reports/40_W2_1.md` — 2회 38.27s→1.55s, 재사용 3599 |
| W2-2 | 종료 한 줄: `스캔 0.8s · 변경 12 · 재사용 202 · 건너뜀 3` | **됨** `_planning/reports/40_W2_1.md` — stderr `lcc: 스캔 …` |
| W2-3 | `--progress` / `--json`이면 진행은 stderr만 | **됨** `_planning/reports/51_W3_3.md` — `--json` 기본 무음, `--progress`면 stderr |

### W3 — 보는 법

목표: 지금 표를 **필터·폭·파이프**에 맞게.

| ID | 할 일 | 완료 |
| --- | --- | --- |
| W3-1 | `--since` `--until` `--last 7d\|30d` | **됨** `_planning/reports/50_W3_1.md` — 창만 바꿈. 기본은 지금과 같음(일간=최근 14일, 월간=그달) |
| W3-2 | `--source` / `--vendor anthropic,openai,xai,opencode` | **됨** `_planning/reports/50_W3_1.md` — 한 제조사만. 구독 줄도 같이 줄어듦 |
| W3-3 | `--json` — 표와 같은 필드 | **됨** `_planning/reports/51_W3_3.md` — 한 객체. Filter 그대로. stdout에 스캔 없음 |
| W3-4 | 타임존 설정 + 제목에 `Asia/Seoul` | **됨** `_planning/reports/52_W3_4.md` — `--timezone`/config가 제목+자정 귀속. 기본은 로컬 |
| W3-5 | `--breakdown` : 제조사 합계 아래 `└─ opus-5` | **됨** `_planning/reports/53_W3_5.md` — 기본 불변. `--breakdown`만 트리 |
| W3-6 | 폭 < 100이면 열 통째 드롭(캐시쓰기→캐시읽기→히트). `--compact`. **숫자는 자르지 않음** | **됨** `_planning/reports/54_W3_6.md` — `--compact`/폭<100에서 캐시쓰기→캐시읽기→히트 드롭. `$12.45` 유지 |
| W3-7 | 파이프/비tty면 박스 문자 없이 플레인. `--no-color` | **됨** `_planning/reports/54_W3_6.md` — 비tty 플레인. `--no-color`/`NO_COLOR`면 B/T 강조 없음 |

### W4 — 장부가 남고, 구멍 메움

목표: 상류가 로그를 지워도 월이 비지 않음. Cursor/블록/워크스페이스.

| ID | 할 일 | 완료 |
| --- | --- | --- |
| W4-1 | 영속 집계 캐시 (`~/.cache/lcc/` 또는 XDG). 원본 삭제돼도 지난 날 합계 유지 | **됨** `_planning/reports/60_W4_1.md` — 삭제된 날 input 유지, 남은 날은 라이브 |
| W4-2 | Cursor: 공식 usage CSV sync (BRIEF 예외). 쿠키 금고 없이, 사용자가 준 파일/`CURSOR_CSV` 또는 최소 토큰 | **됨** `_planning/reports/61_W4_2.md` — 픽스처 CSV → Cursor 행+delta. 없으면 빈 칸+힌트. HTTP 0 |
| W4-3 | `--group-by workspace` (Claude 프로젝트 슬러그 우선. 다른 소스는 있으면) | **됨** `_planning/reports/62_W4_3.md` — 레포별 한 표. 없으면 그 소스만 스킵. 기본 화면 불변 |
| W4-4 | `lcc blocks` — Claude 5h 창 스냅샷(burn/남은 시간). 실시간 루프 없음 | **됨** `_planning/reports/63_W4_4.md` — 정적 표 한 장, 픽스처 2창 잠김. `watch` 없음 |
| W4-5 | `--watch N` — W2 캐시 안정 후에만. 기본 명령 아님 | **됨** `_planning/reports/64_W4_5.md` — N≥1 루프·캐시 위 재그림. 기본 monthly 한 번. `--json --watch` exit 2 |
| W4-6 | 구독 줄에 **로컬 본전 바** `정가/월정액 [====----]` | **됨** `_planning/reports/65_W4_6.md` — api/slice 로컬 바. api=None이면 바 없음. 숫자 유지 |

### W5 — 앱 refine (W3 나머지 + W4 다음)

목표: 고른 기간이 **제목만이 아니라 표·버킷·구독 창 전부**를 바꾼다.  
W1–W5 닫힘. `_planning/reports/70_W5.md`.

증상 (사용자 2026-08-18): `lcc daily`를 해도 월간처럼 표가 이어지고, 주간/월간도 메뉴와 출력이 어긋난다. 제목만 바뀌는 버그 아닌 버그.

| ID | 할 일 | 완료 |
| --- | --- | --- |
| W5-1 | 일간: 날짜 행만. 주 합계·그달 주칸 없음. 구독 slice는 그 일수 | **됨** `_planning/reports/70_W5.md` |
| W5-2 | 주간: 그 주(또는 주 목록)만. 월간 4~5주 칸 없음 | **됨** `_planning/reports/70_W5.md` |
| W5-3 | 월간: 지금처럼 그달 + 주별 칸 허용 | **됨** `_planning/reports/70_W5.md` |
| W5-4 | 세 명령 스냅샷 테스트: daily stdout에 `08-17–08-23` 같은 주 칸 금지, monthly에만 허용 | **됨** `tests/w5_period.rs` |

W5는 산식·캐시 키를 바꾸지 않는다. **렌더/윈도우 라벨**만.

---

## 티켓 잘림 (구현 착수 시)

1. W1-1 집계 대조 (픽스처 + 실기기 8월 vs ccusage)
2. W1-2 doctor
3. W1-3 정가 출처
4. W2-1 파일 캐시
5. W2-2·W2-3 스캔 요약/`--json` 침묵
6. W3-1·W3-2 기간·소스 필터
7. W3-3 `--json`
8. W3-4 타임존
9. W3-5 `--breakdown`
10. W3-6·W3-7 반응형·플레인
11. W4-1 영속 캐시
12. W4-2 Cursor CSV
13. W4-3 workspace
14. W4-4 blocks **됨**
15. W4-5 watch **됨**
16. W4-6 본전 바 **됨**
17. **W5 refine** — 일/주/월 화면이 각자 기간에 맞게 **됨** `70_W5.md`

---

### W6 — 배포 (GitHub → shell)

목표: 이 레포를 처음 보는 사람이 **Rust 워크스페이스를 몰라도** 한 줄로 `lcc`를 설치하고 `lcc monthly`를 실행한다.

v1 기능은 다시 만들지 않는다. 산식·어댑터·화면 변경 금지 (D16).

| ID | 할 일 | 완료 |
| --- | --- | --- |
| W6-0 | 비교: `cargo install --git` / GitHub Releases+install.sh / cargo-dist / brew tap. 권고 1안 + 탈락 이유. 클린 PATH 검증 절차 | **됨** `80_W6_0.md` — 1안 = GH Release + install.sh |
| W6-SEC | 커밋 트리 비밀·env·비밀번호·`/Users/mksong` 등 절대경로 감사. **PASS 전 origin 금지** | **됨** `81_W6_SEC.md` — SECRET 0, 런타임 경로 no, PII BLOCK 3 |
| W6-1 | `LICENSE`(MIT) · Cargo.toml `repository`/`homepage`/`readme`. `publish = false` 유지 | **됨** `82_W6_DEV.md` |
| W6-2 | 공개 README: 한 줄 설치 · `lcc doctor` · `lcc monthly` · config 경로 · Cursor CSV. `cargo run`만 있는 개발자 절은 아래로 | **됨** `README.md:5-8` |
| W6-3 | 릴리스 파이프라인 (W6-0 권고). 태그 → 바이너리 → 설치 스크립트. vendor/ 미포함 | **됨** `scripts/install.sh` · `.github/workflows/release.yml` |
| W6-4 | 검증: 소스 트리 없는 환경에서 `lcc --version` exit 0, `lcc doctor`가 경로 힌트를 냄 | **됨** `curl\|sh` → `lcc 0.1.0` + doctor 힌트 |
| W6-5 | author 재작성 + `gh repo create mingksong/lcc` + origin + 첫 태그 | **됨** `https://github.com/mingksong/lcc` · `v0.1.0` · author `landor82@gmail.com` |

성공 그림:

```
curl -fsSL https://github.com/<owner>/<repo>/releases/latest/download/install.sh | sh
lcc doctor
lcc monthly
```

(W6-0이 다른 한 줄을 권고하면 그 한 줄이 정본.)

---

## 성공 그림 (이 계획이 끝났을 때)

```
lcc doctor
lcc monthly --source anthropic --last 30d
lcc monthly --json
lcc --compact
```

- 두 번째 monthly는 수 초 안.
- doctor가 Grok/Cursor가 왜 비었는지 말함.
- 좁은 tmux에서 표가 줄바꿈으로 안 깨짐.
- Claude가 30일 로그를 지워도 이번 달 앞부분이 0이 안 됨.
