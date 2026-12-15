# Test fixtures

`banguat-tipo-cambio-dia.xml` is the body of a real response from Banguat's `TipoCambioDia` operation, recorded once
with curl on 2026-12-15:

```sh
curl -X POST https://www.banguat.gob.gt/variables/ws/TipoCambio.asmx \
  -H 'Content-Type: text/xml; charset=utf-8' \
  -H 'SOAPAction: "http://www.banguat.gob.gt/variables/ws/TipoCambioDia"' \
  --data '<?xml version="1.0" encoding="utf-8"?><soap:Envelope xmlns:soap="http://schemas.xmlsoap.org/soap/envelope/"><soap:Body><TipoCambioDia xmlns="http://www.banguat.gob.gt/variables/ws/" /></soap:Body></soap:Envelope>'
```

The tests serve it from a local mock server; they never call the live service.
