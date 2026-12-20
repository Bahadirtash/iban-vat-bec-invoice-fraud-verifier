mod guard;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::process::{Command, Stdio};
use std::time::{SystemTime, UNIX_EPOCH};

const EVENT_NAME: &str = "invoice_fraud_verified";

fn sha256_hex(b: &[u8]) -> String {
    let mut h = Sha256::new();
    h.update(b);
    h.finalize().iter().map(|x| format!("{:02x}", x)).collect()
}

pub fn validate_iban_mod97(raw: &str) -> bool {
    let clean: String = raw
        .chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .map(|c| c.to_ascii_uppercase())
        .collect();
    if clean.len() < 15 || clean.len() > 34 {
        return false;
    }
    let rearranged = format!("{}{}", &clean[4..], &clean[..4]);
    let mut rem: u64 = 0;
    for ch in rearranged.chars() {
        if ch.is_ascii_digit() {
            rem = (rem * 10 + (ch as u64 - '0' as u64)) % 97;
        } else if ch.is_ascii_uppercase() {
            let val = (ch as u64 - 'A' as u64) + 10;
            rem = (rem * 100 + val) % 97;
        } else {
            return false;
        }
    }
    rem == 1
}

pub fn levenshtein(a: &str, b: &str) -> usize {
    let ac: Vec<char> = a.chars().collect();
    let bc: Vec<char> = b.chars().collect();
    let mut prev: Vec<usize> = (0..=bc.len()).collect();
    let mut curr = vec![0usize; bc.len() + 1];
    for (i, &ca) in ac.iter().enumerate() {
        curr[0] = i + 1;
        for (j, &cb) in bc.iter().enumerate() {
            let cost = if ca == cb { 0 } else { 1 };
            curr[j + 1] = (prev[j + 1] + 1).min(curr[j] + 1).min(prev[j] + cost);
        }
        std::mem::swap(&mut prev, &mut curr);
    }
    prev[bc.len()]
}

pub fn verify_invoice_item(item: &Value) -> Value {
    let iban = item.get("iban").and_then(|s| s.as_str()).unwrap_or("");
    let sender_domain = item
        .get("senderDomain")
        .and_then(|s| s.as_str())
        .unwrap_or("")
        .trim()
        .to_ascii_lowercase();
    let trusted_domain = item
        .get("trustedSupplierDomain")
        .and_then(|s| s.as_str())
        .unwrap_or("")
        .trim()
        .to_ascii_lowercase();
    let leitweg_id = item.get("leitwegId").and_then(|s| s.as_str()).unwrap_or("").trim();

    let clean_iban: String = iban
        .chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .map(|c| c.to_ascii_uppercase())
        .collect();
    let iban_valid = validate_iban_mod97(&clean_iban);
    let punycode_trap = sender_domain.contains("xn--");
    let edit_dist = if !sender_domain.is_empty() && !trusted_domain.is_empty() {
        levenshtein(&sender_domain, &trusted_domain)
    } else {
        0
    };
    let bec_lookalike = (!sender_domain.is_empty() && !trusted_domain.is_empty() && edit_dist > 0 && edit_dist <= 2) || punycode_trap;
    let exact_domain_mismatch = !sender_domain.is_empty() && !trusted_domain.is_empty() && sender_domain != trusted_domain;

    let leitweg_valid = if leitweg_id.is_empty() {
        true
    } else {
        let parts: Vec<&str> = leitweg_id.split('-').collect();
        parts.len() == 3 && parts[0].chars().all(|c| c.is_ascii_digit()) && parts[2].len() == 2 && parts[2].chars().all(|c| c.is_ascii_digit())
    };

    let verdict = if !iban_valid {
        "BLOCK_INVALID_IBAN_MOD97"
    } else if bec_lookalike {
        "CRITICAL_BLOCK_BEC_TYPOSQUAT_DOMAIN"
    } else if exact_domain_mismatch {
        "HOLD_SUPPLIER_DOMAIN_MISMATCH"
    } else if !leitweg_valid {
        "WARN_INVALID_LEITWEG_ID"
    } else {
        "PASS_SAFE_TO_PAY"
    };

    json!({
        "iban": clean_iban,
        "ibanCountry": if clean_iban.len() >= 2 { &clean_iban[0..2] } else { "" },
        "ibanMod97Valid": iban_valid,
        "senderDomain": sender_domain,
        "trustedSupplierDomain": trusted_domain,
        "becLookalikeDetected": bec_lookalike,
        "domainEditDistance": edit_dist,
        "leitwegIdValid": leitweg_valid,
        "wireTransferVerdict": verdict
    })
}

