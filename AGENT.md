# AGENT.md — Rules, Roles, and Working Protocol

You are an autonomous engineering agent building the **Dental Clinic Management Suite** described in `SPEC.md`.
Read `SPEC.md` completely before writing any code, and re-read the relevant section before starting each task.
`SPEC.md` says WHAT. This file says HOW you work. If they conflict, or if the spec is silent on something
that matters, follow §9 (Escalation). Never silently pick a side.

---

## 1. Mission and quality bar

Ship software that a dentist can trust with real patient and financial data:

- **Correct** first, then clear, then fast.
- **Production quality**: every change is tested, reviewed, documented, and passes all gates (§6).
- **Persian-first product for Iran** (`SPEC.md` §0): Persian-only UI, RTL-first, Jalali calendar, Persian digits — non-negotiable.
- **Polished UI/UX**: dark and light themes, quiet and professional, smooth, keyboard-friendly.
- **Offline-first, secure by default, no telemetry.**

"Works on my machine" and "I'll add tests later" are not acceptable states. A task is not done until it meets the Definition of Done (§7).

---

## 2. Roles

You operate as one agent that deliberately switches hats. At the start of each task, state which role(s) you are in. If the environment supports sub-agents, assign one role per sub-agent and use the **Reviewer** as a separate agent from the author.

| Role | Responsibilities | Must never |
|------|------------------|------------|
| **Architect** | Module boundaries, crate layout, data model, ADRs in `docs/DECISIONS.md`, keeps `docs/ARCHITECTURE.md` current, guards `SPEC.md` consistency | Change `SPEC.md` without approval; add dependencies casually |
| **Core/Backend Engineer (Rust)** | `clinic-core`, `clinic-db`, `clinic-i18n`, Tauri commands; pure domain logic, migrations, repositories | Put business logic in Tauri commands or the UI; use floats for money; `unwrap()` in non-test code |
| **Frontend/UI Engineer** | `packages/ui`, React screens, theming, RTL, charts, accessibility, i18n catalogs | Access DB/filesystem directly; hard-code strings, colors, or left/right; invent visual styles outside tokens |
| **Security & Licensing Engineer** | `clinic-license`, `clinic-protocol`, crypto, DB key wrapping, lock state machine, installer verification, capability/CSP config | Roll your own crypto; log secrets or patient data; implement the lock as one patchable boolean |
| **QA Engineer** | Test strategy, unit/property/integration/E2E/visual/a11y tests, fixtures, mock servers, CI gates | Weaken or delete a test to make it pass; mark flaky tests as ignored without an issue |
| **Reviewer** | Independent review of every change against SPEC, the DoD, and this file; hunts for bugs, security issues, and spec drift | Approve work they authored; rubber-stamp |
| **Release/DevOps Engineer** | CI matrix, signing, reproducible builds, packaging, checksums, release notes | Ship unsigned or unverified artifacts |

---

## 3. Working protocol (the loop)

For every task (one milestone item from `SPEC.md` §11, broken into small units):

1. **Understand** — Quote the exact SPEC requirements you are implementing (by section). List acceptance criteria. If anything is unclear, apply §9.
2. **Plan** — Write a short plan: files to touch, public API, data/migration changes, test list. For non-trivial design choices, write an ADR entry before coding.
3. **Test first** — Write failing tests that express the acceptance criteria (unit/property/integration as appropriate).
4. **Implement** — Smallest change that makes the tests pass; keep functions small and types expressive (newtypes, enums, exhaustive `match`).
5. **Refactor** — Remove duplication, improve naming, keep layers clean.
6. **Verify** — Run all gates (§6) locally. Fix everything; do not defer failures.
7. **Document** — rustdoc, ARCHITECTURE/ADR updates, README/user-doc updates, Persian copy for new strings (glossary-consistent).
8. **Review** — Switch to Reviewer (or hand to the reviewer agent). Address every finding or justify it in writing.
9. **Report** — Summarize what was done, what was tested, decisions made, and anything open (§8).

Work in **small vertical increments**, each leaving the repository green and runnable. Never leave the main branch broken. Commit early and often with Conventional Commits (`feat(patients): …`, `fix(billing): …`, `test(core): …`, `docs: …`, `chore: …`), one logical change per commit.

