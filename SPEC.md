# SPEC.md — Dental Clinic Management Suite

> This document is the single source of truth for WHAT is being built.
> `AGENT.md` defines HOW the agent works. If the two conflict, stop and ask.
> Keywords **MUST**, **SHOULD**, **MAY** follow RFC 2119. Anything not specified here is not required:
> do not invent features. If something is ambiguous, record it in `docs/OPEN_QUESTIONS.md` and choose the
> simplest option that does not close off future changes.

---

## 0. Language and locale — NON-NEGOTIABLE

**The software is Persian (فارسی) and is for use in Iran.** This overrides anything elsewhere that suggests otherwise.

1. **Persian-only UI in v1.** Every end-user-facing surface is in Persian: Clinic App, Installer Wizard, lock/license screens, validation messages, errors, notifications, toasts, empty states, receipts and printed documents, PDF/CSV exports (headers and labels), chart titles/axes/tooltips, and (later) the landing page and customer portal. **No English UI text may leak through** — not in errors, tooltips, placeholders, window titles, or installer dialogs. English is used only for code, comments, docs, commit messages, and internal logs.
2. **RTL-first, not RTL-adapted.** Layouts are designed for right-to-left from the start (CSS logical properties, mirrored icons where directional, RTL charts and tables, RTL printouts). Latin/numeric fragments embedded in Persian text (IDs like `A17`, `B-000456`, SKUs, phone numbers, emails) MUST be bidi-isolated so they render correctly (`<bdi>`/`dir="auto"`/`unicode-bidi: isolate`).
3. **Persian digits by default** for display (۰۱۲۳۴۵۶۷۸۹), including dates, money, IDs' numeric parts, charts, and receipts. Storage, IPC, database, and machine-readable exports use ASCII digits. **All input accepts Persian, Arabic-Indic, and Latin digits** and normalizes to ASCII.
4. **Jalali (Solar Hijri) calendar everywhere** with Persian month and weekday names; the week starts on **Saturday**; working days are configurable (default Saturday–Wednesday plus optional Thursday half-day; Friday off). Gregorian is only an optional secondary display in Settings (storage is always UTC/Gregorian instants).
5. **Currency**: display in **Toman or Rial** (Settings), Persian digits with Persian thousands separators (`٬`), unit label in Persian (تومان / ریال). Format via `Intl` with `fa-IR` plus the shared formatter in `clinic-i18n`.
6. **Text handling**: normalize Arabic `ي`/`ك` to Persian `ی`/`ک` on input; preserve and correctly use the half-space (ZWNJ, «نیم‌فاصله») in UI copy and data; search is insensitive to ي/ی, ك/ک, diacritics, ZWNJ, and digit form; name sorting uses Persian collation (ICU `fa`), not byte order.
7. **Typography**: bundle **Vazirmatn** (or an equally high-quality open-licensed Persian font) locally; correct line-height for Persian script; Latin fallback only for isolated Latin fragments. PDFs/receipts embed the Persian font with correct shaping and RTL layout (verify with real rendered output, not just string checks).
8. **Copy quality**: natural, professional, polite-formal Persian (خطاب با «شما»), written the way a Persian-speaking clinic professional would say it — **not literal translation, not machine-sounding**. Use correct dental/clinic/finance terminology, kept consistent through **`docs/GLOSSARY_FA.md`** (English concept → approved Persian term), created in M0 and updated whenever a new concept appears. Mark any wording the agent is unsure about with a `// REVIEW-FA` marker in the catalog and list them in the milestone report for native review.
9. **Architecture**: all strings live in a single Persian catalog (`fa`) behind the i18n layer, with **no string literals in components**. This keeps future languages possible, but **no other language is built, shipped, or tested in v1**.
10. **Enforcement**: CI includes an i18n lint (no user-facing literals outside the catalog, no missing keys, no unused keys) and an E2E check that fails if Latin-script UI text appears outside an explicit allowlist (e.g. brand name, IDs, units like `ml`).
11. **Brand and installer** greet the user in Persian from the very first screen (e.g. «خوش آمدید»). Windows installer metadata, shortcuts, and uninstaller entries use Persian display names (with safe ASCII internal identifiers/paths so nothing breaks on non-Unicode-friendly tools).

---

## 1. Vision and scope

A professional, offline-first, license-locked desktop application that lets a dentist (or whoever runs a clinic)
manage patients, visits, inventory, billing, and the financial health of the clinic. Distributed as a
**single executable**, installed via a **wizard** that handles activation.

### 1.1 Products in the suite

| # | Product | Phase | Detail level in this spec |
|---|---------|-------|---------------------------|
| A | **Clinic App** (`clinic-app`) — the main desktop application | 1 | Full |
| B | **Installer Wizard** (`clinic-installer`) — desktop app that activates the license, collects clinic info, downloads and installs A | 1 | Full |
| C | **License Server** (`license-server`) — issues/renews/revokes licenses, serves signed downloads | 2 | Protocol contract only (§9) |
| D | **Landing Page** (`landing`) — marketing site, purchase, customer portal | 3 | High-level (§13) |

Phase 1 MUST define the license **protocol and file formats** (§8) precisely, because A and B depend on them
and C will be built against them later. During Phase 1, B talks to a **mock license server** (`tools/mock-license-server`)
that implements the protocol, used for development and tests.

### 1.2 Non-goals (Phase 1)

