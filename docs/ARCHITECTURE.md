# docs/ARCHITECTURE.md — Dental Clinic Management Suite

## Overview
Offline-first, license-locked desktop application suite for Iranian dental clinics.
Persian-only UI, RTL, Jalali calendar, integer Rial money.

## Products (SPEC §1.1)
| # | Product | Phase |
|---|---------|-------|
| A | `clinic-app` — main Tauri desktop app | 1 |
| B | `clinic-installer` — Tauri installer/activation wizard | 1 |
| C | `license-server` — issues/renews/revokes licenses | 2 |
| D | `landing` — marketing site + customer portal | 3 |

## Repository Layout (SPEC §3.2)
```
/
├── SPEC.md  AGENT.md  WORKER_RULES.md  PROGRESS.md
├── docs/            DECISIONS.md  OPEN_QUESTIONS.md  ARCHITECTURE.md
│                    IDEAS.md  GLOSSARY_FA.md  LICENSE_PROTOCOL.md
├── crates/
│   ├── clinic-core/       # domain logic — PURE (no I/O)
│   ├── clinic-db/         # SQLite/SQLCipher repos + migrations
│   ├── clinic-license/    # license format, verification, lock state machine
│   ├── clinic-i18n/       # Jalali calendar, Persian digits, formatting
│   └── clinic-protocol/   # shared activation/manifest request+response types
├── apps/
│   ├── clinic-app/        # Tauri app (src-tauri/ + web/)
│   └── clinic-installer/  # Tauri app (src-tauri/ + web/)
├── packages/
│   └── ui/                # shared design system (tokens, components)
├── tools/
│   ├── mock-license-server/
│   └── keygen/            # dev keypair + license issuing CLI (test-only)
└── .github/workflows/     # CI matrix: windows, linux, macos
```

## Layered Architecture (SPEC §3.1)
```
frontend (React/Next.js static)
    │  IPC — typed Tauri commands (tauri-specta)
    ▼
clinic-app / clinic-installer   ← thin command wrappers only
    │
clinic-core                     ← domain logic, PURE
    │
clinic-db                       ← repositories, migrations, SQLCipher
    │
clinic-license                  ← license format, state machine
```

**Key invariant**: No business logic in Tauri commands or React. No I/O in `clinic-core`.

The core exposes checked integer-Rial arithmetic through `Money` and the
public patient identifier through `PatientId`. Formatting a patient ID is
deterministic. The database allocator supplies its sequence within the
patient insertion transaction. VisitId, BillId, and PaymentId wrap one-based
counters. Each type enforces its own prefix and formats at least six digits.
Formatting and parsing do not allocate a database sequence.

Code Melli and mobile numbers are validated types in clinic-core. Their parsers
and the patient ID parser reuse digit conversion from clinic-i18n. The locale
crate also supplies separate functions for stored text and derived search keys.

Database::open accepts a path, an unwrapped 32-byte key and a backup directory.
It serializes upgrades, verifies migration history and publishes checked encrypted
snapshots. Database::write runs repository changes, counter updates and audit
entries in one immediate transaction. Migration locks exclude repository writers.
Counter values use SQLite signed integers, with NULL marking permanent exhaustion.
The first patient sequence is zero and the other counters start at one.

For a stored instant, clinic-i18n resolves the clinic time zone before converting
the resulting local date to Jalali. Gregorian civil dates such as birthdays
convert directly. Money display accepts signed integer Rials and a display unit.
Desktop calendar previews continue to use the WebView's Persian Intl formatter.

## Tech Stack (SPEC §3)
- **Backend**: Rust stable, edition 2021, `rust-toolchain.toml` pinned
- **Desktop shell**: Tauri 2 (OS WebView — WebView2/WebKitGTK/WKWebView)
- **Frontend**: TypeScript + Next.js (App Router, static export) + Tailwind + shadcn/ui (Radix)
- **Database**: SQLite + SQLCipher via `rusqlite`; migrations via `refinery`
- **Crypto**: `ed25519-dalek`, `hkdf`, `sha2`, `zeroize`, `argon2`
- **Dates**: `time` or `chrono` for Gregorian storage; Jalali in `clinic-i18n`
- **Testing**: `cargo test` + `proptest` + `insta`; Vitest + Testing Library; Playwright E2E

## Design System
- Design tokens as CSS variables in `packages/ui`
- RTL-first: Tailwind logical properties throughout
- Themes: Light, Dark, System — all colors from tokens, no raw hex in components
- Font: Vazirmatn (bundled locally, no network loading)
- Persian digits in display; ASCII in storage/IPC

## Desktop Startup

Each `apps/*/web` workspace exports to `out/`. Its sibling `src-tauri` binary
embeds that export and loads it via Tauri's asset protocol. Both layouts apply
`lang="fa"` and `dir="rtl"`, use the shared shell and theme provider, and load
the bundled fonts. The WebViews use a local-only content security policy.
Tauri hashes the inline scripts in the static Next.js export. The shells
declare zero IPC capabilities.

## License Lock Architecture (SPEC §8.5)
- DB encryption key (DEK) wrapped by KEK = HKDF(license.seed, "clinic-db-kek")
- Without a valid, signed license → DB cannot open
- State machine: Unlicensed → Active → ExpiringSoon → Grace → Expired/Revoked/ClockSuspect/Tampered
- Verification at multiple code paths (startup, DB open, periodic, state transitions)

## Milestones
M0 → M1 → M2 → M3 → M4 → M5 → M6 → M7 → M8 (see SPEC §11)
See [PROGRESS.md](../PROGRESS.md) for current status.
