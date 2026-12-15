#![cfg(feature = "banguat")]

use csgt_utils::{ENDPOINT, exchange_rate_at};
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::TcpListener,
    task::JoinHandle,
};

/// Recorded from the live service with curl on 2026-12-15; see tests/fixtures/README.md.
const DAILY_RATE: &str = include_str!("fixtures/banguat-tipo-cambio-dia.xml");

/// A one-shot HTTP server that answers with `status` and `body`; the join handle yields the request it got.
async fn serve(status: &str, body: &str) -> (String, JoinHandle<String>) {
    let listener = TcpListener::bind("127.0.0.1:0").await.expect("bind");
    let url = format!(
        "http://{}/variables/ws/TipoCambio.asmx",
        listener.local_addr().expect("address")
    );
    let response = format!(
        "HTTP/1.1 {status}\r\nContent-Type: text/xml; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    );

    let handle = tokio::spawn(async move {
        let (mut socket, _) = listener.accept().await.expect("accept");
        let mut request = Vec::new();
        let mut chunk = [0; 4096];

        loop {
            let read = socket.read(&mut chunk).await.expect("read");
            request.extend_from_slice(&chunk[..read]);
            let text = String::from_utf8_lossy(&request);
            let complete = text.split_once("\r\n\r\n").is_some_and(|(head, body)| {
                let length = head
                    .lines()
                    .find_map(|line| {
                        line.to_ascii_lowercase()
                            .strip_prefix("content-length:")
                            .map(|v| v.trim().parse().unwrap_or(0))
                    })
                    .unwrap_or(0);
                body.len() >= length
            });
            if read == 0 || complete {
                break;
            }
        }

        socket.write_all(response.as_bytes()).await.expect("write");
        String::from_utf8_lossy(&request).into_owned()
    });

    (url, handle)
}

#[tokio::test]
async fn returns_the_reference_rate_of_the_day() {
    let (url, _) = serve("200 OK", DAILY_RATE).await;

    assert_eq!(exchange_rate_at(&url).await, 7.65232);
}

#[tokio::test]
async fn posts_the_soap_envelope_php_would_send() {
    let (url, request) = serve("200 OK", DAILY_RATE).await;

    exchange_rate_at(&url).await;
    let request = request.await.expect("request");
    let request_lower = request.to_ascii_lowercase();

    assert!(
        request.starts_with("POST /variables/ws/TipoCambio.asmx HTTP/1.1"),
        "{request}"
    );
    assert!(
        request_lower.contains("soapaction: \"http://www.banguat.gob.gt/variables/ws/tipocambiodia\""),
        "{request}"
    );
    assert!(
        request_lower.contains("content-type: text/xml; charset=utf-8"),
        "{request}"
    );
    assert!(
        request.contains("<TipoCambioDia xmlns=\"http://www.banguat.gob.gt/variables/ws/\"/>"),
        "{request}"
    );
}

#[tokio::test]
async fn a_server_error_is_zero_not_an_error() {
    let (url, _) = serve("500 Internal Server Error", "boom").await;

    assert_eq!(exchange_rate_at(&url).await, 0.0);
}

#[tokio::test]
async fn a_soap_fault_is_zero() {
    let fault = r#"<?xml version="1.0"?><soap:Envelope xmlns:soap="http://schemas.xmlsoap.org/soap/envelope/"><soap:Body><soap:Fault><faultcode>soap:Server</faultcode><faultstring>down</faultstring></soap:Fault></soap:Body></soap:Envelope>"#;
    let (url, _) = serve("500 Internal Server Error", fault).await;

    assert_eq!(exchange_rate_at(&url).await, 0.0);
}

#[tokio::test]
async fn a_response_without_a_rate_is_zero() {
    let empty = DAILY_RATE.replace("<referencia>7.65232</referencia>", "");
    let (url, _) = serve("200 OK", &empty).await;

    assert_eq!(exchange_rate_at(&url).await, 0.0);
}

#[tokio::test]
async fn a_rate_that_is_not_a_number_is_zero() {
    let bad = DAILY_RATE.replace("7.65232", "n/a");
    let (url, _) = serve("200 OK", &bad).await;

    assert_eq!(exchange_rate_at(&url).await, 0.0);
}

#[tokio::test]
async fn a_body_that_is_not_xml_is_zero() {
    let (url, _) = serve("200 OK", "<html><body>maintenance").await;

    assert_eq!(exchange_rate_at(&url).await, 0.0);
}

#[tokio::test]
async fn an_unreachable_service_is_zero() {
    let listener = TcpListener::bind("127.0.0.1:0").await.expect("bind");
    let url = format!("http://{}/", listener.local_addr().expect("address"));
    drop(listener);

    assert_eq!(exchange_rate_at(&url).await, 0.0);
}

#[test]
fn the_default_endpoint_is_banguats_https_service() {
    // Not called: tests must not need the network. The http URL answers 302, which would turn the POST into a GET.
    assert_eq!(ENDPOINT, "https://www.banguat.gob.gt/variables/ws/TipoCambio.asmx");
}
