//! MCP (Model Context Protocol) server for SCNet OCR.
//!
//! Exposes SCNet OCR recognition capabilities as MCP tools that can be used
//! by AI assistants and coding agents (e.g. Claude, Cursor, Cline).
//!
//! # Usage
//!
//! ```bash
//! export SCNET_OCR_API_KEY="your-api-key"
//! cargo run --features mcp --bin scnetocr-mcp
//! ```
//!
//! The server communicates over stdio using the MCP protocol.

use rmcp::{
    handler::server::tool::{Parameters, ToolRouter},
    model::*,
    schemars,
    service::RequestContext,
    tool, tool_handler, tool_router, ServerHandler,
};
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::{env, future::Future, sync::Arc};

use scnetocr::{OcrClient, OcrType};

/// MCP server that provides OCR recognition tools via the SCNet API.
#[derive(Clone)]
pub struct OcrServer {
    client: Arc<OcrClient>,
    tool_router: ToolRouter<OcrServer>,
}

/// Parameters for the `ocr_recognize` tool.
#[derive(Debug, Serialize, Deserialize, schemars::JsonSchema)]
pub struct RecognizeParams {
    /// Absolute path to the image file on the local filesystem.
    pub file_path: String,
    /// OCR recognition type. One of: GENERAL, ID_CARD, BANK_CARD,
    /// SOCIAL_SECURITY_CARD, HOUSEHOLD_REGISTER, BIRTH_CERTIFICATE,
    /// HK_MACAU_PASS, TAIWAN_PASS, TAIWAN_MAINLAND_PASS, HK_MAINLAND_PASS,
    /// BUSINESS_LICENSE, SOCIAL_ORG_REG, TRADE_UNION_REG,
    /// PRIVATE_NON_ENTERPRISE_REG, INSTITUTION_LEGAL_REG,
    /// UNIFIED_SOCIAL_CREDIT_REG, VAT_INVOICE, VAT_ROLL_INVOICE,
    /// TAXI_INVOICE, TRAIN_TICKET, AIRPORT_TICKET, VEHICLE_SALE_INVOICE,
    /// QUOTA_INVOICE, TOLL_INVOICE, MEDICAL_INVOICE, TAX_CERTIFICATE,
    /// SHIP_TICKET, NON_TAX_BILL, GENERAL_MACHINE_INVOICE, BUS_TICKET.
    pub ocr_type: String,
}

/// Parses a string into an [`OcrType`] enum variant.
fn ocr_type_from_str(s: &str) -> Option<OcrType> {
    match s {
        "GENERAL" => Some(OcrType::General),
        "ID_CARD" => Some(OcrType::IdCard),
        "BANK_CARD" => Some(OcrType::BankCard),
        "SOCIAL_SECURITY_CARD" => Some(OcrType::SocialSecurityCard),
        "HOUSEHOLD_REGISTER" => Some(OcrType::HouseholdRegister),
        "BIRTH_CERTIFICATE" => Some(OcrType::BirthCertificate),
        "HK_MACAU_PASS" => Some(OcrType::HkMacauPass),
        "TAIWAN_PASS" => Some(OcrType::TaiwanPass),
        "TAIWAN_MAINLAND_PASS" => Some(OcrType::TaiwanMainlandPass),
        "HK_MAINLAND_PASS" => Some(OcrType::HkMainlandPass),
        "BUSINESS_LICENSE" => Some(OcrType::BusinessLicense),
        "SOCIAL_ORG_REG" => Some(OcrType::SocialOrgReg),
        "TRADE_UNION_REG" => Some(OcrType::TradeUnionReg),
        "PRIVATE_NON_ENTERPRISE_REG" => Some(OcrType::PrivateNonEnterpriseReg),
        "INSTITUTION_LEGAL_REG" => Some(OcrType::InstitutionLegalReg),
        "UNIFIED_SOCIAL_CREDIT_REG" => Some(OcrType::UnifiedSocialCreditReg),
        "VAT_INVOICE" => Some(OcrType::VatInvoice),
        "VAT_ROLL_INVOICE" => Some(OcrType::VatRollInvoice),
        "TAXI_INVOICE" => Some(OcrType::TaxiInvoice),
        "TRAIN_TICKET" => Some(OcrType::TrainTicket),
        "AIRPORT_TICKET" => Some(OcrType::AirportTicket),
        "VEHICLE_SALE_INVOICE" => Some(OcrType::VehicleSaleInvoice),
        "QUOTA_INVOICE" => Some(OcrType::QuotaInvoice),
        "TOLL_INVOICE" => Some(OcrType::TollInvoice),
        "MEDICAL_INVOICE" => Some(OcrType::MedicalInvoice),
        "TAX_CERTIFICATE" => Some(OcrType::TaxCertificate),
        "SHIP_TICKET" => Some(OcrType::ShipTicket),
        "NON_TAX_BILL" => Some(OcrType::NonTaxBill),
        "GENERAL_MACHINE_INVOICE" => Some(OcrType::GeneralMachineInvoice),
        "BUS_TICKET" => Some(OcrType::BusTicket),
        _ => None,
    }
}

#[tool_router]
impl OcrServer {
    pub fn new(api_key: String) -> Self {
        Self {
            client: Arc::new(OcrClient::new(api_key)),
            tool_router: Self::tool_router(),
        }
    }

