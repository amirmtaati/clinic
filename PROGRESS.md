# PROGRESS.md

## Milestone: Step 1 (spikes) -> M0. Repo is docs + config only, no app code yet.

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

## In flight (4 workers)
- 1b Persian PDF spike (spikes/pdf-receipt) | 1c Jalali calendar spike (spikes/jalali-calendar)
- R1 Rust crates scaffold + deny + CI (crates/, .github/) | U1 packages/ui skeleton + lints (packages/ui)

## Spikes
- 1a SQLCipher/Linux: PASSED (verified: encrypted at rest, wrong key rejected, Persian round-trip, SQLCipher 4.5.3). Windows/MSVC: unverifiable here -> CI.
- 1b Persian PDF: UNVERIFIED. Prior worker only claimed; no real PDF produced. Plan: Chromium print via Playwright, check pdffonts/pdftotext/PNG.
- 1c Jalali calendar: UNVERIFIED. Prior worker produced nothing. Plan: react-day-picker v9 persian + Next static export.

## Repo init done
git (main), Cargo workspace (lints: forbid unsafe, deny unwrap/expect/panic...), rust-toolchain.toml, pnpm-workspace.yaml, .gitignore, .editorconfig. No commit yet.

## Exact next step
Resolve worker model route, then redo spikes 1b and 1c, then M0 task 1 (workspace + CI).
