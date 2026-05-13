# scnetocr-rs

[SCNet OCR API](https://www.scnet.cn/ac/openapi/doc/2.0/moduleapi/api/ocr.html) 的 Rust SDK — 支持 31 种文档类型，开箱即用。

[English](README.md)

---

### 功能特性

- **31 种 OCR 识别类型** — 通用文字、身份证、银行卡、营业执照、增值税发票、火车票、航空行程单等
- **强类型设计** — 每种文档类型都有独立的 Rust 结构体
- **完整错误处理** — HTTP 错误、API 业务错误、文件 I/O 错误均有对应错误类型
- **MCP 服务** — 可接入 Claude、Cursor、Cline 等支持 MCP 协议的 AI 助手
- **异步支持** — 基于 `tokio` + `reqwest` 构建

### 快速开始

在 `Cargo.toml` 中添加依赖：

```toml
[dependencies]
scnetocr = "0.1"
```

```rust
use scnetocr::{OcrClient, OcrType};

#[tokio::main]
async fn main() -> Result<(), scnetocr::ScnetOcrError> {
    let client = OcrClient::new("your-api-key");
    let resp = client.recognize("photo.png", OcrType::General).await?;
    println!("{:#?}", resp);
    Ok(())
}
```

### MCP 服务

```bash
export SCNET_OCR_API_KEY="your-api-key"
cargo run --features mcp --bin scnetocr-mcp
```

可用工具：
| 工具 | 说明 |
|------|------|
| `ocr_recognize` | 对图片进行 OCR 识别 |
| `ocr_list_types` | 列出全部 31 种支持的识别类型 |

### 支持的识别类型

| 类别 | 类型 |
|------|------|
| 通用识别 | `GENERAL` |
| 个人证照 | `ID_CARD`, `BANK_CARD`, `SOCIAL_SECURITY_CARD`, `HOUSEHOLD_REGISTER`, `BIRTH_CERTIFICATE`, `HK_MACAU_PASS`, `TAIWAN_PASS`, `TAIWAN_MAINLAND_PASS`, `HK_MAINLAND_PASS` |
| 行业资质 | `BUSINESS_LICENSE`, `SOCIAL_ORG_REG`, `TRADE_UNION_REG`, `PRIVATE_NON_ENTERPRISE_REG`, `INSTITUTION_LEGAL_REG`, `UNIFIED_SOCIAL_CREDIT_REG` |
| 财务票据 | `VAT_INVOICE`, `VAT_ROLL_INVOICE`, `TAXI_INVOICE`, `TRAIN_TICKET`, `AIRPORT_TICKET`, `VEHICLE_SALE_INVOICE`, `QUOTA_INVOICE`, `TOLL_INVOICE`, `MEDICAL_INVOICE`, `TAX_CERTIFICATE`, `SHIP_TICKET`, `NON_TAX_BILL`, `GENERAL_MACHINE_INVOICE`, `BUS_TICKET` |

### 环境变量

| 变量 | 说明 |
|------|------|
| `SCNET_OCR_API_KEY` | MCP 服务端的 API 密钥 |

### 开源协议

MIT