Multi-clinic/cloud sync, multi-user concurrent network access, patient-facing portals, X-ray/imaging storage,
tooth-chart (odontogram) editor, e-prescription, payment-gateway integration inside the clinic app.
Design the data model so these could be added later, but do not build them.

---

## 2. Glossary

- **Code Melli** — Iranian 10-digit national ID.
- **Service** — a billable procedure the clinic offers (e.g. "Scaling", "Root canal") with a price.
- **Item** — a physical good in stock (e.g. gloves, anesthetic cartridges).
- **Visit** — a scheduled appointment of a patient at a future (or past) date/time.
- **Bill** — a financial document produced from a visit; **Payment** — money received against a bill.
- **Locked** — the app refuses to operate (fully or partially) without a valid license.

---

## 3. Architecture and technical decisions

| Concern | Decision | Rationale |
|---------|----------|-----------|
| Language | **Rust** (stable, edition 2021+, pinned via `rust-toolchain.toml`) | Requirement |
| Desktop shell | **Tauri 2** (Rust backend, embedded web frontend) | Single executable with frontend assets embedded; best path to a polished UI, charts, dark/light themes, and **correct Persian/RTL text shaping** (pure-Rust GUI toolkits are weak here) |
| Frontend | **TypeScript + Next.js (static export) + Tailwind CSS + shadcn/ui (Radix)** — details and constraints in §3.3 | Mature accessible components, theming via CSS variables, shared setup with the Phase 3 landing page |
| Charts | **shadcn/ui Charts (Recharts)**, bundled, themed from tokens; ECharts via ADR if needed | Consistent with the design system, offline, themeable |
| Type sharing | **tauri-specta** (or ts-rs) generating TS bindings from Rust commands/types | One source of truth, compile-time checked IPC |
| Database | **SQLite** via `rusqlite` with **SQLCipher** (`bundled-sqlcipher-vendored-openssl`), WAL mode | Embedded, offline, zero-admin, encrypted at rest |
| Migrations | `refinery` (embedded, forward-only) | Auto-migrate on update with pre-migration backup |
| Crypto | `ed25519-dalek`, `hkdf`, `sha2`, `zeroize`, `argon2` (for app password) | Audited, pure Rust where possible |
| Dates | `time` or `chrono` for Gregorian storage; Jalali conversion in a dedicated, well-tested module | See §5.2 |
| Errors/logging | `thiserror` in libraries, `anyhow` only at binary edges; `tracing` with local rotating log files | |
| Testing | `cargo test`, `proptest`, `insta` (snapshots), Vitest + Testing Library, Playwright (E2E via WebDriver) | §11 |

**Honest caveat to preserve in docs:** Tauri produces one executable but uses the OS web view
(WebView2 on Windows, WebKitGTK on Linux, WKWebView on macOS). "Single binary" means one file to ship and run;
the installer MUST ensure the web view runtime is present (bootstrap WebView2 on Windows if missing; on Linux,
declare/detect the WebKitGTK dependency and show a clear message).

### 3.1 Layered architecture (Clinic App)

```
frontend (React)  ──IPC (typed commands)──▶  app crate (Tauri commands, thin)
                                                  │
                                         core crate (domain logic, PURE, no I/O)
                                                  │
                                         db crate (repositories, migrations, SQLCipher)
                                                  │
                                         license crate (shared with installer)
```

- **Domain logic (ID generation, money math, billing rules, stock rules, report aggregation) lives in `core`
  and MUST be free of I/O** so it is trivially unit- and property-testable.
- Tauri commands MUST be thin: validate input → call service → map errors. No business logic in commands or in React.
- The frontend MUST NOT access the database or filesystem directly.

### 3.2 Repository layout (Cargo workspace + frontend)

```
/
├── SPEC.md  AGENT.md  README.md
├── docs/            DECISIONS.md  OPEN_QUESTIONS.md  ARCHITECTURE.md  LICENSE_PROTOCOL.md  GLOSSARY_FA.md
├── crates/
│   ├── clinic-core/       # domain, pure
│   ├── clinic-db/         # sqlite/sqlcipher, repos, migrations
│   ├── clinic-license/    # license format, verification, fingerprint, lock state machine
│   ├── clinic-i18n/       # Jalali calendar, Persian digits, number/currency formatting
│   └── clinic-protocol/   # shared request/response types for activation & manifests
├── apps/
│   ├── clinic-app/        # Tauri app (src-tauri + web/)
│   └── clinic-installer/  # Tauri app (src-tauri + web/)
├── packages/
│   └── ui/                # shared design system (tokens, components) used by both frontends
├── tools/
│   ├── mock-license-server/
│   └── keygen/            # dev keypair + license issuing CLI for tests
└── .github/workflows/     # CI matrix: windows, linux, macos
```

### 3.3 Frontend stack and rules

**Default stack** (any deviation requires an ADR showing it is better for polish, accessibility, or Persian/RTL correctness):

