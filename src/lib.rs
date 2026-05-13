//! # scnetocr
//!
//! Rust SDK for the [SCNet OCR API](https://www.scnet.cn/ac/openapi/doc/2.0/moduleapi/api/ocr.html).
//!
//! Supports **31 OCR recognition types** across four categories:
//!
//! | Category | Types |
//! |----------|-------|
//! | General Recognition | `GENERAL` |
//! | Personal Documents | ID card, bank card, social security card, household register, birth certificate, travel permits |
//! | Business Credentials | Business license, social organization certificates, union certificates, etc. |
//! | Financial Invoices | VAT invoice, taxi receipt, train ticket, flight itinerary, vehicle sale invoice, and more |
//!
//! ## Quick Start
//!
//! ```rust,no_run
//! use scnetocr::{OcrClient, OcrType};
//!
//! #[tokio::main]
//! async fn main() -> Result<(), scnetocr::ScnetOcrError> {
//!     let client = OcrClient::new("your-api-key");
//!     let response = client.recognize("path/to/image.jpg", OcrType::IdCard).await?;
//!     println!("{:#?}", response);
//!     Ok(())
//! }
//! ```

pub mod client;
pub mod error;
pub mod types;

pub use client::OcrClient;
pub use error::ScnetOcrError;
pub use types::{
    AirTransportRoute, BankCardElements, BirthCertificateElements, BusTicketElements,
    BusinessLicenseElements, GeneralOcrElements, GeneralOcrResult, GeneralTextBlock,
    GeneralTextChar, GoodsDetail, HkMacauPassElements, HkMainlandPassElements,
    HouseholdRegisterElements, IdCardElements, InvoiceElements, InvoiceGoodsDetail,
    MedicalInvoiceElements, NonTaxBillElements, NonTaxItemDetail, OcrResponse, OcrResultItem,
    OcrType, QuotaInvoiceElements, SocialSecurityCardElements, StampResult,
    TaiwanMainlandPassElements, TaiwanPassElements, TaxCertificateElements, TaxItem,
    TaxiInvoiceElements, TollInvoiceElements, TrainTicketElements, VehicleSaleInvoiceElements,
};