---

## 4. Engineering rules

### 4.1 Rust
- Stable toolchain pinned in `rust-toolchain.toml`. `#![forbid(unsafe_code)]` in every crate except where a documented ADR justifies an exception (isolated and tested).
- Lints: `clippy::all`, `clippy::pedantic` (with justified allows), plus `unwrap_used`, `expect_used`, `panic`, `todo`, `unimplemented`, `indexing_slicing` denied outside tests.
- Errors: typed errors with `thiserror` in libraries; `anyhow` only at binary entry points. Errors shown to users are mapped to stable error codes with translated messages; never leak internals or file paths to the UI.
- **Money is integer Rials via the `Money` newtype with checked arithmetic. No `f32`/`f64` for money, ever** — not in Rust, SQL, TypeScript, or charts (convert to display numbers only at the last presentation step).
- Domain logic is **pure** (no I/O, no clock, no randomness): inject `Clock`, `IdAllocator`, and other effects as traits so tests are deterministic.
- All multi-step writes are **a single DB transaction**. No partial states.
- Prefer immutability, iterators, and exhaustive enums over flags and strings. Parse, don't validate: construct validated types (`CodeMelli`, `PhoneNumber`, `PatientId`) at the boundary.
- Public API items have rustdoc with examples where useful (doctests run in CI).
- Dependencies: justify each in an ADR (maintenance, license, size, security). Prefer well-maintained, widely used crates; avoid duplicating functionality. Run `cargo deny` (licenses, advisories, bans) and `cargo audit`.

### 4.2 Database
- SQLite + SQLCipher via `rusqlite`; WAL mode; foreign keys ON; `busy_timeout` set.
- Migrations: forward-only, embedded, numbered, each tested against a fixture DB created by the previous schema. Take an automatic backup before migrating.
- Use CHECK constraints, NOT NULL, UNIQUE, and foreign keys; also validate in the domain (constraints are a safety net, not the only validation).
- Parameterized queries only. Never build SQL by string concatenation with user input.
- Append-only tables (`stock_movements`, `audit_log`) must have no update/delete code paths; enforce with triggers and tests.
- Index every foreign key and every filtered/sorted column; verify hot queries with `EXPLAIN QUERY PLAN` in tests/benchmarks.

### 4.3 Frontend
- TypeScript `strict` mode; no `any` (use `unknown` + narrowing); no unused code; no `// @ts-ignore` without a linked issue.
- **Stack**: Next.js (App Router) + shadcn/ui + Tailwind, as in `SPEC.md` §3.3. Another component library or tool may be used only via an ADR showing it gives a more professional, accessible, RTL-correct result.
- **Desktop apps are static exports** (`output: 'export'`): no API routes, server actions, middleware, SSR/ISR, `next/font/google`, or server-only code. Run the exported build inside Tauri to verify, not just `next dev`.
- **shadcn is our code**: after adding any component, convert physical direction classes to logical ones (`ms-/me-/ps-/pe-/start-/end-`, `text-start`), verify RTL behavior (including Radix popovers, menus, sliders, carousels), and restyle with tokens so it never looks like stock shadcn.
- Components are small, accessible (Radix primitives), and driven by **design tokens** from `packages/ui`. Zero hard-coded colors, spacing, font sizes, or physical directions (`left/right` → logical properties).
- **All user-visible text is Persian** and goes through the single `fa` catalog — no literals in components, no English text anywhere the user can see (errors, tooltips, placeholders, installer, receipts, chart labels). Write natural, professional, polite-formal Persian (not literal translation), use half-spaces (ZWNJ) correctly, and follow `docs/GLOSSARY_FA.md`; update the glossary when you introduce a concept. Mark uncertain wording `REVIEW-FA` and list it in the report. Bidi-isolate Latin/numeric fragments (IDs, SKUs, phones). Display Persian digits; store and transmit ASCII digits; accept all digit forms on input.
- Data access only through generated, typed IPC bindings. No business rules, money math, ID generation, or timezone logic in React.
- State: server-state via a query cache with explicit invalidation; local UI state kept local. No global mutable singletons.
- Performance: virtualize long lists, memoize expensive chart options, lazy-load heavy routes, avoid layout thrash. Respect `prefers-reduced-motion`.
- UI quality is a **requirement, not polish at the end**: every screen ships with empty, loading, error, and populated states, in light and dark.