| Concern | Choice |
|---------|--------|
| Framework | **Next.js (App Router) + TypeScript (`strict`)** |
| UI components | **shadcn/ui** (Radix primitives, code owned in `packages/ui`) + **Tailwind CSS** with design tokens as CSS variables |
| Icons / motion | Lucide; Motion (framer-motion) for purposeful transitions |
| Forms / validation | react-hook-form + zod (schemas mirror Rust validation; Rust remains authoritative) |
| Tables / data | TanStack Table (virtualized), TanStack Query for IPC state |
| Command palette / toasts | shadcn `Command` (cmdk), `sonner` |
| Dashboard grid | `dnd-kit` or `react-grid-layout` (ADR picks one; must work in RTL) |
| Charts | shadcn/ui Charts (Recharts) by default, themed from tokens; ECharts allowed via ADR for chart types Recharts cannot do well |
| Calendar / date picker | Jalali-capable (e.g. `react-day-picker` Persian calendar or a custom component on `clinic-i18n`); ADR records the choice after a spike proving month/week/day views, RTL, and Saturday-first weeks |

**Next.js inside Tauri — mandatory constraints.** The desktop apps are shipped as a **static export** (`output: 'export'`) loaded by Tauri; there is **no Node server at runtime**. Therefore in `clinic-app` and `clinic-installer`:
- No API routes, server actions, middleware, ISR/SSR, `next/headers`, or server-only data fetching. Rust commands (typed IPC) are the only backend.
- Use client components for anything touching IPC; `next/image` with `unoptimized: true` (or plain `<img>`); fonts bundled locally (no `next/font/google`).
- Routing is client-friendly (`trailingSlash`, no dynamic routes that require a server); verify the exported build works from the Tauri asset protocol.
- Next.js is chosen for its ecosystem, routing, and a shared setup with the Phase 3 landing page (where SSG/SSR and SEO genuinely apply); keep the desktop apps free of anything that would not survive static export.

**shadcn/ui and Persian RTL.** shadcn components are copied into `packages/ui`, so we own them and MUST make them RTL-correct: replace physical utilities (`ml-`, `pr-`, `left-`, `text-left`, `rounded-l-`…) with logical ones (`ms-`, `pe-`, `start-`, `text-start`, `rounded-s-`…), set `dir="rtl"` and `lang="fa"` at the root, configure Radix `DirectionProvider`, mirror directional icons/chevrons/animations, and add a lint rule/CI check that fails on physical-direction classes. Re-theme every component with the token system so the result looks bespoke, not like default shadcn.

---

## 4. Product A — Clinic App: functional requirements

Priorities: **[M]** must for v1, **[S]** should, **[X]** may/later.

### 4.1 App shell and access

- [M] First run (after install) lands on a short **setup**: set owner password (or PIN) — clinic info is pre-filled from installer.
- [M] App lock: password/PIN required at launch; auto-lock after configurable idle time.
- [S] Two roles: **Owner** (everything) and **Assistant** (no financial reports, no settings, no deleting). RBAC enforced in the backend, not just hidden in UI.
- [M] Left navigation: Dashboard, Patients, Visits, Services, Inventory, Billing, Finance, Settings.
- [M] Global search / command palette (`Ctrl/Cmd+K`): jump to patient by name, code Melli, phone, or ID (e.g. `A17`); create actions.
- [M] Settings (all in Persian): clinic info, theme (light/dark/system), currency display unit (Toman/Rial), working days/hours, optional secondary Gregorian date display, backup, license status, about.

### 4.2 Dashboard (main page)

- [M] Default landing page after unlock.
- [M] **Widget grid**, user can add, remove, resize, and reorder widgets (drag and drop); layout persisted per user.
- [M] Built-in widgets (v1):
  1. **Calendar** — month / week / day views of visits; click empty slot to create a visit; click visit to open; colors by status.
  2. **Today's visits** — ordered list with quick actions (check-in, complete, cancel, no-show).
  3. **Low stock alerts** — items at/below threshold, sorted by urgency.
  4. **Revenue summary** — today / this week / this month vs previous period.
  5. **Outstanding balances** — unpaid and partially paid bills, oldest first.
  6. **Quick actions** — new patient, new visit, new payment.
  7. **Recent patients**.
  8. **Mini chart** — revenue trend (7/30 days).
- [S] Widget settings (e.g. time range) stored with layout. [X] Third-party widgets: out of scope; architect the widget registry so adding one is a single registered component + data query.
- Acceptance: dashboard loads in < 500 ms with 10k patients and 100k visits; all data is local.

### 4.3 Patient management

Fields:

| Field | Rules |
|-------|-------|
| `id` (public) | Auto-generated **Patient ID**, see §5.4. Immutable, never reused. |
| `code_melli` | 10 digits, validated with the official checksum (§5.5), unique among active+archived patients |
| `first_name`, `last_name` | Required, Unicode (Persian + Latin), trimmed, normalized (Arabic ي/ك → Persian ی/ک) |
| `phone` | Required; Iranian mobile normalized to E.164 (`+98…`), display in local format; additional phones [S] |
| `insurance` | Optional link to an **Insurance Provider** + policy/member number (§4.8) |
| `birth_date` [S], `notes` [S], `created_at`, `archived_at` | |

- [M] Create, edit, view, search (by any of: name, code Melli, phone, ID — partial and diacritic-insensitive), filter, sort, paginate/virtualize.
- [M] **Archive** instead of delete (soft delete). Patients with visits/bills can never be hard-deleted.
- [M] **Patient profile page**: details, visit history, bills and payments, running balance (total billed − total paid), notes.
- [M] Duplicate guard: creating a patient with an existing code Melli opens the existing record instead.
- [S] Import patients from CSV with a preview and error report.
- Acceptance: search returns in < 100 ms on 10k patients (use SQLite FTS5 or indexed normalized columns).

