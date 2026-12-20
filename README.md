# 🦀 IBAN Mod-97, XRechnung Leitweg-ID & BEC Wire-Fraud Verifier (`100% Rust`)

<!-- BAHATECH-MULTI-CHANNEL-START -->
## Enterprise Offline License, Cloud API & AI Agent Endpoint

- **Full Offline Lifetime License (`$0/mo`, zero cloud upload):** [KasaKalkan (IBANGuard) — Proforma PDF Forensics & BEC IBAN Guard — $149](https://omni.bahatechsoftware.com/kasakalkan-iban-pdf-forensics.html)  
  *Need all 14 compliance & cybersecurity suites + Chrome MV3 Extensions?* [Omni All-14 Master Pass — $499](https://omni.bahatechsoftware.com/#bundle)
- **Hosted Cloud API (Pay-Per-Event, zero setup):** [Apify Store — `bahatech/iban-vat-bec-invoice-fraud-verifier`](https://apify.com/bahatech/iban-vat-bec-invoice-fraud-verifier)
- **AI Agent Pay-Per-Call (`x402` v2 Base Mainnet USDC, PayAI Bazaar indexed):** [`https://bahatech-revenue-engine-5imrbgsjoq-ew.a.run.app`](https://bahatech-revenue-engine-5imrbgsjoq-ew.a.run.app)

### Run as a CI/CD GitHub Action (`$0`)
```yaml
name: Compliance Check
on: [push, pull_request]
jobs:
  audit:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - uses: Bahadirtash/iban-vat-bec-invoice-fraud-verifier@v1
        with:
          iban: "DE89370400440532013000"
          sender_domain: "supplier-billing.co"
          trusted_supplier_domain: "supplier.de"
```

<!-- BAHATECH-MULTI-CHANNEL-END -->

[![Bahadirtash/iban-vat-bec-invoice-fraud-verifier MCP server](https://glama.ai/mcp/servers/Bahadirtash/iban-vat-bec-invoice-fraud-verifier/badges/score.svg)](https://glama.ai/mcp/servers/Bahadirtash/iban-vat-bec-invoice-fraud-verifier)

Bank-grade **100% Pure Rust** ISO-13616 **IBAN Mod-97**, EU VAT / German **XRechnung `Leitweg-ID`** validator, and **Business Email Compromise (BEC) Wire-Fraud Detector** + **Standby MCP Server (`/mcp`)**.

## Stop Forged Supplier Bank Changes Before Wire Execution
Designed to sit inside **n8n, Make.com, Zapier, SAP/DATEV/ERP accounts-payable pipelines, and AI Finance Agents**, this Actor verifies every incoming supplier invoice before treasury approval:

1. **ISO-13616 Modulo-97 Mathematical Checksum:** Rejects mistyped or forged IBANs across 80+ SEPA and international banking jurisdictions.
2. **Jurisdiction Mismatch Detection:** Alerts when a supplier's expected country/VAT jurisdiction differs from the bank IBAN country prefix (classic offshore BEC diversion pattern).
3. **Levenshtein Lookalike Domain Spoofing Detection:** Catches typosquatted invoice sender domains (`1–2` edit distance from `trustedDomain`, e.g., `acme-gmbh.co` vs `acme-gmbh.com`) + live MX/SPF/DMARC sender verification.
4. **German B2G/B2B E-Invoicing (`EN 16931` / `XRechnung`):** Validates `Leitweg-ID` routing codes and EU VAT syntax.

## Example Input JSON
```json
{
  "invoices": [
    {
      "supplierName": "BahaTech Software",
      "iban": "DE89370400440532013000",
      "expectedCountry": "DE",
      "vatId": "DE123456789",
      "senderDomain": "bahatechsoftware.com",
      "trustedDomain": "bahatechsoftware.com"
    }
  ]
}
```

## Full PDF Tamper Forensics & Sealed Supplier Vault
For offline PDF `/ModDate` & incremental-save tamper forensics (`KasaKalkan`), visit **[omni.bahatechsoftware.com/kasakalkan-iban-pdf-forensics.html](https://omni.bahatechsoftware.com/kasakalkan-iban-pdf-forensics.html)**.

---

## Inspect & Test Online (Glama MCP Directory)

Inspect exported MCP tool schemas on [Glama MCP Servers](https://glama.ai/mcp/servers/Bahadirtash/iban-vat-bec-invoice-fraud-verifier) or test JSON-RPC calls with [MCP Inspector](https://glama.ai/mcp/inspector).

<!-- BAHATECH-ECOSYSTEM-START -->

## Official Packages, Extensions & Pro License

- **crates.io (100% Pure Rust CLI):** `cargo install iban-vat-bec-invoice-fraud-verifier` — [https://crates.io/crates/iban-vat-bec-invoice-fraud-verifier](https://crates.io/crates/iban-vat-bec-invoice-fraud-verifier)
- **Glama.ai MCP Directory:** [https://glama.ai/mcp/servers/@Bahadirtash/iban-vat-bec-invoice-fraud-verifier](https://glama.ai/mcp/servers/@Bahadirtash/iban-vat-bec-invoice-fraud-verifier)
- **Mozilla Firefox Add-on:** [https://addons.mozilla.org/en-US/firefox/addon/kasakalkan-iban-wire-fraud-gua/](https://addons.mozilla.org/en-US/firefox/addon/kasakalkan-iban-wire-fraud-gua/)
- **Open VSX (Cursor / Windsurf / VSCodium, Verified):** [https://open-vsx.org/extension/bahatech/kasakalkan-iban-bec](https://open-vsx.org/extension/bahatech/kasakalkan-iban-bec)
- **24/7 x402 v2 / MonetizedMCP Endpoint (Base USDC):** `https://bahatech-revenue-engine-5imrbgsjoq-ew.a.run.app/mcp`
- **Interactive Compliance Guide:** [https://omni.bahatechsoftware.com/guides/sepa-iban-mod97-bec-wire-fraud-prevention.html](https://omni.bahatechsoftware.com/guides/sepa-iban-mod97-bec-wire-fraud-prevention.html)
- **Instant Pro / Master Pass License (Polar.sh — Card / Apple Pay / Google Pay):** [Buy via Polar.sh](https://buy.polar.sh/polar_cl_61JWAghFbu4Do1uI6s8JU2cqsK2lt2JshgEVS23QU0S) • [All 15 Suites Storefront](https://omni.bahatechsoftware.com)

<!-- BAHATECH-ECOSYSTEM-END -->
