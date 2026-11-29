# WORKER_RULES.md — Read this BEFORE every task

## Source of Truth
- SPEC.md = WHAT to build. AGENT.md = HOW to work. This file = distilled rules for workers.
- Read WORKER_RULES.md + ONLY the SPEC sections cited in your brief. Nothing else.

## Persian / Locale (SPEC §0) — NON-NEGOTIABLE
- Every user-facing string is Persian, in the `fa` i18n catalog. No string literals in components.
- RTL-first: use Tailwind logical classes (`ms-`, `me-`, `ps-`, `pe-`, `start-`, `end-`, `text-start`). Never `ml-`, `mr-`, `pl-`, `pr-`, `left-`, `right-`.
- Jalali calendar everywhere (no Gregorian in UI). Week starts Saturday.
- Display Persian digits (۰–۹). Store/transmit ASCII. Accept all digit forms on input.
- Currency in integer Rials (i64). Display as Toman or Rial per settings with Persian thousands separator `٬`.
- Normalize Arabic ي/ك → Persian ی/ک on input. Use ZWNJ correctly in copy.
- Mark uncertain Persian wording `// REVIEW-FA` and list in report.

## Rust Rules (AGENT §4.1)
- `#![forbid(unsafe_code)]` in every crate (except documented ADR exception).
- Lints: deny `clippy::all`, `clippy::pedantic`, `unwrap_used`, `expect_used`, `panic`, `todo`, `unimplemented`, `indexing_slicing` — in non-test code only.
- Errors: `thiserror` in libraries. `anyhow` only at binary entry points (main/commands).
- **Money = `Money` newtype, integer Rials, checked arithmetic. No f32/f64 for money anywhere.**
- Domain logic is PURE (no I/O, no clock, no randomness). Inject `Clock`, `IdAllocator` as traits.
- All multi-step writes = one DB transaction. No partial states.
- Run `cargo fmt --all -- --check` and `cargo clippy --workspace --all-targets --all-features -- -D warnings` before reporting done.

## Database Rules (AGENT §4.2)
- SQLite + SQLCipher via `rusqlite`; WAL mode; foreign keys ON; `busy_timeout` set.
- Migrations: forward-only, embedded, numbered.
- Parameterized queries ONLY. No string concatenation with user input.
- `stock_movements` and `audit_log` are append-only: no UPDATE/DELETE code paths.
- Index every foreign key and every filtered/sorted column.

## Frontend Rules (AGENT §4.3)
- TypeScript strict mode. No `any`. No `// @ts-ignore`.
- Next.js static export (`output: 'export'`). No API routes, server actions, SSR, `next/font/google`.
- shadcn/ui components live in `packages/ui` and are RTL-corrected (we own the code).
- `dir="rtl"` and `lang="fa"` at root. Radix `DirectionProvider` configured.
- No business logic, money math, or ID generation in React.
- Run `pnpm -r run typecheck && pnpm -r run lint && pnpm -r run lint:i18n` before reporting done.

## Testing (AGENT §4.5, SPEC §10)
- Tests FIRST (failing tests → implement → green).
- 90%+ line coverage on `clinic-core`, `clinic-i18n`, `clinic-license`.
- Property tests for: ID round-trip, Money arithmetic, stock ledger invariant, bill totals, payments ≤ total.
- Use hand-calculated expected values in finance fixtures — never compute expected from code under test.
- No `#[ignore]`, no deleted tests, no loosened assertions.

## Security (AGENT §4.4)
- No secrets, license keys, DB keys, or patient data in logs, fixtures, or tests (use synthetic data).
- No new network calls beyond what SPEC §5.6 allows.
- Tauri: deny-by-default capabilities, strict CSP.

## No New Dependencies
Do NOT add any crate or npm package not already in Cargo.toml/package.json without asking the Orchestrator first.

## Process
- Compact report: max 15 lines. Files changed + commands run + results + open issues. No narration, no pasted code.
- Conventional commits: `feat(scope): …`, `fix(scope): …`, `test(scope): …`, `chore: …`
- Task is NOT DONE until all relevant gates pass and you have shown the output.