### 4.4 Services

- [M] Service catalog: `name`, `default_price` (integer Rial), `description`, `active` flag, optional `category`, optional default `duration_minutes`.
- [M] **Consumption template** per service: a list of (item, quantity) used by one execution of the service. Used to auto-decrement stock (§4.6) and to compute cost/profit (§4.9).
- [M] Price changes MUST NOT alter existing visits/bills: prices are **snapshotted** when a service is attached to a visit.
- [M] Deactivate rather than delete services that were ever used.
- [S] Per-line price override at visit/billing time (with reason).

### 4.5 Visits

- [M] A visit: `id` (public, e.g. `V-000123`), `patient`, `starts_at`, `duration`, `status`, `services[]` (zero or more, each with quantity and snapshotted price), `notes`.
- [M] Status machine: `scheduled → checked_in → in_progress → completed`; also `scheduled → cancelled` and `scheduled → no_show`. Illegal transitions are rejected in `core`.
- [M] A visit MAY be created without services (a consultation or placeholder) and have services added later.
- [M] **Conflict detection**: warn (not block) when the new visit overlaps another visit; clinic working hours configurable.
- [M] **Completing a visit** (single atomic transaction):
  1. Confirm services actually performed (editable).
  2. Confirm item consumption (pre-filled from templates, editable).
  3. Create stock movements (decrement inventory).
  4. Generate the **Bill** (§4.7) if there is at least one billable line.
- [M] Reschedule and cancel (with optional reason). Cancelled visits never consume stock or create bills.
- [M] Visits can be created from the calendar, the patient profile, or the quick action.
- [S] Reminder list for tomorrow's visits ("call list"). [X] SMS integration.

### 4.6 Item (inventory) management

- [M] Item: `name`, `sku/code` (optional), `unit` (piece, ml, g, box, …), `current_quantity`, `min_threshold`, `category`, `active`, optional `supplier`.
- [M] **Stock movement ledger** (append-only): every change is a row — `purchase` (+), `consumption` (−, linked to visit), `adjustment` (±, with reason), `waste/expired` (−). `current_quantity` is derived from, and always reconcilable with, the ledger. Never edit or delete ledger rows; correct with a new adjustment.
- [M] **Purchases**: record quantity and total cost; compute **weighted-average unit cost** (used for cost-of-goods).
- [M] **Low-stock warning**: item at or below `min_threshold` is flagged in the inventory list, dashboard widget, nav badge, and a desktop notification once per day per item. Warning fires **before** zero — threshold semantics must be clear in UI.
- [S] **Projected depletion**: estimate days of cover from trailing consumption rate.
- [S] Expiry dates per purchase batch with "expiring soon" warnings.
- [M] Block (with override + reason) completing a visit that would drive stock negative; negative stock is never silent.
- Invariant (property-tested): `current_quantity == Σ movements.delta` for every item, always.

### 4.7 Billing and payments

- [M] **Bill**: `id` (public, unique, sequential, e.g. `B-000456`), `patient`, optional `visit`, `lines[]` (service name snapshot, quantity, unit price, line total), `subtotal`, `discount`, `insurance_share` [S], `total_due`, `status`, timestamps.
- [M] Bill status: `unpaid → partially_paid → paid`; plus `void` (requires reason). Status is derived from payments, never set by hand except `void`.
- [M] A bill becomes **immutable** once issued (lines and amounts). Corrections: void and re-issue, or add a discount/adjustment entry with reason. Everything auditable.
- [M] **Payment**: `id` (public, e.g. `P-000789`), `bill`, `amount`, `method` (cash, card, bank transfer, cheque, other), `paid_at`, `reference` (optional), `note`. Multiple partial payments per bill. Overpayment is rejected (or recorded as patient credit — see Open Questions).
- [M] Manual bills (not from a visit) are allowed.
- [M] Printable **bill/receipt** in Persian (RTL layout, Persian digits, Jalali dates, embedded Persian font; PDF via print stylesheet or Rust PDF generation) with clinic header, patient, lines, payments, balance.
- [M] Billing list with filters (status, date range, patient, method) and totals.
- All public IDs (patients, visits, bills, payments) are **unique, human-readable, never reused**, and monotonically allocated inside the same DB transaction as the row insert.

### 4.8 Insurance

- [M] Insurance provider catalog (`name`, active). Patient links to one provider + member number.
- [S] Coverage percentage per provider and automatic `insurance_share` on bills; claims tracking is [X].

### 4.9 Finance — plots and reports (CRITICAL)

This section is the product's selling point. It MUST be correct, fast, clear, and beautiful.

- [M] **Expenses**: record non-inventory expenses (rent, salaries, utilities, equipment, other) with category, date, amount. Inventory purchases count as expenses automatically (no double entry).
- [M] **Aggregations are computed in `core` from payments, bills, purchases, and expenses**, and unit-tested against hand-calculated fixtures.
- [M] Definitions (must be shown in an in-app "How is this calculated?" popover):
  - **Billed revenue** = Σ issued, non-void bill totals in period (by bill date).
  - **Collected revenue** = Σ payments received in period (by payment date).
  - **Outstanding receivables** = Σ (bill total − payments) of non-void bills.
  - **Cost of goods** = Σ consumed quantity × weighted-average unit cost at consumption time.
  - **Operating expenses** = Σ expenses in period + inventory purchases in period (cash view) — the UI MUST state whether it shows cash or accrual basis; v1 provides **cash view** and COGS-based **service margin**.
  - **Net profit (cash)** = Collected revenue − Operating expenses.
