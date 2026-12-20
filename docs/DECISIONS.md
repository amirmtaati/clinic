# docs/DECISIONS.md — Architecture Decision Records

## ADR-001: Desktop shell — Tauri 2 + React (SPEC §3)
**Decision**: Use Tauri 2 with React/Next.js frontend.  
**Rationale**: Persian text shaping, RTL, charts, polished UI require a web renderer. Pure-Rust GUI toolkits inadequate. Produces a single executable per app.  
**Consequence**: OS WebView dependency (WebView2 on Windows, WebKitGTK on Linux). Installer must bootstrap WebView2 on Windows if missing.

## ADR-002: Database — SQLite + SQLCipher (SPEC §3)
**Decision**: SQLite via `rusqlite` with `bundled-sqlcipher-vendored-openssl` feature; WAL mode; foreign keys ON.  
**Rationale**: Offline-first, embedded, zero-admin, encrypted at rest. Required by SPEC.  
**Spike needed**: Verify SQLCipher compiles on Windows (MSVC + vendored OpenSSL) and Linux.

## ADR-003: Frontend stack (SPEC §3.3)
**Decision**: TypeScript + Next.js (App Router, static export) + Tailwind CSS + shadcn/ui (Radix).  
**Rationale**: Mature accessible components, RTL-capable, theming via CSS variables, shared with Phase 3 landing page.  
**Constraint**: Static export only — no API routes, SSR, server actions.

## ADR-004: Money representation (SPEC §5.1)
**Decision**: Integer Rials (i64) in a `Money` newtype with checked arithmetic. No floats anywhere.  
**Rationale**: Financial correctness. Required by SPEC.
**Core arithmetic**: Use checked addition, subtraction, and integer
multiplication. Signed amounts represent deltas and net results. Rules that
require non-negative amounts belong to the relevant billing or inventory
operation. Document and test rounding with the first operation that
calculates a fractional Rial.

## ADR-005: License cryptography (SPEC §8.2)
**Decision**: Ed25519 signatures. Public key embedded in both binaries. Private key on license server only.  
**Rationale**: Audited, pure Rust. Required by SPEC.  
**Dev**: Dev key pair in `tools/keygen`, clearly labeled test-only, never committed to release.

## ADR-006: DB key wrapping (SPEC §8.5)
**Decision**: DEK wrapped by KEK = HKDF(license.seed, "clinic-db-kek"). License seed per-license, not machine-bound.  
**Rationale**: Cryptographic lock — DB cannot open without valid signed license. Re-activation on new hardware works with same seed.

## ADR-007: Worker subagent model
**Decision**: Worker subagents use `ninerouter` provider, model `ag/gemini-3.8-flash-high`.  
**Rationale**: Verified functional in harness discovery test.

## ADR-008: Jalali calendar implementation (SPEC §5.2)
**Decision**: Jalali conversion in `clinic-i18n` crate, covered by tests against known date pairs including leap years and year boundaries. Week starts Saturday.  
**Spike needed**: Evaluate `react-day-picker` Persian calendar vs custom component (Step 1c spike).

## ADR-009: PDF/receipt generation (SPEC §4.7)
**Decision**: TBD after spike (Step 1b).  
**Options**: Print stylesheet (CSS → browser print), Rust PDF generation (e.g. `printpdf`), external renderer.  
**Spike needed**: Verify Persian font shaping, RTL layout, embedded font in PDF output.

## ADR-010: Grace / read-only durations (SPEC §8.6)
**Decision**: Grace period = 7 days post-expiry. Pre-expiry warning banner = 14 days. Configuration constants in `clinic-license`.  
**Rationale**: Specified in SPEC §8.6. Documented here per SPEC requirement.

## ADR-011: Static exports inside the M0 desktop shells (SPEC §3.3)

Use the workspace's Next.js and Tailwind frontend stack, including the
already-prototyped Next.js 16 line and Tailwind's first-party PostCSS
adapter. Keep the two binaries in the root Cargo workspace. Depend on
`tauri` and `tauri-build` for the desktop runtime and asset embedding.
Each binary uses the custom asset protocol with a default-deny CSP, with
Tauri's automatic inline-script hashing for the Next.js bootstrap.
Tauri WebDriver exercises the actual assets in Linux CI.

## ADR-012: Reference design for the desktop shell (SPEC §4.1, §4.2, §7, §9.1)