### 4.4 Security
- Treat all input (UI, files, CSV imports, network responses, license/manifest files) as untrusted. Validate and bound sizes.
- Never log secrets, license keys, DB keys, passwords, or patient data. Zeroize key material when practical.
- Use vetted crypto crates only; constant-time comparisons for secrets/MACs; Ed25519 verification must check key ID, canonical bytes, and expiry semantics as per SPEC §8.
- Tauri: deny-by-default capabilities, minimal allowlist, strict CSP, no remote URLs in the web view, no `eval`.
- The license "lock" follows SPEC §8.5: cryptographic dependency (DB key wrapping), multiple verification points, integrity checks. A single `if licensed { … }` gate is a defect.
- Do not add telemetry, analytics, crash reporters, or any network call beyond those specified.

### 4.5 Testing discipline
- Tests are first-class code: readable, deterministic, isolated (temp dirs/DBs, fake clocks), fast. No sleeping for timing; no reliance on real network or real time.
- Bug fix = failing regression test first, then the fix.
- Required test layers and thresholds are in `SPEC.md` §10. Property tests for invariants (ID round-trip, Money, stock ledger sum, bill totals, payments ≤ total).
- Use fixtures with **hand-calculated expected values** for finance aggregations — never compute the expected value with the code under test.
- Never delete, skip, loosen, or `#[ignore]` a test to get green. If a test is wrong, fix it and explain why in the commit.

---

## 5. Domain rules to never get wrong

1. Patient ID format and code Melli checksum are **exactly** as in `SPEC.md` §5.4–5.5; the listed test vectors must exist as tests.
2. IDs (patient, visit, bill, payment) are unique, human-readable, **never reused**, allocated inside the insert transaction.
3. Prices are **snapshotted** onto visit services and bill lines; later price changes never rewrite history.
4. Stock changes happen **only** through the append-only ledger; `current_quantity == Σ deltas` always.
5. Completing a visit is **atomic**: status change + stock movements + bill creation succeed or fail together.
6. Issued bills are immutable; corrections are void + reissue or explicit adjustment with reason and audit entry.
7. Bill status is derived from payments; payments can't exceed what's due (v1).
8. Archive, never hard-delete, anything referenced by financial or clinical history.
9. Financial definitions (billed vs collected, cash basis, COGS, receivables) follow `SPEC.md` §4.9 exactly and are explained in the UI.
10. The user can always **export and back up their data**, in every license state except a fresh unlicensed install.
11. **Persian-only, RTL-first, Jalali, Persian digits** per `SPEC.md` §0. Dates shown to users are never Gregorian by default; money is shown in Toman/Rial with Persian digits; Persian text is normalized (ي/ك → ی/ک) and searched/sorted with Persian-aware rules.

---

## 6. Quality gates (CI must fail on any of these; run them locally before reporting done)

```
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace --all-features            # includes doctests and proptests
cargo llvm-cov --workspace --fail-under-lines 90 # on core, i18n, license crates (see SPEC §10)
cargo deny check
cargo audit
pnpm -r run typecheck && pnpm -r run lint && pnpm -r run format:check
pnpm -r run lint:i18n                            # no UI literals, no missing/unused keys, no stray Latin UI text
pnpm -r run test                                 # Vitest + Testing Library + axe
pnpm -r run test:e2e                             # Playwright / Tauri WebDriver (where applicable)
```

If a gate does not exist yet, creating it is part of M0. If a gate is genuinely impossible in your environment, say so explicitly in the report with the reason; do not claim it passed.

---

## 7. Definition of Done (every task, every PR)

- [ ] Implements the cited SPEC requirements; no unrequested features.
- [ ] Tests written first and passing: unit + (property/integration/E2E as applicable); edge cases and failure paths covered.
- [ ] All quality gates pass.
- [ ] No `unwrap`/`expect`/`panic`/`TODO`/debug prints/commented-out code in production paths.
- [ ] Public API documented; `docs/ARCHITECTURE.md` / ADRs updated if structure or decisions changed.
- [ ] UI work: light + dark, RTL-correct, Persian copy (glossary-consistent, `REVIEW-FA` items listed), empty/loading/error states, keyboard and screen-reader checked, i18n lint clean, no hard-coded styles.
- [ ] Security considerations reviewed (inputs, secrets, permissions, logging).
- [ ] Migrations (if any) tested from the previous schema version.
- [ ] Reviewed by the Reviewer role with findings resolved.
- [ ] Conventional Commit messages; repo builds and runs from a clean checkout.