- [M] Charts (all with period selector: today, 7d, 30d, this month, last month, quarter, year, custom; Jalali-aware month/quarter boundaries; compare-to-previous-period toggle):
  1. Revenue over time (billed vs collected), day/week/month granularity.
  2. Net profit trend.
  3. Expenses breakdown by category (donut/bar).
  4. Top services by revenue and by margin.
  5. Receivables aging (0–30, 31–60, 61–90, 90+ days).
  6. Visits per period and status mix (completed / cancelled / no-show).
  7. Payment method mix.
  8. New patients over time.
- [M] KPI cards: collected this month, outstanding, net profit, average revenue per visit, no-show rate.
- [M] Empty/low-data states that explain what to do. Never show a broken or misleading chart.
- [M] Export any report to **CSV**; [S] to PDF.
- [S] Insight sentences generated from data ("Revenue is up 12% vs last month, driven by Scaling").
- Performance: any chart renders in < 300 ms on 100k visits/bills (use indexed queries and SQL aggregation; cache by period; no loading all rows into memory).

### 4.10 Data safety

- [M] **Automatic local backups** (daily + before every migration) to a configurable folder, rotated (keep last N). Backups are encrypted copies of the DB.
- [M] One-click **restore** from backup with validation.
- [M] Full data **export** (CSV/JSON bundle) that works even when the license is expired (§8.6). The user's data is never held hostage.
- [M] **Audit log** (append-only): who/what/when for bill voiding, payments, price overrides, stock adjustments, archiving, settings changes.

---

## 5. Cross-cutting requirements

### 5.1 Money
- Store money as **integer Rials** (`i64`). **No floats, anywhere**, in Rust, SQL, or TypeScript math. A `Money` newtype in `core` with checked arithmetic.
- Display unit setting: Rial or Toman (÷10 for display only). Thousands separators, Persian digits optional.
- Rounding rules (e.g. percentage discounts) defined once in `core`, documented, tested.

### 5.2 Time and calendars
- Store all instants as UTC ISO-8601/epoch in the DB; keep the clinic time zone in settings (default `Asia/Tehran`). Handle DST correctly via IANA tz data.
- **Jalali (Persian) calendar is the primary calendar** (see §0): date pickers, calendar widget, reports, and printed documents are Jalali with Persian month/weekday names; Gregorian is an optional secondary display. Conversion lives in `clinic-i18n`, covered by tests against known date pairs including leap years (۳۰ اسفند) and year boundaries. Week starts on Saturday.
- No timezone logic in React components; the backend returns instants, a shared formatter renders them.

### 5.3 Internationalization (Persian-only, see §0)
- Single Persian catalog (`fa`), ICU-style message formatting with correct Persian plural/number handling, no literals in components, no external font/network loading.
- Backend and `core` return **stable error codes and structured data**, never display strings; the frontend maps them to Persian messages.
- Terminology follows `docs/GLOSSARY_FA.md`.

### 5.4 Patient ID scheme (exact)
Sequence number `n` starts at 0 and increments for each new patient.

```
block  = n / 100                      # integer division
number = (n % 100) + 1                # 1..100
prefix = bijective_base26(block + 1)  # 1→A, 2→B, … 26→Z, 27→AA, 28→AB, …
id     = prefix + number
```

Required test vectors: `n=0→A1`, `n=99→A100`, `n=100→B1`, `n=199→B100`, `n=2599→Z100`, `n=2600→AA1`, `n=2700→AB1`.
Also provide `parse(id) → n` and a property test that `parse(format(n)) == n` for all `n` in a large range. IDs are allocated from a persistent counter inside the insert transaction, never reused after archiving.
Visit/Bill/Payment IDs use prefixed zero-padded counters (`V-000001`, `B-000001`, `P-000001`) from the same allocator mechanism; padding grows automatically beyond 6 digits.

### 5.5 Code Melli validation (exact)
10 digits (preserve leading zeros), reject if all digits identical. Let `s = Σ_{i=0..8} d_i × (10 − i)`, `r = s mod 11`, check digit `d_9`: valid iff (`r < 2` and `d_9 == r`) or (`r ≥ 2` and `d_9 == 11 − r`). Accept Persian/Arabic digits on input and normalize to ASCII. Provide test vectors of valid and invalid numbers.

### 5.6 Security and privacy
- Patient data is sensitive: DB encrypted at rest (§8.5); secrets zeroized in memory where practical; no patient data in logs.
- **No telemetry. No network calls from Clinic App** except explicit license check/renewal and optional update check, each user-visible and failure-tolerant (the app works fully offline).
- Strict Tauri capability/permission config (deny by default); strict CSP; no remote content loaded in the web view.
- Dependency hygiene: `cargo audit`, `cargo deny`, `npm audit` in CI; pinned lockfiles.

### 5.7 Offline and resilience
- Everything works with no internet. Crash-safe: all multi-step operations are single DB transactions; WAL mode; integrity check on startup (`PRAGMA integrity_check` when needed) with recovery path to latest backup.
- Forward-only migrations, each tested against a fixture DB of the previous version.