    /// Recognise text or structured data from an image file.
    #[tool(
        name = "ocr_recognize",
        description = "Recognise text or structured data from an image file using the SCNet OCR API. \
            Supports 31 document types including general text, ID cards, bank cards, \
            business licenses, VAT invoices, train tickets, and more."
    )]
    async fn ocr_recognize(
        &self,
        Parameters(params): Parameters<RecognizeParams>,
    ) -> Result<CallToolResult, ErrorData> {
        let ocr_type = ocr_type_from_str(&params.ocr_type).ok_or_else(|| {
            ErrorData::invalid_params(
                format!(
                    "Unknown ocr_type '{}'. Must be one of: GENERAL, ID_CARD, BANK_CARD, \
                     SOCIAL_SECURITY_CARD, HOUSEHOLD_REGISTER, BIRTH_CERTIFICATE, \
                     HK_MACAU_PASS, TAIWAN_PASS, TAIWAN_MAINLAND_PASS, HK_MAINLAND_PASS, \
                     BUSINESS_LICENSE, SOCIAL_ORG_REG, TRADE_UNION_REG, \
                     PRIVATE_NON_ENTERPRISE_REG, INSTITUTION_LEGAL_REG, \
                     UNIFIED_SOCIAL_CREDIT_REG, VAT_INVOICE, VAT_ROLL_INVOICE, \
                     TAXI_INVOICE, TRAIN_TICKET, AIRPORT_TICKET, VEHICLE_SALE_INVOICE, \
                     QUOTA_INVOICE, TOLL_INVOICE, MEDICAL_INVOICE, TAX_CERTIFICATE, \
                     SHIP_TICKET, NON_TAX_BILL, GENERAL_MACHINE_INVOICE, BUS_TICKET",
                    params.ocr_type
                ),
                None,
            )
        })?;

        let response = self
            .client
            .recognize(&params.file_path, ocr_type)
            .await
            .map_err(|e| ErrorData::internal_error(e.to_string(), None))?;

        let json_str = serde_json::to_string_pretty(&response)
            .map_err(|e| ErrorData::internal_error(e.to_string(), None))?;

        Ok(CallToolResult::success(vec![Content::text(json_str)]))
    }

    /// List all supported OCR recognition types.
    #[tool(
        name = "ocr_list_types",
        description = "List all 31 supported OCR recognition types with their categories"
    )]
    async fn ocr_list_types(&self) -> Result<CallToolResult, ErrorData> {
        let types = json!({
            "general_recognition": ["GENERAL"],
            "personal_documents": [
                "ID_CARD", "BANK_CARD", "SOCIAL_SECURITY_CARD",
                "HOUSEHOLD_REGISTER", "BIRTH_CERTIFICATE",
                "HK_MACAU_PASS", "TAIWAN_PASS",
                "TAIWAN_MAINLAND_PASS", "HK_MAINLAND_PASS"
            ],
            "business_credentials": [
                "BUSINESS_LICENSE", "SOCIAL_ORG_REG", "TRADE_UNION_REG",
                "PRIVATE_NON_ENTERPRISE_REG", "INSTITUTION_LEGAL_REG",
                "UNIFIED_SOCIAL_CREDIT_REG"
            ],
            "financial_invoices": [
                "VAT_INVOICE", "VAT_ROLL_INVOICE", "TAXI_INVOICE",
                "TRAIN_TICKET", "AIRPORT_TICKET", "VEHICLE_SALE_INVOICE",
                "QUOTA_INVOICE", "TOLL_INVOICE", "MEDICAL_INVOICE",
                "TAX_CERTIFICATE", "SHIP_TICKET", "NON_TAX_BILL",
                "GENERAL_MACHINE_INVOICE", "BUS_TICKET"
            ]
        });
        let text = serde_json::to_string_pretty(&types)
            .map_err(|e| ErrorData::internal_error(e.to_string(), None))?;
        Ok(CallToolResult::success(vec![Content::text(text)]))
    }
}

#[tool_handler]
impl ServerHandler for OcrServer {
    fn get_info(&self) -> ServerInfo {
        ServerInfo {
            protocol_version: ProtocolVersion::V_2024_11_05,
            capabilities: ServerCapabilities::builder().enable_tools().build(),
            server_info: Implementation::from_build_env(),
            instructions: Some(
                "SCNet OCR MCP Server — provides OCR recognition for 31 document types. \
                 Use 'ocr_recognize' to recognise text/fields from images. \
                 Use 'ocr_list_types' to see all supported document categories."
                    .to_string(),
            ),
        }
    }

    async fn initialize(
        &self,
        _request: InitializeRequestParam,
        _context: RequestContext<rmcp::RoleServer>,
    ) -> Result<ServerInfo, ErrorData> {
        Ok(self.get_info())
    }
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let api_key = env::var("SCNET_OCR_API_KEY").unwrap_or_else(|_| {
        eprintln!("Warning: SCNET_OCR_API_KEY not set. OCR calls will fail.");
        String::new()
    });

    let server = OcrServer::new(api_key);

    let transport = (tokio::io::stdin(), tokio::io::stdout());
    let service = rmcp::serve_server(server, transport).await?;

    eprintln!("SCNet OCR MCP Server running (stdio)");
    service.waiting().await?;

    Ok(())
}
