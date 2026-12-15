use std::time::Duration;

use quick_xml::{Reader, events::Event};

/// Banguat's exchange-rate web service. The `http://` URL PHP used answers `302` to this one.
pub const ENDPOINT: &str = "https://www.banguat.gob.gt/variables/ws/TipoCambio.asmx";

const SOAP_ACTION: &str = "\"http://www.banguat.gob.gt/variables/ws/TipoCambioDia\"";
const REQUEST: &str = concat!(
    r#"<?xml version="1.0" encoding="utf-8"?>"#,
    r#"<soap:Envelope xmlns:soap="http://schemas.xmlsoap.org/soap/envelope/"><soap:Body>"#,
    r#"<TipoCambioDia xmlns="http://www.banguat.gob.gt/variables/ws/"/>"#,
    "</soap:Body></soap:Envelope>"
);
const TIMEOUT: Duration = Duration::from_secs(10);

/// Banguat's reference exchange rate (quetzales per US dollar) for today, or `0.0` when the service fails.
///
/// Returning zero instead of an error is a contract: consuming projects skip a rate of `0`. It covers every
/// failure: no network, a timeout, an HTTP error, a SOAP fault and an unreadable answer.
pub async fn exchange_rate() -> f64 {
    exchange_rate_at(ENDPOINT).await
}

/// Like [`exchange_rate`], against another URL (a mock server, a proxy).
pub async fn exchange_rate_at(endpoint: &str) -> f64 {
    request(endpoint)
        .await
        .as_deref()
        .and_then(reference_rate)
        .unwrap_or(0.0)
}

async fn request(endpoint: &str) -> Option<String> {
    reqwest::Client::new()
        .post(endpoint)
        .timeout(TIMEOUT)
        .header("Content-Type", "text/xml; charset=utf-8")
        .header("SOAPAction", SOAP_ACTION)
        .body(REQUEST)
        .send()
        .await
        .ok()?
        .error_for_status()
        .ok()?
        .text()
        .await
        .ok()
}

/// The text of the first `<referencia>` element, which is `TipoCambioDiaResult/CambioDolar/VarDolar/referencia`.
fn reference_rate(body: &str) -> Option<f64> {
    let mut reader = Reader::from_str(body);
    let mut in_reference = false;

    loop {
        match reader.read_event().ok()? {
            Event::Start(element) => in_reference = element.local_name().into_inner() == "referencia",
            Event::Text(text) if in_reference => return text.xml10_content().trim().parse().ok(),
            Event::Eof => return None,
            _ => in_reference = false,
        }
    }
}
