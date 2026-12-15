# 0004. Fetch the exchange rate asynchronously over HTTPS, as an `f64`

- Status: accepted
- Date: 2026-12-15

## Context

`Utils::tipoCambio()` uses PHP's `SoapClient` against `http://www.banguat.gob.gt/variables/ws/TipoCambio.asmx?wsdl` and returns `referencia`, or `0` on any failure. By management decision (2026-07) it must never throw: consumers skip a rate of `0`.

Checked against the live service on 2026-12-15: the `http://` URL answers `302` to `https://`, and an HTTP client turns a redirected POST into a GET. `https://www.banguat.gob.gt/variables/ws/TipoCambio.asmx` answers the SOAP call (`tests/fixtures/banguat-tipo-cambio-dia.xml` is a recorded response).

## Decision

- `exchange_rate().await -> f64` (feature `banguat`) posts a hand-built SOAP 1.1 envelope (`TipoCambioDia`, `SOAPAction` as in the WSDL) to the HTTPS endpoint and reads the first `<referencia>` with `quick-xml`. No WSDL is fetched.
- Every failure returns `0.0`: no network, timeout (10 seconds), non-2xx status, SOAP fault, XML without a numeric `referencia`. It never returns an error.
- `exchange_rate_at(url)` is public so tests (and proxies) can point at another URL; tests use a local mock server and never touch the network.
- It is `async` because Laravel for Rust runs on tokio; a blocking call would stall a worker.
- The rate is `f64`. PHP hands the decimal to callers as SoapClient decodes it (not verified, the container has no `soap`); callers only compare it with `0` and multiply.

## Consequences

- Dependencies are optional: `reqwest` (HTTP client, rustls) and `quick-xml` (response parsing). Without the feature the crate has none.
- A service that changes its URL needs a new release; `exchange_rate_at` is the escape hatch.
- Callers cannot tell "service down" from a rate of 0, exactly as in PHP; that is the contract.
