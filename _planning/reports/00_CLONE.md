# 00_CLONE — vendor shallow clones

Date: 2026-08-18
Parent repo: `/Users/mksong/Documents/llm_cost_checker` (`git init` only; no commit)
Clone flags: `git clone --depth 1` (no fork, no remote add, vendor trees unmodified)

## Summary

| dest | remote | HEAD | branch | size |
| --- | --- | --- | --- | --- |
| `vendor/ccusage` | https://github.com/ccusage/ccusage.git | `60272eab3c9174485cbc0c5a21980d352db30bbf` | main | 17M |
| `vendor/AIUsage` | https://github.com/sylearn/AIUsage.git | `1894ccb222de6196e51ac1db2954fa80e02fba5b` | main | 28M |
| `vendor/llm-token-tracker` | https://github.com/wn01011/llm-token-tracker.git | `263ec2ff311f10315089c07e17e74677c44af7d7` | main | 508K |
| `vendor/tokscale` | https://github.com/junhoyeo/tokscale.git | `72a8ea0fba5249a8163c46e3bdd961b20e6477c5` | main | 49M |

`.gitignore` contains: `vendor/`, `node_modules/`, `target/`, `.env`, `*.log`

---

## vendor/ccusage

- remote: https://github.com/ccusage/ccusage.git
- HEAD: `60272eab3c9174485cbc0c5a21980d352db30bbf`
- default branch: `main` (origin/HEAD → origin/main)
- disk: 17M (`du -sh`)
- shallow: yes (`--depth 1`, grafted)
- likely language: TypeScript / JS (pnpm monorepo)
- likely entry files:
  - `vendor/ccusage/package.json` (workspace root, `apps/*`, `packages/*`)
  - `vendor/ccusage/apps/ccusage/package.json` (`bin.ccusage` → `./src/cli.js`)
  - `vendor/ccusage/apps/ccusage/src/cli.js`

Top-level (first 10 non-dot):

1. AGENTS.md
2. CLAUDE.md
3. CONTRIBUTING.md
4. LICENSE
5. README.md
6. apps
7. ccusage.example.json
8. default.nix
9. docs
10. flake.lock

---

## vendor/AIUsage

- remote: https://github.com/sylearn/AIUsage.git
- HEAD: `1894ccb222de6196e51ac1db2954fa80e02fba5b`
- default branch: `main` (origin/HEAD → origin/main)
- disk: 28M (`du -sh`)
- shallow: yes (`--depth 1`, grafted)
- likely language: Swift (Xcode app) + Swift Package backend
- likely entry files:
  - `vendor/AIUsage/AIUsage.xcodeproj`
  - `vendor/AIUsage/AIUsage/AIUsageApp.swift`
  - `vendor/AIUsage/QuotaBackend/Package.swift`
  - `vendor/AIUsage/QuotaBackend/Sources/QuotaServer/main.swift`

Top-level (first 10 non-dot):

1. AIUsage
2. AIUsage.xcodeproj
3. LICENSE
4. QuotaBackend
5. README.md
6. README.zh-CN.md
7. THIRD_PARTY_NOTICES.md
8. appcast.xml
9. docs
10. scripts

---

## vendor/llm-token-tracker

- remote: https://github.com/wn01011/llm-token-tracker.git
- HEAD: `263ec2ff311f10315089c07e17e74677c44af7d7`
- default branch: `main` (origin/HEAD → origin/main)
- disk: 508K (`du -sh`)
- shallow: yes (`--depth 1`, grafted)
- likely language: TypeScript
- likely entry files:
  - `vendor/llm-token-tracker/package.json` (`main` → `dist/index.js`, `bin` → `./dist/mcp-server.js`)
  - `vendor/llm-token-tracker/src/index.ts`
  - `vendor/llm-token-tracker/src/mcp-server.ts`

Top-level (first 10 non-dot):

1. CHANGELOG.md
2. LICENSE
3. README.md
4. examples
5. glama.json
6. package-lock.json
7. package.json
8. src
9. tsconfig.examples.json
10. tsconfig.json

---

## vendor/tokscale

- remote: https://github.com/junhoyeo/tokscale.git
- HEAD: `72a8ea0fba5249a8163c46e3bdd961b20e6477c5`
- default branch: `main` (origin/HEAD → origin/main)
- disk: 49M (`du -sh`)
- shallow: yes (`--depth 1`, grafted)
- likely language: Rust workspace + JS/TS packages
- likely entry files:
  - `vendor/tokscale/Cargo.toml` (workspace: `crates/tokscale-core`, `crates/tokscale-cli`)
  - `vendor/tokscale/crates/tokscale-cli/src/main.rs`
  - `vendor/tokscale/package.json` (workspace `packages/*`)
  - `vendor/tokscale/Makefile`

Top-level (first 10 non-dot):

1. AGENTS.md
2. CONTRIBUTING.md
3. Cargo.lock
4. Cargo.toml
5. DESIGN.md
6. Dockerfile
7. Dockerfile.tui
8. LICENSE
9. Makefile
10. README.ja.md

---

## Paths for RE workers

- `/Users/mksong/Documents/llm_cost_checker/vendor/ccusage`
- `/Users/mksong/Documents/llm_cost_checker/vendor/AIUsage`
- `/Users/mksong/Documents/llm_cost_checker/vendor/llm-token-tracker`
- `/Users/mksong/Documents/llm_cost_checker/vendor/tokscale`

Not done: code analysis, fork, vendor edits, installs, commits.
