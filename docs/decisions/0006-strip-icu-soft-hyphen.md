# 0006. Never emit the ICU soft hyphen

- Status: accepted
- Date: 2026-12-15

## Context

PHP's `NumberFormatter` (ICU) writes a soft hyphen (U+00AD) inside `seis`, `sete`, `ocho` and `nove` + `cientos` when they multiply a scale word: `nove\u{ad}cientos mil`, `seis\u{ad}cientos millones` (case `spellout-scales`). It is invisible and only hints where a line may break.

## Decision

`spell_out` never emits U+00AD. Its output equals the PHP output with U+00AD removed; the tests compare against the fixtures that way.

## Consequences

- The text is used in documents such as the FEL `TotalenLetras` field sent to SAT, where an invisible character is a defect and breaks string comparison.
- Output differs from PHP's bytes (not its visible text) for 600 to 900 hundreds before `mil`, `millones` and `billones`.
- Rows in [parity.md](../parity.md) are `changed`.