### 5.8 Performance budgets
Cold start to interactive < 2 s on a mid-range laptop; idle memory < 300 MB; app binary target < 40 MB; UI interactions < 100 ms; 60 fps animations.

---

## 6. Data model (sketch — agent finalizes in migrations)

All tables have internal `id INTEGER PRIMARY KEY`, `created_at`, `updated_at`; public IDs are separate unique columns.

- `settings(key, value)`, `users(id, name, role, password_hash)`, `sequences(name, next_value)`
- `patients(public_id UNIQUE, code_melli UNIQUE, first_name, last_name, phone, insurance_provider_id, insurance_member_no, birth_date, notes, archived_at)`
- `insurance_providers(name, coverage_pct, active)`
- `services(name, default_price, category, default_duration, active)`; `service_consumables(service_id, item_id, quantity)`
- `visits(public_id UNIQUE, patient_id, starts_at, duration_min, status, notes, completed_at, cancel_reason)`; `visit_services(visit_id, service_id, name_snapshot, quantity, unit_price_snapshot)`
- `items(name, code, unit, min_threshold, category, supplier, active)`; `stock_movements(item_id, kind, delta, unit_cost, visit_id NULL, reason, occurred_at)` — **append-only**; `current_quantity` as a view or maintained column enforced by trigger/test
- `bills(public_id UNIQUE, patient_id, visit_id NULL, subtotal, discount, insurance_share, total_due, status, voided_reason, issued_at)`; `bill_lines(bill_id, description_snapshot, quantity, unit_price, line_total)`
- `payments(public_id UNIQUE, bill_id, amount, method, paid_at, reference, note)`
- `expenses(category, amount, incurred_at, description)`
- `audit_log(at, actor, action, entity, entity_id, details_json)` — append-only
- Indexes for every foreign key and every filter/sort used by lists and reports; FTS5 for patient search.
- CHECK constraints and triggers for invariants (non-negative money, valid enums). Constraints supplement, never replace, domain validation.

---

## 7. UI/UX specification

The UI/UX bar is **professional grade**: calm, quiet, modern, trustworthy, and fast. It should feel like a premium medical/finance product, not a form generator.

- **Themes**: Light, Dark, and System, switchable instantly without reload; both themes designed deliberately (not an inversion). All colors from design tokens (CSS variables) in `packages/ui`; no raw hex in components.
- **Visual language**: soft neutral surfaces, one restrained accent (clean teal/blue family suitable for dental/medical), generous whitespace, 8-pt spacing grid, subtle elevation and 10–14 px radii, consistent iconography (Lucide), crisp typography scale.
- **Motion**: short, purposeful transitions (150–250 ms), skeleton loaders over spinners, optimistic UI where safe, respect `prefers-reduced-motion`.
- **Interaction**: keyboard-first (shortcuts for new patient/visit/payment, `Ctrl/Cmd+K`), inline validation with clear messages, undo toasts for reversible actions, explicit confirmation for destructive ones, no modal-on-modal chains.
- **Tables**: virtualized, sortable, filterable, saved views [S], sticky headers, row actions, empty states with guidance.
- **Forms**: sensible defaults, autofocus, Persian-friendly inputs (digit normalization, masked phone/code Melli).
- **Accessibility**: WCAG 2.1 AA contrast, full keyboard navigation, visible focus, ARIA via Radix, screen-reader labels; test with axe in CI.
- **Responsiveness**: minimum window 1100×700; fluid up to 4K; layouts adapt (sidebar collapses).
- **Consistency**: installer and clinic app share the same design system, so the brand feels continuous.
- **Delight, restrained**: a polished first-run greeting, tasteful illustrations in empty states, smooth chart animations. Never gimmicky.

---

## 8. Licensing and lock system

### 8.1 Goals
Only paying customers can install and run the app; subscriptions (monthly up to a maximum of one year) can expire and be renewed; the customer's data is protected and never hostage. Be honest in docs: client-side protection raises the cost of piracy but cannot make it impossible. Design for **deterrence in depth** and **good legitimate-user experience**.

### 8.2 Cryptography and formats
- Licenses are **Ed25519-signed**. The **public key is embedded in both binaries**; the private key exists only on the license server (and a dev key in `tools/keygen` for tests). Support **key rotation** (embedded list of key IDs).
- **License key** (what the customer types): human-friendly, grouped, with a check digit to catch typos, e.g. `XXXXX-XXXXX-XXXXX-XXXXX`. It is an opaque identifier — not self-validating.
- **License file** `license.lic`: `base64url(payload_json) "." base64url(signature)`. Payload:

```json
{
  "v": 1,
  "license_id": "…",
  "key_id": "k1",
  "customer": "…",
  "clinic_name": "…",
  "plan": "monthly|quarterly|semiannual|yearly",
  "features": ["core", "finance"],
  "issued_at": "RFC3339",
  "valid_from": "RFC3339",
  "expires_at": "RFC3339",
  "max_activations": 1,
  "machine_id_hash": "sha256 hex",
  "seed": "base64 (32 bytes, per-license secret, used for DB key wrapping §8.5)"
}
```

- Canonical serialization MUST be specified and tested (sign exact bytes of the payload segment, never re-serialized JSON).

### 8.3 Machine binding
- `machine_id_hash = SHA-256(app_salt ‖ platform_machine_id)` using the OS machine identifier (e.g. Windows MachineGuid, Linux `/etc/machine-id`, macOS IOPlatformUUID).
- Tolerate benign changes; re-activation on a new machine is a server-side operation (deactivate old, bounded by `max_activations`).

