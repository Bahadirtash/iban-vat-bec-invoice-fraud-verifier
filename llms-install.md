# Installing BahaTech SEPA IBAN Mod-97 & BEC Invoice Fraud Verifier in Cline

This server is written in **100% memory-safe Rust** (`std` + `serde_json`, zero Node/Python runtime dependencies) and supports **Streamable-HTTP MCP** with SSRF IP-pinning.

## Option 1 — Zero-Install Remote Endpoint (Fastest)

Add this remote MCP server URL to your Cline `cline_mcp_settings.json`:

```json
{
  "mcpServers": {
    "iban-vat-bec-invoice-fraud-verifier": {
      "url": "https://bahatech-revenue-engine-5imrbgsjoq-ew.a.run.app",
      "transportType": "streamableHttp"
    }
  }
}
```

- **Apify Store Managed Hosting:** https://apify.com/bahatech/iban-vat-bec-invoice-fraud-verifier
- **Full Offline Lifetime License ($149):** https://omni.bahatechsoftware.com/kasakalkan-iban-pdf-forensics.html

## Option 2 — Build & Run Locally (100% Rust)

```bash
git clone https://github.com/Bahadirtash/iban-vat-bec-invoice-fraud-verifier.git
cd iban-vat-bec-invoice-fraud-verifier
cargo build --release
PORT=8080 ./target/release/iban-vat-bec-invoice-fraud-verifier
```

Then point Cline at `http://127.0.0.1:8080/mcp` using `streamableHttp` transport.
Verify health with `curl -s http://127.0.0.1:8080/health`.
