# scnetocr-rs

Rust SDK & MCP server for the [SCNet OCR API](https://www.scnet.cn/ac/openapi/doc/2.0/moduleapi/api/ocr.html) — 31 document types, zero config.

[中文](README.zh-CN.md)

---

### Features

- **31 OCR types** — general text, ID cards, bank cards, business licenses, VAT invoices, train tickets, flight itineraries, and more
- **Strongly typed** — every document type has its own Rust struct with `Option<String>` fields
- **Full error handling** — HTTP errors, API business errors, file I/O errors, and parse errors are all typed
- **MCP server** — plug into Claude, Cursor, Cline, or any MCP-compatible AI assistant
- **Async** — built on `tokio` + `reqwest`

### Quick Start

Add to your `Cargo.toml`:

```toml
[dependencies]
scnetocr = "0.1"
```

```rust
use scnetocr::{OcrClient, OcrType, IdCardElements};

#[tokio::main]
async fn main() -> Result<(), scnetocr::ScnetOcrError> {
    let client = OcrClient::new("your-api-key");

    // General text recognition
    let resp = client.recognize("photo.png", OcrType::General).await?;
    for item in &resp.data {
        for result in &item.result {
            println!("Confidence: {:.2}%", result.confidence * 100.0);
            // Deserialize elements to a typed struct
            if let Ok(fields) = result.elements_as::<IdCardElements>() {
                println!("Name: {:?}", fields.name);
            }
        }
    }
    Ok(())
}
```

### MCP Server

The MCP server exposes OCR as tools for AI assistants.

```bash
export SCNET_OCR_API_KEY="your-api-key"
cargo run --features mcp --bin scnetocr-mcp
```

Available tools:
| Tool | Description |
|------|-------------|
| `ocr_recognize` | Recognise text/fields from an image file |
| `ocr_list_types` | List all 31 supported OCR types |

### Supported OCR Types

| Category | Types |
|----------|-------|
| General | `GENERAL` |
| Personal Documents | `ID_CARD`, `BANK_CARD`, `SOCIAL_SECURITY_CARD`, `HOUSEHOLD_REGISTER`, `BIRTH_CERTIFICATE`, `HK_MACAU_PASS`, `TAIWAN_PASS`, `TAIWAN_MAINLAND_PASS`, `HK_MAINLAND_PASS` |
| Business Credentials | `BUSINESS_LICENSE`, `SOCIAL_ORG_REG`, `TRADE_UNION_REG`, `PRIVATE_NON_ENTERPRISE_REG`, `INSTITUTION_LEGAL_REG`, `UNIFIED_SOCIAL_CREDIT_REG` |
| Financial Invoices | `VAT_INVOICE`, `VAT_ROLL_INVOICE`, `TAXI_INVOICE`, `TRAIN_TICKET`, `AIRPORT_TICKET`, `VEHICLE_SALE_INVOICE`, `QUOTA_INVOICE`, `TOLL_INVOICE`, `MEDICAL_INVOICE`, `TAX_CERTIFICATE`, `SHIP_TICKET`, `NON_TAX_BILL`, `GENERAL_MACHINE_INVOICE`, `BUS_TICKET` |

### Environment Variables

| Variable | Description |
|----------|-------------|
| `SCNET_OCR_API_KEY` | API key for MCP server authentication |

### License

MIT