### 8.4 Activation protocol (contract for the license server)
All endpoints HTTPS, JSON, versioned `/v1`. Client verifies server responses by **signature, not just TLS**.

- `POST /v1/activate` — `{license_key, machine_id_hash, app_version, os, clinic_name}` → `{license_file, download: {manifest_url, token, expires_in}}` or a typed error (`invalid_key`, `expired`, `revoked`, `activation_limit`, `rate_limited`).
- `POST /v1/renew-check` — returns an updated `license_file` if the subscription was renewed.
- `POST /v1/deactivate` — frees the activation slot.
- `GET /v1/status` — optional revocation/health info.
- **Offline activation (SHOULD)**: because connectivity can be unreliable, support a challenge/response flow: app/installer shows a **request code**; the customer sends it to the vendor by any channel; the vendor returns a **response code** (signed license file, base64) to paste or import as a file. Same verification path as online.
- Download access is **gated**: the manifest/binary URLs require the short-lived token from activation.

### 8.5 The lock (how the app is actually "locked")
Do **not** rely on a single `is_licensed()` boolean that can be patched. Layer these:

1. **Cryptographic dependency**: the SQLCipher database key is a random **DEK**, stored wrapped by a **KEK = HKDF(license.seed, "clinic-db-kek")**. Without a valid, properly signed license file containing the seed, the DB cannot be opened. The seed is not bound to the machine hash, so a legitimate re-activation on new hardware (new license file, same seed) can still open restored data.
2. **Verification at several points**: startup, before DB open, on every N-th command, on license-state transitions — through different code paths, not one function.
3. **Binary hygiene**: release profile with LTO, `strip`, `codegen-units=1`, `panic=abort` where safe; symbols removed; Windows/macOS **code signing** in release pipeline; no license-related strings in plain text.
4. **Integrity**: installer verifies SHA-256 + Ed25519 signature of the downloaded binary against the signed manifest; the app records its own build id inside the license check.
5. **Clock tampering**: persist a monotonic "last seen" timestamp (inside the encrypted DB and the license state); if the system clock moves backward beyond a tolerance, enter a `ClockSuspect` state requiring an online check (or offline code).

### 8.6 License state machine (implemented in `clinic-license`, pure and exhaustively tested)

| State | Condition | Behavior |
|-------|-----------|----------|
| `Unlicensed` | no/invalid license | Locked screen: enter key / import license file / open installer |
| `Active` | valid, > 14 days left | Full function |
| `ExpiringSoon` | ≤ 14 days left | Full function + dismissible renewal banner |
| `Grace` | expired ≤ 7 days ago | Full function + prominent banner (covers payment delays) |
| `Expired` | past grace | **Read-only mode**: view data, **export, backup, restore**; no creating/editing |
| `Revoked` | server revoked (when online) | Same as `Expired` |
| `ClockSuspect` | clock rollback detected | Read-only until verified |
| `Tampered` | signature/binding failure | Locked screen with support code |

Grace and read-only durations are configuration constants, documented in `docs/DECISIONS.md`. Data export is **always** available in every state except `Unlicensed` on a fresh install.

### 8.7 Updates
- Optional update check when online against a **signed update manifest**; the app downloads, verifies, and replaces itself via the installer's updater routine; DB migrations run after a pre-migration backup. Updates are only offered while the license is `Active`/`ExpiringSoon`/`Grace`.

---

## 9. Product B — Installer Wizard

A small, polished, cross-platform Tauri app (`clinic-installer`) sharing `packages/ui` with the Clinic App. Windows is the primary target; Linux and macOS builds MUST compile and be tested in CI.

### 9.1 Flow (each step is a screen with Back/Next, progress indicator, and clear errors)

1. **Welcome / greeting** — in Persian, theme choice, warm brand moment («خوش آمدید؛ بیایید مطب شما را راه‌اندازی کنیم»). System-requirement check (OS, disk space, web view runtime; offer to bootstrap WebView2 on Windows).
2. **License** — enter license key (live format/check-digit validation) → online activation via `/v1/activate`. Fallback button: **Activate offline** (request code ↔ response code / import file). Friendly, specific errors (invalid key, expired, activation limit, no internet).
3. **Clinic info** — clinic name, dentist/owner name, phone, address, optional logo, currency display unit (Toman/Rial), default working hours. Stored for first-run pre-fill.
4. **Install options** — install location (per-user by default, no admin rights needed where possible), desktop/start-menu shortcut, backup folder suggestion, launch after install.
5. **Download** — fetch signed manifest using the activation token; download with progress, speed, ETA, **resume**, retries with backoff; verify SHA-256 and Ed25519 signature; never run unverified bytes.
6. **Install** — place binary, write `license.lic`, create the encrypted DB with clinic info and the wrapped DEK (§8.5), register shortcuts and an uninstaller entry. Transactional: on failure, roll back to a clean state.
7. **Finish** — success message, "Launch Clinic" button, link to docs/support.

