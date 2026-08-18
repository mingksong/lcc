# CLI usage-tracker UX 조사

조사일: 2026-08-18. 범위는 로컬 세션을 읽는 구독제 코딩 에이전트 CLI이며, 웹 UI·프록시·계정 관리는 제외했다.

## 결론

다음 스프린트 P1은 `기간/소스 필터`, `소스별 상태·데이터 신선도`, `정가의 산출 근거`다. 현재 lcc는 제조사/모델별 표, 캐시히트, 일·주·월 표, 구독 본전 화살표를 이미 제공하므로 그 항목은 중복 제안하지 않는다. 큰 JSONL에서는 스트리밍 + 파일 단위 증분 캐시를 먼저 만들고, 진행 표시는 stderr에만 낸다.

## 도구 목록

| 도구 | 레포/사이트 | 표면 | 읽는 소스 | 라이선스 |
| --- | --- | --- | --- | --- |
| ccusage | [ccusage/ccusage](https://github.com/ccusage/ccusage), 로컬 `vendor/ccusage` | 터미널 CLI | Claude Code JSONL, Codex 세션, OpenCode 등 감지 가능한 로컬 기록 | MIT |
| Tokscale | [junhoyeo/tokscale](https://github.com/junhoyeo/tokscale), 로컬 `vendor/tokscale` | CLI + 무거운 TUI/웹 | Claude JSONL, Codex JSONL, OpenCode SQLite; Cursor는 웹 export CSV 캐시 | MIT |
| AIUsage | [sylearn/AIUsage](https://github.com/sylearn/AIUsage), 로컬 `vendor/AIUsage` | macOS 앱 | Claude/Codex 프록시 archive, non-proxy Codex 세션, OpenCode 로컬 ledger | Apache-2.0 |
| codex-usage | [hashmil/codex-usage](https://github.com/hashmil/codex-usage) | 터미널 CLI | `~/.codex/sessions`, `~/.codex/archived_sessions` JSONL; session id 중복 제거 | MIT |
| opencode-usage | [gaboe/opencode-usage](https://github.com/gaboe/opencode-usage) | CLI + Commander 웹 | `~/.local/share/opencode/opencode.db` | MIT (README 표기; LICENSE 파일은 이번 조사에서 재확인 못함) |
| codex-usage | [qianhaoq/codex-usage](https://github.com/qianhaoq/codex-usage) | 터미널 CLI | `~/.codex/state_5.sqlite`, rate-limit용 최근 JSONL | MIT |
| Codex-Usage | [MacSteini/Codex-Usage](https://github.com/MacSteini/Codex-Usage) | 터미널 CLI/대화형 메뉴 | 로컬 Codex JSONL; 선택 시 온라인 사용량/관리 API | 라이선스 이번 조사에서 확인 못함 |
| cdxusage | [Krablante/cdxusage](https://github.com/Krablante/cdxusage) | 터미널 CLI | 로컬 Codex JSONL을 스트리밍하고 파일 요약 캐시 | MIT |

외부 후보 5개 이상을 확인했다. 이 중 lcc의 원칙(로컬·읽기 전용·구독 정가 환산)에 직접 맞는 것은 hashmil/codex-usage, gaboe/opencode-usage, qianhaoq/codex-usage, cdxusage다. MacSteini/Codex-Usage는 로컬 모드는 참고할 수 있으나 온라인/키 기반 모드는 비범위다.

## 화면·정보구조 비교

| 관찰 | found / not_found / inconclusive | 근거와 lcc 판단 |
| --- | --- | --- |
| 기본 명령에서 일별 결과 | found | ccusage와 opencode-usage가 기본 일별 표를 낸다. lcc도 이미 기본 일간이다. |
| 명시적 일·주·월 명령 | found | ccusage와 hashmil/codex-usage가 일·주·월/롤링 기간을 제공한다. lcc는 이미 `daily`, `weekly`, `monthly`다. |
| 제조사/모델 묶음 | found | ccusage 통합 리포트와 Tokscale client filter가 제공한다. lcc는 이미 제조사별·모델별 표가 있다. |
| 입력/출력/캐시 분리 | found | ccusage, Tokscale, hashmil/codex-usage, cdxusage가 cache를 분리한다. lcc도 이미 캐시 읽기/쓰기를 표시한다. |
| 캐시·중복·신선도 표시 | found | cdxusage는 compact per-file cache와 JSONL 중복 제거를 명시한다. Tokscale은 Cursor export cache를 사용한다. lcc 화면에는 스캔/캐시 신선도 표기가 없다. |
| 구독 대비 | found | Tokscale은 실시간 구독 quota/재설정 시점을 표시한다. 다만 API 정가와 월 구독료의 본전 비교는 lcc가 이미 더 직접적이다. |
| 비용의 출처 구분 | found | ccusage는 원장 `costUSD`와 현재 가격표 계산을 `auto/calculate/display`로 구분한다. lcc는 현재 정가 환산만 보인다. |
| 대형 이력의 진행/증분 스캔 | found | cdxusage는 스트리밍·파일 요약 캐시·작은 메모리를 명시한다. 진행 문구의 실제 화면은 이번 조사에서 inconclusive. |
| Cursor의 순수 로컬 토큰 ledger | not_found | Tokscale도 Cursor usage는 웹 export CSV만 신뢰하고 desktop DB를 ledger로 쓰지 않는다. lcc의 Cursor 예외를 유지해야 한다. |

## 가져올 법한 UX 백로그

| 우선 | 제안 | 판정 | 본 도구 | 왜 구독제·로컬 CLI에 맞나 | 비용 |
| --- | --- | --- | --- | --- | --- |
| P1 | `--since`, `--until`, `--last 7d/30d`로 현재 표의 기간만 바꾼다. | found | ccusage, hashmil/codex-usage, opencode-usage | `today`는 빠르게 보고, 월 구독 본전은 달력 월·사용 분석은 롤링 기간으로 바로 전환할 수 있다. 별도 화면이 필요 없다. | 중 |
| P1 | `--source claude,codex,opencode,cursor` 필터와 기본 전체 집계를 둔다. | found | ccusage source-focused 명령, Tokscale `--client` | 전체 합계와 구독 귀속을 잃지 않으면서 한 공급자의 이상치를 좁혀 볼 수 있다. | 작 |
| P1 | 출력 첫 줄에 `소스 3/4 · 변경 파일 12 · 캐시 재사용 97% · 마지막 기록 14:32` 같은 스캔 요약을 낸다. | found | cdxusage 파일 요약 캐시, Tokscale Cursor cache | 숫자가 오래된 로컬 기록인지 사용자가 즉시 판단한다. `정가`가 실시간 청구서가 아니라는 점도 화면에서 자연스럽게 보인다. | 중 |
| P1 | 각 소스를 `읽음 / 기록 없음 / 경로 없음 / 일부 오류`로 표기하고, 없는 경우 예상 경로 힌트를 한 줄 준다. | found | ccusage의 local-record 요건과 source별 탐지, MacSteini `doctor` | 한 어댑터 실패가 전체 보고를 막지 않으며, BRIEF의 빈 값+경로 힌트 성공 기준과 맞는다. | 작 |
| P1 | 정가 셀에 `원장값`, `가격표 환산`, `모델 가격 없음`의 짧은 출처 표기를 추가한다. | found | ccusage cost modes | 구독제 사용자가 API 환산을 실제 청구액으로 오해하지 않게 하고, 신뢰 가능한 비교를 만든다. | 중 |
| P2 | 터미널 폭이 좁으면 `--compact` 또는 자동 압축: 모델명/정가/총 토큰만 남기고 자세한 토큰 열은 `--detail`로 보낸다. | found | ccusage responsive/compact table, hashmil/codex-usage width-aware tables | 웹 없이도 노트북 분할 터미널과 SSH에서 핵심 결론을 읽을 수 있다. | 작 |
| P2 | 모든 기간에 IANA timezone을 명시·설정 가능하게 하고, 표 제목에도 적용 timezone을 적는다. | found | ccusage `--timezone`, Tokscale bucket timezone | 자정 근처 사용량과 주/월 귀속이 틀어지는 것을 막는다. 현재 사용자의 Asia/Seoul 환경에도 직접 맞는다. | 작 |
| P2 | 안정적인 `--json`을 표와 동등한 출력 계약으로 둔다. 진행은 stderr로 보내고 JSON stdout은 깨지지 않게 한다. | found | ccusage, hashmil/codex-usage, opencode-usage | cron·스프레드시트·개인 스크립트가 UI를 파싱하지 않아도 된다. 웹 대시보드를 만들지 않는 대신이다. | 중 |
| P2 | `--breakdown model`은 기간 행 아래에 모델 세부 행을 펼치고, 기본 표는 지금처럼 모델별 표를 유지한다. | found | ccusage weekly/monthly `--breakdown` | 제조사 합계에서 큰 비용/토큰 모델을 한 명령 안에서 추적할 수 있다. 기본 화면을 더 넓히지 않는다. | 중 |
| P3 | `--top-sessions 10`을 보조 명령으로 제공해 큰 세션만 날짜·모델·토큰·정가로 보인다. | found | hashmil/codex-usage session group/limit, cdxusage per-session | 본 화면은 유지하면서 급증 원인을 대화 단위로 확인한다. 지원하는 로컬 session id가 있을 때만 노출한다. | 중 |
| P3 | `--watch 10s`는 증분 캐시가 안정된 뒤에만 추가하고, 기본 명령에는 넣지 않는다. | found | opencode-usage watch | 긴 코딩 세션의 변화량 확인에는 유용하지만, 구독 본전 리포트의 기본 경로에는 불필요한 지속 스캔이다. | 중 |
| P3 | `--no-color`와 고정 폭/색상 자동 감지를 제공한다. | found | MacSteini/Codex-Usage, ccusage | 복사·로그·CI와 일반 터미널의 가독성을 동시에 지킨다. | 작 |

## 가져오지 말 것

- **리더보드·공개 제출·autosubmit**: Tokscale의 사회적 기능은 개인 구독제 장부와 무관하고 사용량 공개 위험만 만든다.
- **프록시·트래픽 가로채기·상류 모델 라우팅**: AIUsage의 프록시 기능은 계측 경로를 바꾸며 v1의 로컬 읽기 전용 원칙을 깬다.
- **계정 쿠키·OAuth import·비공식 online usage/reset 조회**: Tokscale Cursor 로그인, MacSteini 온라인 모드는 인증 정보와 외부 상태에 의존한다. Cursor의 공식 export CSV sync 예외만 BRIEF대로 최소화한다.
- **무거운 Ratatui TUI, 그래프, 분 단위 탭**: Tokscale의 탐색 기능은 유용하지만 lcc의 한 번 실행해 읽는 표보다 비용과 표면이 크다.
- **추정 토큰을 실제 기록처럼 표시**: ccusage의 source-support 원칙처럼 timestamp·model·token count가 없는 transcript는 비용/토큰 집계에 넣지 않는다.

## 로딩·대용량 JSONL 사용성

1. `stderr`에만 짧은 단계 진행을 낸다: `Claude JSONL 42/214`, `Codex 8/20`, `OpenCode DB`, `Cursor cache`. `--json`에서는 기본 무음이며 `--progress`에서만 표시한다.
2. 파일별로 canonical path, size, mtime, parser/schema version, 마지막 offset/요약을 캐시한다. 바뀐 파일만 다시 스트리밍하고, 삭제·이동 파일의 캐시 항목은 다음 성공 스캔에서 제거한다.
3. JSONL을 전부 메모리에 올리지 않는다. 한 줄씩 parse→집계하고, Codex active/archive 같은 중복은 안정 session id와 event/turn key로 제거한다. cdxusage의 스트리밍·compact per-file summary가 직접적인 참고다.
4. 종료 시 `스캔 0.8s (변경 12, 재사용 202, 건너뜀 3)`와 캐시 경로/나이를 표시한다. 사용자 데이터 본문·prompt·credential은 출력하지 않는다.
5. 한 source의 손상 파일은 경고와 개수만 남기고 나머지 source를 렌더한다. cache가 오래됐거나 Cursor export가 오래됐으면 `stale`를 별도 표기한다.

## 근거 포인터

- 로컬: `vendor/ccusage/README.md`, `docs/guide/{weekly-reports,monthly-reports,cost-modes,source-support-qa}.md`; `vendor/tokscale/README.md`; `vendor/AIUsage/README.md`.
- 현재 lcc: `src/main.rs`, `src/report.rs`의 제조사별·모델별·기간별·구독 본전 출력.
- 외부: [hashmil/codex-usage](https://github.com/hashmil/codex-usage), [gaboe/opencode-usage](https://github.com/gaboe/opencode-usage), [qianhaoq/codex-usage](https://github.com/qianhaoq/codex-usage), [MacSteini/Codex-Usage](https://github.com/MacSteini/Codex-Usage), [Krablante/cdxusage](https://github.com/Krablante/cdxusage).

## NOT_CHECKED

- 각 외부 도구를 로컬의 실제 대형 session archive에 설치·실행해 속도, 진행 표시, 손상 로그 복구를 재현하지 않았다.
- opencode-usage와 MacSteini/Codex-Usage의 repository license file은 웹에서 재검증하지 못했다.
- Cursor export API의 안정성·인증 최소화는 구현 시 별도로 검증해야 한다.
