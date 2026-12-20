# 🦀 IBAN Mod-97, XRechnung Leitweg-ID & BEC Wire-Fraud Verifier (`100% Rust`)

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
