# ORDER 20 — CLI usage-tracker UX research

작업 전에 읽어라:
- `/Users/mksong/Documents/llm_cost_checker/_planning/BRIEF.md`
- `/Users/mksong/Documents/llm_cost_checker/README.md`
- `/Users/mksong/Documents/llm_cost_checker/src/report.rs` (지금 우리 화면: 제조사별·모델별·주별·본전)
- `/Users/mksong/Documents/llm_cost_checker/src/main.rs`

코드를 수정하지 마라. 구현하지 마라. vendor 안을 고치지 마라.

## 정확한 질문

구독제 코딩에이전트 **토큰/비용 CLI** 중에서, 우리가 웹 UI를 만들지 않고도 터미널에서 훔칠 수 있는 사용성·화면 개선은 무엇인가?
각 후보에 대해 found / not_found / inconclusive.

## 이 답이 먹이는 결정

다음 스프린트에 넣을 UX 백로그 (우선순위).

## 조사 대상 (최소)

이미 클론됨 (읽기만):
- `vendor/ccusage` — 특히 README, docs/guide, rust/crates/ccusage-terminal
- `vendor/tokscale` — README, CLI help/docs, 테이블 컬럼 문서
- `vendor/AIUsage` — docs (앱이지만 정보구조만)

추가로 웹/깃허브에서 같은 일(로컬 세션 읽고 일·주·월 비용)을 하는 CLI를 **최소 5개** 더 찾아라.
예 후보(확정 아님): aiserve, claude-usage, ccusage siblings (codex-usage 등), opencode usage 명령, cursor usage, nlm, llm-price, aicost.

우리 v1 범위: Claude Code, Codex, OpenCode, Cursor, Grok. Kilo/Kiro/Hermes/Qwen은 제외 백로그.

## 산출물

아래 경로 **하나만** 써라 (발주 메시지에 적힌 파일).

필수 절:
1. 도구 목록 표: 이름, 레포/사이트, 터미널인지 앱인지, 어떤 소스를 읽나, 라이선스
2. 화면/정보구조: 기본 명령, 일·주·월, 제조사/모델 묶음, 캐시 표시, 구독 대비
3. **우리가 가져올 법한 UX** 8–15개. 각 항목:
   - 한 줄 제안
   - 어느 도구에서 봤는지
   - 왜 우리(구독제·로컬 CLI·웹 없음)에 맞는지
   - 비용(구현 작/중/대)
4. **가져오지 말 것** (리더보드, 프록시, 계정 쿠키, 무거운 TUI)
5. 로딩/대용량 JSONL 사용성 (프로그레스, 캐시, 증분)
6. NOT_CHECKED

포인터 없는 주장은 추측으로 적어라. 스크린샷 URL은 있어도 되고, 없어도 된다.

## 비범위

- 우리 코드 수정, 새 의존성, vendor 수정
- Cursor/Kilo/Kiro 어댑터 구현
- 웹 대시보드 설계

## 예산

- 최대 35 파일 + 웹 검색 10회.
- 턴: 조사만. 완료 조건은 산출물 파일.

## 자율

- 총괄에게 우선순위를 묻지 마라. 표에 P1/P2/P3만 매겨라.
- 우리 현재 화면에 이미 있는 것(제조사 묶음, k/M/B, 본전 화살표, 캐시히트)은 “이미 있음”으로 표시하고 중복 제안하지 마라.

## 완료 보고 (worker_done body — 이 스키마만)

```
STATUS      found | not_found | inconclusive
ANSWER      5줄 이하 (가져올 UX 상위 3개만)
EVIDENCE    산출물 절대경로
CONFIDENCE  high | medium | low
NOT_CHECKED 범위 안이었지만 보지 않은 것 (없으면 "없음")
```