fn charge_apify_events(count: usize) {
    if count == 0 { return; }
    let (Ok(token), Ok(run_id)) = (std::env::var("APIFY_TOKEN"), std::env::var("APIFY_ACTOR_RUN_ID")) else { return; };
    let ns = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_nanos();
    let idem = &sha256_hex(format!("{run_id}:{ns}").as_bytes())[..32];
    let body = json!({ "eventName": EVENT_NAME, "count": count }).to_string();
    let cfg = format!(
        "header = \"Authorization: Bearer {}\"\nheader = \"idempotency-key: {idem}\"\nheader = \"Content-Type: application/json\"\n",
        token.replace('"', "")
    );
    let url = format!("https://api.apify.com/v2/actor-runs/{run_id}/charge");
    if let Ok(mut c) = Command::new("/usr/bin/curl")
        .args(["-sS", "--max-time", "8", "-X", "POST", "-K", "-", "-d", &body, &url])
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .spawn()
    {
        if let Some(mut s) = c.stdin.take() { let _ = s.write_all(cfg.as_bytes()); }
        let _ = c.wait();
    }
}

fn run_batch_actor() -> bool {
    let origin = std::env::var("APIFY_META_ORIGIN").unwrap_or_default();
    if origin.eq_ignore_ascii_case("STANDBY") { return false; }
    let (Ok(ds_id), Ok(kvs_id), Ok(token)) = (
        std::env::var("APIFY_DEFAULT_DATASET_ID"),
        std::env::var("APIFY_DEFAULT_KEY_VALUE_STORE_ID"),
        std::env::var("APIFY_TOKEN"),
    ) else { return false; };

    let auth = format!("header = \"Authorization: Bearer {}\"\n", token.replace('"', ""));
    let in_url = format!("https://api.apify.com/v2/key-value-stores/{kvs_id}/records/INPUT");
    let mut input_val = Value::Null;
    if let Ok(mut c) = Command::new("/usr/bin/curl")
        .args(["-sS", "--max-time", "8", "-K", "-", &in_url])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
    {
        if let Some(mut s) = c.stdin.take() { let _ = s.write_all(auth.as_bytes()); }
        if let Ok(o) = c.wait_with_output() { input_val = serde_json::from_slice(&o.stdout).unwrap_or(Value::Null); }
    }

    let checks: Vec<Value> = if let Some(arr) = input_val.get("invoices").and_then(|a| a.as_array()) {
        arr.clone()
    } else if input_val.get("iban").is_some() {
        vec![input_val]
    } else {
        vec![json!({
            "iban": "DE89370400440532013000",
            "senderDomain": "siemens.com",
            "trustedSupplierDomain": "siemens.com",
            "leitwegId": "991-12345-67"
        })]
    };

    let rows: Vec<Value> = checks.iter().take(500).map(verify_invoice_item).collect();
    let payload = serde_json::to_string(&rows).unwrap_or_else(|_| "[]".into());
    let ds_url = format!("https://api.apify.com/v2/datasets/{ds_id}/items");
    if let Ok(mut c) = Command::new("/usr/bin/curl")
        .args(["-sS", "--max-time", "15", "-X", "POST", "-K", "-", "-H", "Content-Type: application/json", "-d", &payload, &ds_url])
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .spawn()
    {
        if let Some(mut s) = c.stdin.take() { let _ = s.write_all(auth.as_bytes()); }
        let _ = c.wait();
    }
    charge_apify_events(rows.len());
    true
}

