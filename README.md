# lcc

모델별 실제 토큰·캐시히트, API 정가 환산, 구독 본전.

```
curl -fsSL https://github.com/mingksong/lcc/releases/latest/download/install.sh | sh
lcc doctor
lcc monthly
```

바이너리는 `~/.local/bin/lcc` (`LCC_INSTALL_DIR`로 바꿀 수 있음). PATH에 없으면 설치 스크립트가 넣을 한 줄을 찍어 준다. rustc 불필요. Windows는 거절.

## 설정

`example.lcc.toml`을 `~/.config/lcc/lcc.toml`로 복사하거나 `--config`로 경로를 넘긴다.

기본 월정액: Claude Code / Codex / Cursor $200, OpenCode $10, Grok $300. `accounts`는 좌석 수.

## Cursor

공식 usage CSV가 있으면 제조사 행이 나온다.

- `--cursor-csv PATH`
- 환경변수 `CURSOR_CSV`
- 없으면 `~/.config/tokscale/cursor-cache/usage*.csv`

없으면 빈 칸. HTTP·쿠키 없음.

## 명령

```
lcc --help
```

- `daily` / `weekly` / `monthly` — 일·주·월
- `doctor` — 소스 경로와 파일 수
- `blocks` — Claude 5시간 창 스냅샷
- `--since` `--until` `--last 7d|30d` — 기간
- `--source` / `--vendor` — 제조사
- `--timezone` — IANA 타임존
- `--breakdown` — 모델 행
- `--json` / `--compact` / `--no-color`
- `--watch N` — N초마다 다시 그림 (기본 아님)

히트 = 캐시읽기 / (입력+캐시읽기). `↓낮음` `·정상` `↑높음` `!쓰기만`.
본전 = 이 기간 정가 ≥ 월 구독.

## 개발자

```
cargo run
cargo run -- weekly
cargo run -- monthly
cargo run -- --fixture fixtures/month.json monthly
cargo install --git https://github.com/mingksong/lcc --locked
```

MIT. https://github.com/mingksong/lcc
