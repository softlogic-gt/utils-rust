# 0003. Date conversions return `Option`, and keep Carbon's rollover

- Status: accepted; the rollover part is superseded by [0005](0005-reject-impossible-dates.md)
- Date: 2026-12-15

## Context

`fechaHumanoAMysql` and `fechaMysqlAHumano` catch every parse failure and return a string that looks like a date: `0000-00-00 00:00` and `00-00-0000 00:00`. A caller cannot tell it from a result without comparing strings. Carbon's `createFromFormat` also accepts dates that do not exist and rolls them over instead of failing: `31/02/2023` becomes `2023-03-03`, `00/00/0000` becomes `-0001-11-30`, `25/12/2023 24:00` becomes `2023-12-26 00:00` (cases `dates-human-to-mysql-overflow`, `dates-mysql-to-human`).

## Decision

- `human_to_mysql_date` and `mysql_to_human_date` return `Option<String>`: `None` where PHP returns the sentinel. The sentinels stay available as `HUMAN_TO_MYSQL_FAILURE` and `MYSQL_TO_HUMAN_FAILURE`, so `date.unwrap_or(HUMAN_TO_MYSQL_FAILURE.into())` reproduces PHP.
- ~~The rollover is kept.~~ Superseded by ADR 0005: impossible dates are `None`.
- The separator is a literal string. PHP builds a `format` string from it, so a separator made of format letters (`d`, `m`, `Y`, `H`, `i`, `\`...) means something else there; that is not reproduced.

## Consequences

- Callers that stored the sentinel keep working through the constants.
- Rejecting impossible dates was left open here and is decided in ADR 0005.