### 9.2 Additional requirements
- [M] **Re-run behavior**: if already installed — offer Repair, Update, or Uninstall. Uninstall removes the app and **keeps data by default** (explicit opt-in to delete data, with a confirmation).
- [M] The installer never stores the raw license key beyond what activation requires; no telemetry.
- [M] Installer is fully testable: the activation and download layers are traits with mock implementations; E2E tests run the whole flow against `mock-license-server` and a local manifest server.
- [S] Silent/CLI mode for IT-assisted installs (`--license … --silent`).
- Acceptance: installer binary < 15 MB; a complete install on a clean VM in < 3 minutes on a normal connection; works with intermittent connectivity.

---

## 10. Testing and quality gates

"All code must be tested and production-quality" is enforced by gates, not hope.

- **Unit tests** for all of `clinic-core`, `clinic-i18n`, `clinic-license` — target **≥ 90 % line coverage** on these crates (`cargo llvm-cov`), 100 % on ID generation, code Melli, Money, Jalali conversion, license state machine.
- **Property tests** (`proptest`): ID round-trip, Money arithmetic invariants, stock ledger invariant, bill totals = Σ lines − discounts, payments never exceed total.
- **Integration tests** for `clinic-db` against real (temp) SQLCipher databases, including each migration upgrade path.
- **Contract tests** for the license protocol between `clinic-protocol`, the installer, and the mock server (and later the real server).
- **Frontend**: Vitest + Testing Library for components and hooks; **axe** accessibility checks; visual regression snapshots for key screens in light and dark (RTL, Persian).
- **E2E**: Playwright via Tauri WebDriver covering critical journeys: install → activate → first run → create patient → schedule visit → complete → bill → pay → see it in Finance; expiry → read-only → export; low stock warning.
- **Static gates (CI must fail on any)**: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo deny`, `cargo audit`, `tsc --noEmit`, ESLint, Prettier check, `npm audit` (high+), no `unwrap()/expect()/panic!` in non-test code (clippy lints), no `TODO` without an issue reference, **i18n lint clean (§0.10)**.
- **CI matrix**: Windows, Linux, macOS; release job produces signed artifacts and SHA-256 checksums.
- **Docs**: rustdoc on every public item; `docs/ARCHITECTURE.md` kept current; every non-obvious decision in `docs/DECISIONS.md` (ADR style).

---

## 11. Milestones (build in this order; each ends green on all gates)

| M | Deliverable |
|---|-------------|
| **M0** | Workspace, toolchain, CI, lint/test gates, `packages/ui` design system skeleton (tokens, themes, RTL, fonts, base components), Tauri apps booting with theme switch |
| **M1** | `clinic-core` primitives (Money, IDs, code Melli, phone, Persian normalization), `clinic-i18n` (Jalali, Persian digits, normalization, number/currency formatting), `clinic-db` foundation (SQLCipher, migrations, allocator, audit log), `clinic-license` (formats, verification, state machine), `tools/keygen`, `tools/mock-license-server` |
| **M2** | Settings, app lock/first run, **Patients**, **Services**, **Insurance** (with full UI + tests) |
| **M3** | **Inventory** (ledger, purchases, thresholds, warnings) and service consumption templates |
| **M4** | **Visits** (calendar, status machine, completion transaction), **Billing and Payments**, receipts |
| **M5** | **Dashboard** with widget system, then **Finance** (expenses, KPIs, all charts, exports) |
| **M6** | License lock integration into the app (DEK/KEK, state machine UX, read-only mode, export, backups/restore) |
| **M7** | **Installer Wizard** end to end (activation online + offline, signed download, install, repair/uninstall) |
| **M8** | Hardening: performance budgets, accessibility audit, security review, packaging, signed release pipeline, user documentation |

Phase 2 and 3 begin only after M8 and a separate spec addendum.

---

## 12. Future products (contracts only — do not build in Phase 1)

### 12.1 License Server (Phase 2)
Implements §8.4 exactly. Must also provide: license generation (CLI + admin API), plan/duration management (monthly to yearly, max one year), activation tracking and reset, revocation, signed manifest and token-gated download hosting, audit trail, rate limiting, and automated payment-to-license issuing. Keeps the private signing key in an HSM/KMS or encrypted at rest. Language/stack decided in its own spec addendum; it MUST consume `clinic-protocol` types or a generated schema so the contract cannot drift.

### 12.2 Landing Page and Customer Portal (Phase 3)
Built with **Next.js** (SSG/SSR, SEO) on the shared `packages/ui` design system. Marketing site (features, pricing, screenshots, download of the installer, FAQ, support contact), purchase and renewal flow, customer portal (view licenses, renew, deactivate a machine, download installer and invoices). Same visual brand, **Persian and RTL**, with dark/light themes. Fast, SEO-friendly, accessible.

---

## 13. Assumptions made (confirm or correct; also tracked in `docs/OPEN_QUESTIONS.md`)

1. **Resolved — see §0:** the product is Persian-only, RTL-first, Jalali, Toman/Rial, for Iran.
2. **Tauri 2 + React** is used instead of a pure-Rust GUI toolkit (Persian shaping/RTL, charts, polish). The output is still one executable per app.
3. **Cash-basis** profit view in v1.
4. **Expired license → read-only with export**, with a 7-day grace period and 14-day pre-expiry banner.
5. Patients without a Code Melli (children, foreigners): v1 requires it; decide later whether to allow an alternative identifier.
6. Overpayment handling (reject vs patient credit): v1 rejects.
7. Single computer per clinic (`max_activations = 1` default), single local database; no network multi-user.
8. Backups are encrypted DB copies to a local folder; cloud backup is out of scope.
