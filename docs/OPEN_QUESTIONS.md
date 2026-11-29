# docs/OPEN_QUESTIONS.md

## OQ-001: Code Melli required for all patients?
**Question**: SPEC §13 assumption 5: v1 requires Code Melli for all patients. What about children or foreigners?  
**Options**: (a) Keep required, block registration without it. (b) Allow alternative ID field.  
**Chosen**: (a) Required in v1 per SPEC §13 assumption 5. Revisit in v2.  
**Impact**: Low — schema designed with nullable extension field possible later.

## OQ-002: Overpayment handling
**Question**: What happens if a payment exceeds bill total?  
**Chosen**: Reject (v1). SPEC §13 assumption 6.  
**Impact**: Validation in `clinic-core` payment logic.

## OQ-003: Jalali calendar component library
**Question**: Use `react-day-picker` with Persian locale or build custom on `clinic-i18n`?  
**Status**: Open — awaiting Step 1c spike result.  
**Decision criteria**: RTL correct, Saturday-first weeks, month/week/day views, accessible.

## OQ-004: PDF/receipt generation approach
**Question**: CSS print stylesheet vs Rust PDF crate vs headless browser rendering?  
**Status**: Open — awaiting Step 1b spike result.  
**Decision criteria**: Persian font shaping correct, RTL layout, embedded font, offline.

## OQ-005: SQLCipher on Windows (MSVC)
**Question**: Does `bundled-sqlcipher-vendored-openssl` compile cleanly on MSVC target?  
**Status**: Open — awaiting Step 1a spike result.