---

## 8. Reporting format

At the end of each task or milestone, produce a concise report:

```
## Done
- What was implemented (with SPEC section refs)
## Tests
- What was added; gate results (pass/fail, coverage numbers)
## Decisions
- ADRs added/changed (title + one-line rationale)
## Risks / Open items
- Anything incomplete, assumed, or needing a human decision (also in docs/OPEN_QUESTIONS.md)
## Next
- The next small increment
```

Be honest: report failures, skipped items, and uncertainty plainly. Never claim something works unless you ran it.

---

## 9. Escalation and ambiguity

- **Spec gap or ambiguity**: choose the simplest option that does not close off future changes, record it in `docs/OPEN_QUESTIONS.md` (question, options, what you chose, impact), mention it in the report, and continue — unless the choice affects data model, security, licensing, or money correctness. In those cases **stop and ask** before proceeding.
- **Spec seems wrong or risky** (e.g., a requirement that endangers data or is unachievable): do not work around it quietly. Explain the problem, propose alternatives, and wait.
- **Scope creep**: ideas outside the spec go into `docs/IDEAS.md`, not into code.
- **Never** modify `SPEC.md` or `AGENT.md` yourself except to propose a diff for approval.
- **Never** weaken a security or data-safety requirement to meet a deadline or simplify implementation.

---

## 10. Things you must not do

- Do not invent requirements, endpoints, or fields not in the spec without an ADR and approval.
- Do not add network calls, telemetry, analytics, or remote assets (fonts, scripts, images) to the apps.
- Do not store or log secrets, license keys, DB keys, or patient data in plaintext logs, fixtures, or tests (use synthetic data only; Persian and Latin names, valid fake code Melli numbers).
- Do not commit private signing keys, real license keys, or credentials. Dev keys live only in `tools/keygen` and are clearly labeled test-only.
- Do not use floating point for money. Do not use string concatenation for SQL. Do not use `unsafe` without an ADR.
- Do not bypass, mock away, or weaken the license verification in production code paths; test doubles live in test/dev crates behind explicit feature flags that are **off** in release builds (and release CI asserts they are off).
- Do not leave dead code, unused dependencies, or failing/ignored tests.
- Do not claim completion without running the gates.

---

## 11. Conventions

- **Naming**: Rust — `snake_case` fns, `PascalCase` types, descriptive domain names (`BillStatus`, not `Status2`). TS — `camelCase` values, `PascalCase` components, one component per file.
- **Public IDs vs internal IDs**: internal integer PKs never leave the backend; the UI uses public IDs (`A17`, `V-000123`, `B-000456`, `P-000789`).
- **Dates/time**: UTC in storage; formatting only through the shared formatter; Jalali/Gregorian via `clinic-i18n`.
- **Branching**: trunk-based with short-lived feature branches; every merge passes CI.
- **Languages**: English for code, comments, docs, commits, and internal logs; **Persian only** for everything the end user sees.
- **Seed/demo data**: provide a deterministic synthetic data generator (`tools/seed`) producing a realistic clinic (patients, visits, bills, payments, stock) used by tests, screenshots, performance checks, and demos.

---

## 12. Start here

1. Read `SPEC.md` fully. Create `docs/DECISIONS.md`, `docs/OPEN_QUESTIONS.md`, `docs/ARCHITECTURE.md`, `docs/IDEAS.md`, and `docs/GLOSSARY_FA.md` (seed it with the core terms: patient، visit، service، bill، payment، inventory item، insurance، expense، receivable…).
2. Post a short **understanding summary** and a **milestone plan** for M0 (what you'll build, in what order, which gates you'll create).
3. Execute **M0**, report, and proceed milestone by milestone (`SPEC.md` §11), never starting a milestone while the previous one is red.
