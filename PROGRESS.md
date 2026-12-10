# PROGRESS.md

## Milestone: M1 in progress

`clinic-core` now has checked integer-Rial arithmetic and the patient ID
formatter and parser. Tests cover the required identifier vectors, localized
digits, integer limits, and round-trip and arithmetic properties. Code Melli and Iranian mobile parsers now accept localized digits and emit
canonical ASCII identifiers. Shared locale helpers preserve marks and half-spaces
in stored names and fold them in derived search keys.

`clinic-db` opens encrypted WAL databases, validates embedded migration history,
and snapshots existing versions before upgrading. Its immediate transactions
support all four ID counters and append-only audit entries. The crate is ready
for repositories. The desktop shell does not yet provision a key or open a database.

The Rust locale crate converts Jalali and Gregorian civil dates, resolves UTC
timestamps in the clinic's IANA time zone, and formats Persian dates, numbers,
and exact Rial/Toman amounts. Tests cover leap Esfand, Nowruz boundaries,
historical Tehran DST, and the full signed Rial range.

## M0 foundation

The shared UI package now has a Button, light/dark/system theme controls,
an RTL context, bundled fonts, and a Persian catalog. Its package checks run
type checking, format checking, linting, and component tests. The Cargo
workspace and cross-platform CI configuration are already in the repository.

The clinic and installer shells embed their static Next.js exports in Tauri.
Both start with a Persian RTL screen and the shared theme switch. Linux CI
loads both executables through Tauri WebDriver and checks the rendered text,
bundled font, and theme switching. The CI matrix builds both binaries on
Linux, macOS, and Windows.

The clinic shell follows the Neda Lotfi workspace design with a collapsible
sidebar, keyboard section search, a Saturday-first Jalali calendar, and locally
saved dashboard widget layouts. Visits has a dedicated calendar workspace with
date drill-down. Settings controls theme, working weekdays, and optional
Gregorian date display. Calendar display preferences apply to both calendars and
are saved on the current device. Appointment records and scheduling await IPC
integration. The installer has a matching split welcome screen and setup guide.
CI and `pnpm run build:bin` stage the executables in `bin/`.

## Environment (set up, verified)
- PATH needs: ~/.cargo/bin, ~/.local/bin; LIBCLANG_PATH=/usr/lib/llvm-19/lib
- Rust stable 1.100 + clippy, rustfmt, llvm-tools; cargo-deny, cargo-audit, cargo-llvm-cov installed
- System libs OK: GTK3, WebKit2GTK 4.1, libsoup3, appindicator, rsvg, openssl, patchelf; cmake 4.4 (pip --user), clang 19
- Node 24, pnpm 12.8, Playwright Chromium in ~/.cache/ms-playwright, poppler (pdftotext/pdftoppm), Docker daemon OK
- Long builds: launch with `setsid nohup ... &` (aborted tool calls kill plain background jobs)

## Delegation
- Working: `subagent(prompt=..., run_in_background=true)` with provider/model OMITTED (harness default worker; self-reports claude-sonnet-5-5). Tested OK.
- `ninerouter/ag/gemini-3.8-flash-high` no longer resolves; target `gemini-flash-3.8-pro` never existed. User said "go ahead" -> default route accepted.
- Workers see the repo; briefs must say "read WORKER_RULES.md + cited SPEC sections". Parallel: 4 at once OK.

## Spikes

- SQLCipher: the earlier Linux check verified encryption, wrong-key rejection,
  and Persian text round-trip. Windows/MSVC is open.
- A Jalali month-picker prototype includes a screenshot and a browser check
  script. The desktop calendar now provides month, week, and day navigation.
- Browser receipt printing has a prototype. PDF output verification and the
  production renderer decision remain open.

## Next

Continue M1 with the license formats and verification contracts in SPEC §8,
followed by the license state machine and development tools.
