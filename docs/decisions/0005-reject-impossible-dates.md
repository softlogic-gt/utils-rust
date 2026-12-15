# 0005. Reject dates and times that do not exist

- Status: accepted (supersedes the rollover part of [0003](0003-dates-return-option.md))
- Date: 2026-12-15

## Context

Carbon's `createFromFormat` (used by `fechaHumanoAMysql` and `fechaMysqlAHumano` in `v10.1.1`) does not reject impossible values; it rolls them over: `31/02/2023` is `2023-03-03`, `25/13/2023` is `2024-01-25`, `00/00/0000` is `-0001-11-30`, `25/12/2023 24:00` is `2023-12-26 00:00` (cases `dates-human-to-mysql-overflow`, `dates-mysql-to-human`).

## Decision

Both functions return `None` when the month is not 1 to 12, the day does not exist in that month and year (leap years included), the hour is over 23 or the minute over 59. The fixtures keep recording what PHP does; the Rust tests assert `None` for those inputs.

## Consequences

- Silently turning a mistyped date into a different date is a bug; callers now see the failure.
- It only affects new input. Dates already stored by PHP apps are never reparsed by this crate unless the app passes them in, and valid dates convert exactly as before.
- Years are always four digits (`0000` to `9999`), so the negative and five-digit years that rollover produced no longer occur.
- Rows in [parity.md](../parity.md) are `changed`.