Adapt the Persian workspace and split setup screen from
`amirmtaati/neda-lotfi-clinic` using the shared Clinic tokens and bundled
assets. Section search uses the existing Radix dialog and searches section
names. Sections without typed IPC display their availability explicitly.
The dashboard calendar uses the WebView's Persian calendar for read-only
presentation and navigation, with a Saturday-first week and Tehran's current
civil date. The Rust i18n layer remains authoritative for application dates
and data passed through IPC.

## ADR-013: Calendar display preferences (SPEC §4.1, §5.2, §7)

Use the same calendar UI in the Visits workspace and on the dashboard.
Store the workweek and secondary Gregorian date toggle with other device-local
UI preferences. These settings affect presentation. Booking rules and
clinic-wide working hours belong to the typed IPC-backed settings when
scheduling is integrated.

## ADR-014: Money and patient ID dependencies (SPEC §5.1, §5.4, §10)

Use the existing workspace lockfile version of `thiserror` for typed core
errors. Use `proptest` only in core tests for ID round trips and arithmetic
invariants. Enable its standard library support for test execution.

Patient ID formatting emits the specified uppercase ASCII form. Parsing
accepts Persian and Arabic-Indic decimal digits and rejects leading zeros.
The type converts between text and a sequence. Allocation belongs in the
database transaction that inserts the patient.

## ADR-015: Shared input normalization (SPEC §0, §4.3, §5.5)

Keep locale transformations in clinic-i18n so all domain parsers use the same
three digit scripts. Use the small MIT/Apache-2.0 unicode-normalization crate
for maintained Unicode decomposition and combining-mark tables. Apply these
lossy transformations only to search keys. Stored text retains its marks and
half-spaces. Mobile input accepts the local and E.164 spellings, in any mix of
supported digits. Display emits E.164 for storage, with local digits exposed
separately for presentation.

## ADR-016: Encrypted database initialization and transactional counters

Use rusqlite with bundled SQLCipher and vendored OpenSSL as in ADR-002.
Use refinery for embedded migration history and checksum verification. Use
tempfile to publish a completed encrypted pre-migration snapshot without
overwriting an earlier backup, and zeroize for temporary raw-key encodings.
Serialize migration runners with an OS file lock. Keep the four independent
counters in SQLite and require a live write transaction to allocate an ID.
The caller supplies the unwrapped 32-byte database key. Provisioning and key
wrapping belong to the licensing integration.

Validate persisted migration timestamps with the same RFC 3339 parser as refinery
before invoking its SQLite driver. For the specified bundled SQLCipher build,
scope the SQLite blessing and WTFPL license allowances to sqlcipher-src alone.

## ADR-017: Civil dates and exact Persian display (SPEC §0, §5.1–5.2)

Use ICU4X's Persian calendar for validated civil dates and conversion in both
directions. Use Jiff's bundled IANA database when converting an instant to
the clinic's local date. This keeps the result independent of the host zone
and works offline. Date-only patient fields need no time zone conversion.
Keep presentation in clinic-i18n. Callers pass Money::rials() and select the
display unit. Retain a single fractional Toman digit when needed to show
the exact amount in Rials.

## ADR-018: Offline license boundary (§8)

Use serde and serde_json for strict versioned payloads, base64 for unpadded
URL segments, time for RFC 3339, and ed25519-dalek strict verification on the
original ASCII payload segment. Use RustCrypto SHA-256, HKDF and authenticated
XChaCha20-Poly1305 wrapping with an OS-generated nonce. Keep the 32-byte seed
and unwrapped key out of IPC. Keys are pinned by ID by the host. Development
issuers are separate workspace tools and have no production trust by default.
These maintained MIT/Apache or BSD libraries avoid custom cryptography.
Use a five-minute tolerance for clock rollback and UTC seconds for the
14-day warning and inclusive seven-day grace boundaries.

## ADR-019: Clinic records and desktop contract (§4–6)

Serialize typed Rust requests and replies using serde and generate the
TypeScript declarations with ts-rs. Send Rials as decimal strings so that
the full i64 range survives the WebView. Use opaque public handles for
catalogs. Materialize normalized search text and ICU4X Persian sort keys
when saving a patient. Keep internal row IDs inside SQL. Use the existing
immediate transaction for writes, including the audit record and counter.
Use Argon2id with a random salt for the local owner. These libraries are
MIT/Apache or Unicode licensed and require no external services.

Quantities count whole units of the item's chosen measure. Track carrying
value in Rials. Allocate a proportional share at consumption, rounding to
nearest Rial (half up) and retaining the residual until the last unit.
Negative stock requires a reason. Retain the last known unit cost while
negative, and rebase on the next purchase crossing zero. Voiding requires
an unpaid bill to avoid silently losing receipts without a refund policy.
