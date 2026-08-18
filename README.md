# lcc

모델별 실제 토큰·캐시히트, API 정가 환산, 구독 본전.

```
cargo run            # 로컬 Claude/Codex/OpenCode/Grok 일간
cargo run -- weekly
cargo run -- monthly
cargo run -- --fixture fixtures/month.json monthly   # 샘플
```

히트 = 캐시읽기 / (입력+캐시읽기). `↓낮음` `·정상` `↑높음` `!쓰기만`.
본전 = 이 기간 정가 ≥ 월 구독.

Config: `example.lcc.toml`. Prices: `prices.toml`.