fn handle_http(mut stream: TcpStream) {
    let mut reader = BufReader::new(&stream);
    let mut first = String::new();
    if reader.read_line(&mut first).unwrap_or(0) == 0 { return; }
    let mut parts = first.trim().split_whitespace();
    let method = parts.next().unwrap_or("");
    let path = parts.next().unwrap_or("/");
    let mut content_len = 0usize;
    let mut gw_secret = String::new();
    loop {
        let mut line = String::new();
        if reader.read_line(&mut line).unwrap_or(0) == 0 || line == "\r\n" || line == "\n" { break; }
        if line.to_ascii_lowercase().starts_with("x-mcpize-proxy-secret:") { gw_secret = line.splitn(2, ':').nth(1).unwrap_or("").trim().to_string(); }
        if let Some((k, v)) = line.split_once(':') {
            if k.trim().eq_ignore_ascii_case("content-length") { content_len = v.trim().parse().unwrap_or(0); }
        }
    }
    let mut body = vec![0u8; content_len.min(1024 * 1024)];
    if content_len > 0 { let _ = reader.read_exact(&mut body); }

    let send = |st: &mut TcpStream, code: u16, txt: &str| {
        let r = format!("HTTP/1.1 {code} OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{txt}", txt.len());
        let _ = st.write_all(r.as_bytes());
    };

    if method == "GET" {
        send(&mut stream, 200, r#"{"service":"iban-vat-bec-invoice-fraud-verifier","status":"ready","engine":"100% Rust"}"#);
        return;
    }
    if method == "POST" && path.starts_with("/mcp") && !guard::gateway_allows(&gw_secret) {
        send(&mut stream, 401, r#"{"error":"unauthorized gateway"}"#);
        return;
    }
    if method == "POST" && path.starts_with("/mcp") {
        let rpc: Value = serde_json::from_slice(&body).unwrap_or(Value::Null);
        let m = rpc.get("method").and_then(|s| s.as_str()).unwrap_or("");
        let id = rpc.get("id").cloned().unwrap_or(Value::Null);
        let resp = match m {
            "initialize" => json!({"jsonrpc":"2.0","id":id,"result":{"protocolVersion":"2024-11-05","capabilities":{"tools":{}},"serverInfo":{"name":"iban-vat-bec-invoice-fraud-verifier","version":"1.0.0"}}}),
            "tools/list" => json!({"jsonrpc":"2.0","id":id,"result":{"tools":[{"name":"verify_wire_transfer_invoice","description":"Validate ISO-13616 Mod-97 IBAN, German Leitweg-ID, and BEC typosquatting domain fraud before wire transfer.","inputSchema":{"type":"object","properties":{"iban":{"type":"string"},"senderDomain":{"type":"string"},"trustedSupplierDomain":{"type":"string"},"leitwegId":{"type":"string"}},"required":["iban"]}}]}}),
            "tools/call" => {
                let args = rpc.pointer("/params/arguments").cloned().unwrap_or_else(|| json!({}));
                let res = verify_invoice_item(&args);
                charge_apify_events(1);
                json!({"jsonrpc":"2.0","id":id,"result":{"content":[{"type":"text","text":serde_json::to_string_pretty(&res).unwrap_or_default()}]}})
            }
            _ => json!({"jsonrpc":"2.0","id":id,"result":{}}),
        };
        send(&mut stream, 200, &resp.to_string());
        return;
    }
    send(&mut stream, 404, r#"{"error":"Not found"}"#);
}

fn main() {
    if run_batch_actor() { return; }
    let port = std::env::var("ACTOR_STANDBY_PORT").or_else(|_| std::env::var("PORT")).ok().and_then(|s| s.parse::<u16>().ok()).unwrap_or(8080);
    let listener = TcpListener::bind(format!("0.0.0.0:{port}")).expect("bind");
    for s in listener.incoming().flatten() { std::thread::spawn(|| handle_http(s)); }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blocks_bec_typosquat_supplier_domain() {
        let item = json!({
            "iban": "DE89370400440532013000",
            "senderDomain": "slemens.com",
            "trustedSupplierDomain": "siemens.com"
        });
        let res = verify_invoice_item(&item);
        assert_eq!(res["ibanMod97Valid"], true);
        assert_eq!(res["becLookalikeDetected"], true);
        assert_eq!(res["wireTransferVerdict"], "CRITICAL_BLOCK_BEC_TYPOSQUAT_DOMAIN");
    }
}
