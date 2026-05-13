//! Type definitions for the SCNet OCR API.
//!
//! This module contains all request, response, and element types corresponding
//! to the 31 supported OCR recognition categories.

use serde::{Deserialize, Serialize};
use std::fmt;

// ---------------------------------------------------------------------------
// OcrType — the 31 recognition categories
// ---------------------------------------------------------------------------

/// OCR recognition type enum covering all 31 supported document categories.
///
/// Each variant maps directly to the `ocrType` string parameter required by the API.
///
/// # Categories
///
/// - **General Recognition**: [`OcrType::General`]
/// - **Personal Documents**: ID card, bank card, social security card, household
///   register, birth certificate, HK/Macau/Taiwan travel passes
/// - **Business Credentials**: business license, social organization certificates,
///   union certificates, etc.
/// - **Financial Invoices**: VAT invoices, taxi receipts, train tickets, flight
///   itineraries, and more
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
pub enum OcrType {
    /// 通用文字识别 (General text recognition)
    #[serde(rename = "GENERAL")]
    General,

    // -- Personal documents --------------------------------------------------
    /// 居民身份证 (National ID card)
    #[serde(rename = "ID_CARD")]
    IdCard,
    /// 银行卡 (Bank card)
    #[serde(rename = "BANK_CARD")]
    BankCard,
    /// 社保卡 (Social security card)
    #[serde(rename = "SOCIAL_SECURITY_CARD")]
    SocialSecurityCard,
    /// 户口本 (Household register)
    #[serde(rename = "HOUSEHOLD_REGISTER")]
    HouseholdRegister,
    /// 出生医学证明 (Birth medical certificate)
    #[serde(rename = "BIRTH_CERTIFICATE")]
    BirthCertificate,
    /// 往来港澳通行证 (HK/Macau travel permit)
    #[serde(rename = "HK_MACAU_PASS")]
    HkMacauPass,
    /// 往来台湾通行证 (Taiwan travel permit)
    #[serde(rename = "TAIWAN_PASS")]
    TaiwanPass,
    /// 台湾居民来往大陆通行证 (Taiwan resident mainland travel permit)
    #[serde(rename = "TAIWAN_MAINLAND_PASS")]
    TaiwanMainlandPass,
    /// 港澳居民来往内地通行证 (HK/Macau resident mainland travel permit)
    #[serde(rename = "HK_MAINLAND_PASS")]
    HkMainlandPass,

    // -- Business credentials ------------------------------------------------
    /// 营业执照 (Business license)
    #[serde(rename = "BUSINESS_LICENSE")]
    BusinessLicense,
    /// 社会团体法人登记证书 (Social organization registration certificate)
    #[serde(rename = "SOCIAL_ORG_REG")]
    SocialOrgReg,
    /// 工会法人资格证书 (Trade union legal person qualification certificate)
    #[serde(rename = "TRADE_UNION_REG")]
    TradeUnionReg,
    /// 民办非企业单位登记证书 (Private non-enterprise unit registration certificate)
    #[serde(rename = "PRIVATE_NON_ENTERPRISE_REG")]
    PrivateNonEnterpriseReg,
    /// 事业单位法人证书 (Public institution legal person certificate)
    #[serde(rename = "INSTITUTION_LEGAL_REG")]
    InstitutionLegalReg,
    /// 统一社会信用代码证书 (Unified social credit code certificate)
    #[serde(rename = "UNIFIED_SOCIAL_CREDIT_REG")]
    UnifiedSocialCreditReg,

    // -- Financial invoices --------------------------------------------------
    /// 增值税发票 (VAT invoice)
    #[serde(rename = "VAT_INVOICE")]
    VatInvoice,
    /// 增值税卷票 (VAT roll invoice)
    #[serde(rename = "VAT_ROLL_INVOICE")]
    VatRollInvoice,
    /// 出租车发票 (Taxi receipt)
    #[serde(rename = "TAXI_INVOICE")]
    TaxiInvoice,
    /// 火车票 (Train ticket)
    #[serde(rename = "TRAIN_TICKET")]
    TrainTicket,
    /// 航空运输电子客票行程单 (Flight e-ticket itinerary)
    #[serde(rename = "AIRPORT_TICKET")]
    AirportTicket,
    /// 机动车销售统一发票 (Vehicle sale invoice)
    #[serde(rename = "VEHICLE_SALE_INVOICE")]
    VehicleSaleInvoice,
    /// 定额发票 (Quota / fixed-amount invoice)
    #[serde(rename = "QUOTA_INVOICE")]
    QuotaInvoice,
    /// 过路过桥费发票 (Toll invoice)
    #[serde(rename = "TOLL_INVOICE")]
    TollInvoice,
    /// 医疗门诊发票 (Medical outpatient invoice)
    #[serde(rename = "MEDICAL_INVOICE")]
    MedicalInvoice,
    /// 税收完税证明 (Tax payment certificate)
    #[serde(rename = "TAX_CERTIFICATE")]
    TaxCertificate,
    /// 船票 (Ship ticket)
    #[serde(rename = "SHIP_TICKET")]
    ShipTicket,
    /// 非税票据 (Non-tax bill)
    #[serde(rename = "NON_TAX_BILL")]
    NonTaxBill,
    /// 通用机打发票 (General machine-printed invoice)
    #[serde(rename = "GENERAL_MACHINE_INVOICE")]
    GeneralMachineInvoice,
    /// 汽车票 (Bus ticket)
    #[serde(rename = "BUS_TICKET")]
    BusTicket,
}

impl fmt::Display for OcrType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::General => "GENERAL",
            Self::IdCard => "ID_CARD",
            Self::BankCard => "BANK_CARD",
            Self::SocialSecurityCard => "SOCIAL_SECURITY_CARD",
            Self::HouseholdRegister => "HOUSEHOLD_REGISTER",
            Self::BirthCertificate => "BIRTH_CERTIFICATE",
            Self::HkMacauPass => "HK_MACAU_PASS",
            Self::TaiwanPass => "TAIWAN_PASS",
            Self::TaiwanMainlandPass => "TAIWAN_MAINLAND_PASS",
            Self::HkMainlandPass => "HK_MAINLAND_PASS",
            Self::BusinessLicense => "BUSINESS_LICENSE",
            Self::SocialOrgReg => "SOCIAL_ORG_REG",
            Self::TradeUnionReg => "TRADE_UNION_REG",
            Self::PrivateNonEnterpriseReg => "PRIVATE_NON_ENTERPRISE_REG",
            Self::InstitutionLegalReg => "INSTITUTION_LEGAL_REG",
            Self::UnifiedSocialCreditReg => "UNIFIED_SOCIAL_CREDIT_REG",
            Self::VatInvoice => "VAT_INVOICE",
            Self::VatRollInvoice => "VAT_ROLL_INVOICE",
            Self::TaxiInvoice => "TAXI_INVOICE",
            Self::TrainTicket => "TRAIN_TICKET",
            Self::AirportTicket => "AIRPORT_TICKET",
            Self::VehicleSaleInvoice => "VEHICLE_SALE_INVOICE",
            Self::QuotaInvoice => "QUOTA_INVOICE",
            Self::TollInvoice => "TOLL_INVOICE",
            Self::MedicalInvoice => "MEDICAL_INVOICE",
            Self::TaxCertificate => "TAX_CERTIFICATE",
            Self::ShipTicket => "SHIP_TICKET",
            Self::NonTaxBill => "NON_TAX_BILL",
            Self::GeneralMachineInvoice => "GENERAL_MACHINE_INVOICE",
            Self::BusTicket => "BUS_TICKET",
        };
        write!(f, "{s}")
    }
}

// ---------------------------------------------------------------------------
// API response envelope
// ---------------------------------------------------------------------------

/// Top-level response returned by the SCNet OCR endpoint.
///
/// The `data` field contains one entry per submitted file.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OcrResponse {
    /// Response code (`"200"` or `"0"` on success).
    pub code: serde_json::Value,
    /// Response message (e.g. `"success"`).
    pub msg: String,
    /// Array of recognition results, one per submitted file.
    pub data: Vec<OcrDataItem>,
}

/// A single file's recognition data within [`OcrResponse`].
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OcrDataItem {
    /// Trace ID for this recognition request.
    #[serde(rename = "traceId")]
    pub trace_id: String,
    /// Original filename as uploaded.
    #[serde(rename = "originalFilename")]
    pub original_filename: String,
    /// Cloud storage path for the processed file.
    #[serde(rename = "cosPath")]
    pub cos_path: String,
    /// Recognition results for each document found in the file.
    pub result: Vec<OcrResultItem>,
}

/// A single recognised document within [`OcrDataItem`].
///
/// The `elements` field holds the structured data specific to the document type.
/// Use [`OcrResultItem::elements_as`] to deserialize it into a concrete type.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OcrResultItem {
    /// Per-item status code (200 = success).
    pub status: i32,
    /// Original filename of this individual document.
    #[serde(rename = "originFilename")]
    pub origin_filename: String,
    /// Cloud storage path for this processed item.
    #[serde(rename = "cosPath")]
    pub cos_path: String,
    /// File index (1-based; for compressed archives or PDF pages).
    #[serde(rename = "fileIndex")]
    pub file_index: i32,
    /// Cut index (0 if not cropped).
    #[serde(rename = "cutIndex")]
    pub cut_index: i32,
    /// Crop coordinates `[x1, y1, x2, y2, x3, y3, x4, y4]` (empty if not cropped).
    pub coordinate: Vec<i32>,
    /// Classification code identifying the detected document type.
    #[serde(rename = "classifyCode")]
    pub classify_code: String,
    /// Overall recognition confidence (0.0 – 1.0).
    pub confidence: f64,
    /// Structured recognition result as an arbitrary JSON object.
    ///
    /// The shape of this object depends on the OCR type. Use
    /// [`OcrResultItem::elements_as`] to deserialize into a concrete struct.
    pub elements: serde_json::Value,
    /// Stamp / seal recognition results (usually empty).
    pub stamps: Vec<StampResult>,
}

impl OcrResultItem {
    /// Deserializes the `elements` JSON value into a concrete type `T`.
    ///
    /// # Errors
    ///
    /// Returns a [`serde_json::Error`] if the JSON structure does not match `T`.
    ///
    /// # Example
    ///
    /// ```rust,no_run
    /// # use scnetocr::*;
    /// # fn example(item: &OcrResultItem) -> serde_json::Result<()> {
    /// let id_card: IdCardElements = item.elements_as()?;
    /// println!("Name: {:?}", id_card.name);
    /// # Ok(())
    /// # }
    /// ```
    pub fn elements_as<T: serde::de::DeserializeOwned>(&self) -> serde_json::Result<T> {
        serde_json::from_value(self.elements.clone())
    }
}

/// Stamp / seal recognition result within a single document.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StampResult {
    /// Stamp description or label.
    pub label: Option<String>,
    /// Confidence score for the stamp detection.
    pub confidence: Option<f64>,
}

// ---------------------------------------------------------------------------
// General OCR (文字识别)
// ---------------------------------------------------------------------------

/// Elements returned by general text recognition (`OcrType::General`).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GeneralOcrElements {
    /// Image width in pixels.
    pub width: Option<i32>,
    /// Image height in pixels.
    pub height: Option<i32>,
    /// Image rotation angle in degrees.
    pub angle: Option<f64>,
    /// Recognised text blocks.
    pub text: Option<Vec<GeneralTextBlock>>,
}

/// A single text block from general OCR.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GeneralTextBlock {
    /// Quadrilateral coordinates `[[x,y], ...]` (top-left, top-right, bottom-right, bottom-left).
    pub pos: Option<Vec<Vec<f64>>>,
    /// Block width in pixels.
    pub width: Option<i32>,
    /// Block height in pixels.
    pub height: Option<i32>,
    /// Text class: `"1"` = vertical, `"2"` = horizontal.
    #[serde(rename = "text_class")]
    pub text_class: Option<String>,
    /// Top-left X coordinate.
    pub x: Option<i32>,
    /// Top-left Y coordinate.
    pub y: Option<i32>,
    /// Angle class identifier.
    #[serde(rename = "anglenet_class")]
    pub anglenet_class: Option<String>,
    /// Recognised text content.
    pub text: Option<String>,
    /// Individual character results.
    pub chars: Option<Vec<GeneralTextChar>>,
    /// Confidence for this text block.
    pub confidences: Option<f64>,
}

/// Individual character recognition result within a text block.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GeneralTextChar {
    /// Four-point coordinates of the character bounding box.
    pub pos: Option<Vec<Vec<f64>>>,
    /// Recognised character.
    pub text: Option<String>,
}

/// Top-level result wrapper for general OCR.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GeneralOcrResult {
    /// Image base64 (may be empty).
    #[serde(rename = "imageBase64")]
    pub image_base64: Option<String>,
    /// Offset.
    pub offset: Option<i32>,
    /// Confidence score.
    pub confidence: Option<f64>,
    /// Image width in pixels.
    pub width: Option<i32>,
    /// Image height in pixels.
    pub height: Option<i32>,
    /// Rotation angle in degrees.
    pub angle: Option<f64>,
    /// Recognised text blocks.
    pub text: Option<Vec<GeneralTextBlock>>,
}

// ---------------------------------------------------------------------------
// Personal document elements
// ---------------------------------------------------------------------------

/// Structured fields from a Chinese national ID card.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IdCardElements {
    /// 姓名 (Name).
    pub name: Option<String>,
    /// 性别 (Gender).
    pub gender: Option<String>,
    /// 民族 (Ethnicity).
    pub nation: Option<String>,
    /// 出生日期 (Date of birth).
    #[serde(rename = "bornDate")]
    pub born_date: Option<String>,
    /// 住址 (Address).
    pub address: Option<String>,
    /// 公民身份号码 (ID number).
    #[serde(rename = "IDNumber")]
    pub id_number: Option<String>,
    /// 签发机关 (Issuing authority).
    #[serde(rename = "issueInstitution")]
    pub issue_institution: Option<String>,
    /// 有效期 (Validity period).
    #[serde(rename = "validityPeriod")]
    pub validity_period: Option<String>,
}

/// Structured fields from a bank card.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BankCardElements {
    /// 银行名称 (Bank name).
    #[serde(rename = "bankName")]
    pub bank_name: Option<String>,
    /// 有效期 (Valid thru).
    #[serde(rename = "validThru")]
    pub valid_thru: Option<String>,
    /// 卡号 (Card number).
    #[serde(rename = "cardNumber")]
    pub card_number: Option<String>,
    /// 持卡人 (Card holder).
    #[serde(rename = "cardHolder")]
    pub card_holder: Option<String>,
}

/// Structured fields from a social security card.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SocialSecurityCardElements {
    /// 姓名 (Name).
    pub name: Option<String>,
    /// 性别 (Gender).
    pub gender: Option<String>,
    /// 民族 (Ethnicity).
    pub nation: Option<String>,
    /// 出生日期 (Date of birth).
    #[serde(rename = "bornDate")]
    pub born_date: Option<String>,
    /// 社会保障号码 (Social security number).
    #[serde(rename = "socialSecurityNumber")]
    pub social_security_number: Option<String>,
    /// 社会保障卡号 (Card number).
    #[serde(rename = "cardNumber")]
    pub card_number: Option<String>,
    /// 发卡日期 (Issue date).
    #[serde(rename = "issueDate")]
    pub issue_date: Option<String>,
    /// 银行卡号 (Bank card number).
    #[serde(rename = "bankCardNumber")]
    pub bank_card_number: Option<String>,
    /// 有效期限 (Validity period).
    #[serde(rename = "validityPeriod")]
    pub validity_period: Option<String>,
    /// 发卡机关 (Issuing authority).
    #[serde(rename = "issueInstitution")]
    pub issue_institution: Option<String>,
}

/// Structured fields from a household register (户口本).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HouseholdRegisterElements {
    /// 标题 (Title).
    pub title: Option<String>,
    /// 户号 (Household number).
    #[serde(rename = "houseNo")]
    pub house_no: Option<String>,
    /// 户别 (Household type).
    #[serde(rename = "householdType")]
    pub household_type: Option<String>,
    /// 姓名 (Full name).
    #[serde(rename = "fullName")]
    pub full_name: Option<String>,
    /// 户主或与户主关系 (Relation to head of household).
    #[serde(rename = "householdRelation")]
    pub household_relation: Option<String>,
    /// 曾用名 (Former name).
    #[serde(rename = "formerName")]
    pub former_name: Option<String>,
    /// 性别 (Gender).
    pub gender: Option<String>,
    /// 出生地 (Birthplace).
    #[serde(rename = "birthPlace")]
    pub birth_place: Option<String>,
    /// 民族 (Ethnicity).
    pub nation: Option<String>,
    /// 籍贯 (Native place).
    #[serde(rename = "nativePlace")]
    pub native_place: Option<String>,
    /// 出生日期 (Date of birth).
    #[serde(rename = "birthDate")]
    pub birth_date: Option<String>,
    /// 本市(县)其他住址 (Other address in city).
    #[serde(rename = "otherAddress")]
    pub other_address: Option<String>,
    /// 宗教信仰 (Religion).
    pub religion: Option<String>,
    /// 公民身份证件编号 (ID number).
    #[serde(rename = "idNumber")]
    pub id_number: Option<String>,
    /// 身高 (Height).
    pub height: Option<String>,
    /// 血型 (Blood type).
    #[serde(rename = "bloodType")]
    pub blood_type: Option<String>,
    /// 文化程度 (Education level).
    #[serde(rename = "educationLevel")]
    pub education_level: Option<String>,
    /// 婚姻状况 (Marital status).
    #[serde(rename = "maritalStatus")]
    pub marital_status: Option<String>,
    /// 兵役状况 (Military service status).
    #[serde(rename = "militaryService")]
    pub military_service: Option<String>,
    /// 服务处所 (Work unit).
    #[serde(rename = "workUnit")]
    pub work_unit: Option<String>,
    /// 职业 (Occupation).
    pub occupation: Option<String>,
    /// 何时何地迁来本市 (When/where moved to city).
    #[serde(rename = "moveInCityDate")]
    pub move_in_city_date: Option<String>,
    /// 何时何地迁来本址 (When/where moved to address).
    #[serde(rename = "moveInAddressDate")]
    pub move_in_address_date: Option<String>,
    /// 登记日期 (Registration date).
    #[serde(rename = "registerDate")]
    pub register_date: Option<String>,
}

/// Structured fields from a birth medical certificate.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BirthCertificateElements {
    /// 标题 (Title).
    pub title: Option<String>,
    /// 新生儿姓名 (Newborn name).
    #[serde(rename = "newbornName")]
    pub newborn_name: Option<String>,
    /// 性别 (Gender).
    pub gender: Option<String>,
    /// 出生时间 (Birth time).
    #[serde(rename = "birthTime")]
    pub birth_time: Option<String>,
    /// 出生孕周 (Gestational weeks).
    #[serde(rename = "gestationalWeeks")]
    pub gestational_weeks: Option<String>,
    /// 出生体重 (Birth weight).
    #[serde(rename = "birthWeight")]
    pub birth_weight: Option<String>,
    /// 出生身长 (Birth length).
    #[serde(rename = "birthLength")]
    pub birth_length: Option<String>,
    /// 出生地点 (Birth place).
    #[serde(rename = "birthPlace")]
    pub birth_place: Option<String>,
    /// 医疗机构名称 (Medical institution name).
    #[serde(rename = "medicalInstitutionName")]
    pub medical_institution_name: Option<String>,
    /// 母亲姓名 (Mother name).
    #[serde(rename = "motherName")]
    pub mother_name: Option<String>,
    /// 母亲年龄 (Mother age).
    #[serde(rename = "motherAge")]
    pub mother_age: Option<String>,
    /// 母亲国籍 (Mother nationality).
    #[serde(rename = "motherNationality")]
    pub mother_nationality: Option<String>,
    /// 母亲民族 (Mother ethnicity).
    #[serde(rename = "motherEthnicGroup")]
    pub mother_ethnic_group: Option<String>,
    /// 母亲住址 (Mother address).
    #[serde(rename = "motherAddress")]
    pub mother_address: Option<String>,
    /// 母亲身份证件类别 (Mother ID type).
    #[serde(rename = "motherIdType")]
    pub mother_id_type: Option<String>,
    /// 母亲身份证件号码 (Mother ID number).
    #[serde(rename = "motherIdNumber")]
    pub mother_id_number: Option<String>,
    /// 父亲姓名 (Father name).
    #[serde(rename = "fatherName")]
    pub father_name: Option<String>,
    /// 父亲年龄 (Father age).
    #[serde(rename = "fatherAge")]
    pub father_age: Option<String>,
    /// 父亲国籍 (Father nationality).
    #[serde(rename = "fatherNationality")]
    pub father_nationality: Option<String>,
    /// 父亲民族 (Father ethnicity).
    #[serde(rename = "fatherEthnicGroup")]
    pub father_ethnic_group: Option<String>,
    /// 父亲住址 (Father address).
    #[serde(rename = "fatherAddress")]
    pub father_address: Option<String>,
    /// 父亲身份证件类别 (Father ID type).
    #[serde(rename = "fatherIdType")]
    pub father_id_type: Option<String>,
    /// 父亲身份证件号码 (Father ID number).
    #[serde(rename = "fatherIdNumber")]
    pub father_id_number: Option<String>,
    /// 签发机构 (Issuing authority).
    #[serde(rename = "issuingAuthority")]
    pub issuing_authority: Option<String>,
    /// 签发日期 (Issue date).
    #[serde(rename = "issueDate")]
    pub issue_date: Option<String>,
    /// 证书编号 (Certificate number).
    #[serde(rename = "certificateNumber")]
    pub certificate_number: Option<String>,
}

/// Structured fields from HK/Macau travel permit (往来港澳通行证).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HkMacauPassElements {
    /// 标题 (Title).
    pub title: Option<String>,
    /// 证件号码 (Document number).
    #[serde(rename = "documentNumber")]
    pub document_number: Option<String>,
    /// 中文姓名 (Chinese name).
    #[serde(rename = "chineseName")]
    pub chinese_name: Option<String>,
    /// 英文姓名 (English name).
    #[serde(rename = "englishName")]
    pub english_name: Option<String>,
    /// 出生日期 (Date of birth).
    #[serde(rename = "birthDate")]
    pub birth_date: Option<String>,
    /// 性别 (Gender).
    pub gender: Option<String>,
    /// 有效期限 (Validity period).
    #[serde(rename = "validityPeriod")]
    pub validity_period: Option<String>,
    /// 签发机关 (Issuing authority).
    #[serde(rename = "issuingAuthority")]
    pub issuing_authority: Option<String>,
    /// 签发地点 (Issuing place).
    #[serde(rename = "issuingPlace")]
    pub issuing_place: Option<String>,
    /// 机读码 (Machine-readable code).
    #[serde(rename = "machineReadableCode")]
    pub machine_readable_code: Option<String>,
}

/// Structured fields from Taiwan travel permit (往来台湾通行证).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TaiwanPassElements {
    /// 标题 (Title).
    pub title: Option<String>,
    /// 证件号码 (Document number).
    #[serde(rename = "documentNumber")]
    pub document_number: Option<String>,
    /// 中文姓名 (Chinese name).
    #[serde(rename = "chineseName")]
    pub chinese_name: Option<String>,
    /// 英文姓名 (English name).
    #[serde(rename = "englishName")]
    pub english_name: Option<String>,
    /// 出生日期 (Date of birth).
    #[serde(rename = "birthDate")]
    pub birth_date: Option<String>,
    /// 性别 (Gender).
    pub gender: Option<String>,
    /// 有效期限 (Validity period).
    #[serde(rename = "validityPeriod")]
    pub validity_period: Option<String>,
    /// 签发机关 (Issuing authority).
    #[serde(rename = "issuingAuthority")]
    pub issuing_authority: Option<String>,
    /// 签发地点 (Issuing place).
    #[serde(rename = "issuingPlace")]
    pub issuing_place: Option<String>,
    /// 机读码 (Machine-readable code).
    #[serde(rename = "machineReadableCode")]
    pub machine_readable_code: Option<String>,
}

/// Structured fields from Taiwan resident mainland travel permit (台湾居民来往大陆通行证).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TaiwanMainlandPassElements {
    /// 标题 (Title).
    pub title: Option<String>,
    /// 中文姓名 (Chinese name).
    #[serde(rename = "chineseName")]
    pub chinese_name: Option<String>,
    /// 英文姓名 (English name).
    #[serde(rename = "englishName")]
    pub english_name: Option<String>,
    /// 出生日期 (Date of birth).
    #[serde(rename = "birthDate")]
    pub birth_date: Option<String>,
    /// 性别 (Gender).
    pub gender: Option<String>,
    /// 有效期限 (Validity period).
    #[serde(rename = "validityPeriod")]
    pub validity_period: Option<String>,
    /// 签发机关 (Issuing authority).
    #[serde(rename = "issuingAuthority")]
    pub issuing_authority: Option<String>,
    /// 签发地点 (Issuing place).
    #[serde(rename = "issuingPlace")]
    pub issuing_place: Option<String>,
    /// 证件号码 (Document number).
    #[serde(rename = "documentNumber")]
    pub document_number: Option<String>,
    /// 签发次数 (Issuing times).
    #[serde(rename = "issuingTimes")]
    pub issuing_times: Option<String>,
}

/// Structured fields from HK/Macau resident mainland travel permit (港澳居民来往内地通行证).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HkMainlandPassElements {
    /// 标题 (Title).
    pub title: Option<String>,
    /// 中文姓名 (Chinese name).
    #[serde(rename = "chineseName")]
    pub chinese_name: Option<String>,
    /// 英文姓名 (English name).
    #[serde(rename = "englishName")]
    pub english_name: Option<String>,
    /// 出生日期 (Date of birth).
    #[serde(rename = "birthDate")]
    pub birth_date: Option<String>,
    /// 性别 (Gender).
    pub gender: Option<String>,
    /// 国籍 (Nationality).
    pub nationality: Option<String>,
    /// 有效期限 (Validity period).
    #[serde(rename = "validityPeriod")]
    pub validity_period: Option<String>,
    /// 签发机关 (Issuing authority).
    #[serde(rename = "issuingAuthority")]
    pub issuing_authority: Option<String>,
    /// 证件号码 (Document number).
    #[serde(rename = "documentNumber")]
    pub document_number: Option<String>,
    /// 换证次数 (Renewal times).
    #[serde(rename = "renewalTimes")]
    pub renewal_times: Option<String>,
}

// ---------------------------------------------------------------------------
// Business credential elements
// ---------------------------------------------------------------------------

/// Structured fields from a business license (营业执照).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BusinessLicenseElements {
    /// 标题 (Title).
    pub title: Option<String>,
    /// 统一社会信用代码 (Unified social credit code).
    #[serde(rename = "socialCreditCode")]
    pub social_credit_code: Option<String>,
    /// 名称 (Name).
    pub name: Option<String>,
    /// 注册资本 (Registered capital).
    pub capital: Option<String>,
    /// 类型 (Type).
    #[serde(rename = "type")]
    pub entity_type: Option<String>,
    /// 成立日期 (Date of establishment).
    pub date: Option<String>,
    /// 负责人类型 (Director type).
    #[serde(rename = "directorType")]
    pub director_type: Option<String>,
    /// 负责人 (Director).
    pub director: Option<String>,
    /// 有效日期至 (Business term).
    #[serde(rename = "businessTerm")]
    pub business_term: Option<String>,
    /// 经营范围 (Business scope).
    #[serde(rename = "businessScope")]
    pub business_scope: Option<String>,
    /// 住所 (Address).
    pub address: Option<String>,
}

// ---------------------------------------------------------------------------
// Financial invoice elements
// ---------------------------------------------------------------------------

/// Structured fields from a VAT invoice (增值税发票).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InvoiceElements {
    /// 发票名称 (Invoice title).
    pub title: Option<String>,
    /// 发票代码 (Invoice code).
    #[serde(rename = "invoiceCode")]
    pub invoice_code: Option<String>,
    /// 发票号码 (Invoice number).
    #[serde(rename = "invoiceNo")]
    pub invoice_no: Option<String>,
    /// 机打代码 (Printed code).
    #[serde(rename = "printedCode")]
    pub printed_code: Option<String>,
    /// 机打号码 (Printed number).
    #[serde(rename = "printedNo")]
    pub printed_no: Option<String>,
    /// 校验码 (Check code).
    #[serde(rename = "checkCode")]
    pub check_code: Option<String>,
    /// 机器编号 (Machine code).
    #[serde(rename = "machineCode")]
    pub machine_code: Option<String>,
    /// 开票日期 (Invoice date).
    #[serde(rename = "invoiceDate")]
    pub invoice_date: Option<String>,
    /// 密码区 (Password area).
    #[serde(rename = "passwordArea")]
    pub password_area: Option<String>,
    /// 购方名称 (Buyer name).
    #[serde(rename = "buyerName")]
    pub buyer_name: Option<String>,
    /// 购方纳税人识别号 (Buyer tax code).
    #[serde(rename = "buyerCode")]
    pub buyer_code: Option<String>,
    /// 购方地址及电话 (Buyer address and phone).
    #[serde(rename = "buyerAddressAndPhone")]
    pub buyer_address_and_phone: Option<String>,
    /// 购方开户行及账号 (Buyer bank and account).
    #[serde(rename = "buyerBankAndAccount")]
    pub buyer_bank_and_account: Option<String>,
    /// 销售方名称 (Seller name).
    #[serde(rename = "sellerName")]
    pub seller_name: Option<String>,
    /// 销售方纳税人识别号 (Seller tax code).
    #[serde(rename = "sellerCode")]
    pub seller_code: Option<String>,
    /// 销售方地址及电话 (Seller address and phone).
    #[serde(rename = "sellerAddressAndPhone")]
    pub seller_address_and_phone: Option<String>,
    /// 销售方开户行及账号 (Seller bank and account).
    #[serde(rename = "sellerBankAndAccount")]
    pub seller_bank_and_account: Option<String>,
    /// 税前合计金额 (Pre-tax total).
    #[serde(rename = "preTaxTotalAmount")]
    pub pre_tax_total_amount: Option<String>,
    /// 合计税额 (Total tax).
    #[serde(rename = "totalTaxAmount")]
    pub total_tax_amount: Option<String>,
    /// 价税合计大写 (Total in words).
    #[serde(rename = "totalAmountUpper")]
    pub total_amount_upper: Option<String>,
    /// 价税合计小写 (Total in figures).
    #[serde(rename = "totalAmountLower")]
    pub total_amount_lower: Option<String>,
    /// 联次 (Invoice form/copy).
    #[serde(rename = "invoiceForm")]
    pub invoice_form: Option<String>,
    /// 备注 (Remarks).
    pub remarks: Option<String>,
    /// 收款人 (Payee).
    pub payee: Option<String>,
    /// 复核 (Checker).
    pub checker: Option<String>,
    /// 开票人 (Drawer).
    pub drawer: Option<String>,
    /// 发票商品明细 (Goods details).
    #[serde(rename = "goodsDetails")]
    pub goods_details: Option<serde_json::Value>,
}

/// Goods detail line item in a VAT invoice.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InvoiceGoodsDetail {
    /// 货物服务名称 (Goods/service name).
    #[serde(rename = "goodsName")]
    pub goods_name: Option<String>,
    /// 规格 (Specification).
    pub specification: Option<String>,
    /// 单位 (Unit).
    pub unit: Option<String>,
    /// 数量 (Quantity).
    pub quantity: Option<String>,
    /// 单价 (Unit price).
    #[serde(rename = "unitPrice")]
    pub unit_price: Option<String>,
    /// 金额 (Amount).
    #[serde(rename = "itemAmount")]
    pub item_amount: Option<String>,
    /// 税率 (Tax rate).
    #[serde(rename = "taxRate")]
    pub tax_rate: Option<String>,
    /// 税额 (Tax amount).
    #[serde(rename = "taxAmount")]
    pub tax_amount: Option<String>,
}

/// Goods detail for VAT roll invoices.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GoodsDetail {
    /// 项目名称 (Item name).
    #[serde(rename = "goodsName")]
    pub goods_name: Option<String>,
    /// 单价 (Unit price).
    #[serde(rename = "unitPrice")]
    pub unit_price: Option<String>,
    /// 数量 (Quantity).
    pub quantity: Option<String>,
    /// 金额 (Amount).
    #[serde(rename = "itemAmount")]
    pub item_amount: Option<String>,
}

/// Structured fields from a taxi receipt (出租车发票).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TaxiInvoiceElements {
    /// 标题 (Title).
    pub title: Option<String>,
    /// 发票代码 (Invoice code).
    #[serde(rename = "invoiceCode")]
    pub invoice_code: Option<String>,
    /// 发票号码 (Invoice number).
    #[serde(rename = "invoiceNo")]
    pub invoice_no: Option<String>,
    /// 车号 (Vehicle number).
    #[serde(rename = "vehicleNo")]
    pub vehicle_no: Option<String>,
    /// 证号 (Certificate number).
    #[serde(rename = "certificateNo")]
    pub certificate_no: Option<String>,
    /// 日期 (Date).
    pub date: Option<String>,
    /// 上车时间 (Boarding time).
    #[serde(rename = "boardingTime")]
    pub boarding_time: Option<String>,
    /// 下车时间 (Alighting time).
    #[serde(rename = "alightingTime")]
    pub alighting_time: Option<String>,
    /// 金额 (Amount).
    pub amount: Option<String>,
    /// 实收金额 (Actual amount).
    #[serde(rename = "actualAmount")]
    pub actual_amount: Option<String>,
}

/// Structured fields from a train ticket (火车票).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TrainTicketElements {
    /// 标题 (Title).
    pub title: Option<String>,
    /// 车票编号 (Ticket number).
    #[serde(rename = "ticketNo")]
    pub ticket_no: Option<String>,
    /// 起始站 (Departure station).
    #[serde(rename = "departStation")]
    pub depart_station: Option<String>,
    /// 终止站 (Destination station).
    #[serde(rename = "destinationStation")]
    pub destination_station: Option<String>,
    /// 车次 (Train number).
    #[serde(rename = "trainNo")]
    pub train_no: Option<String>,
    /// 发车日期 (Departure date).
    #[serde(rename = "departDate")]
    pub depart_date: Option<String>,
    /// 发车时间 (Departure time).
    #[serde(rename = "departTime")]
    pub depart_time: Option<String>,
    /// 座位号 (Seat position).
    #[serde(rename = "seatPostion")]
    pub seat_position: Option<String>,
    /// 座次 (Seat class).
    #[serde(rename = "seatNo")]
    pub seat_no: Option<String>,
    /// 票价 (Ticket price).
    #[serde(rename = "ticketPrice")]
    pub ticket_price: Option<String>,
    /// 旅客姓名 (Passenger name).
    #[serde(rename = "passengerName")]
    pub passenger_name: Option<String>,
    /// 身份证号 (ID number).
    #[serde(rename = "identifyId")]
    pub identify_id: Option<String>,
    /// 发票号码 (Invoice number).
    #[serde(rename = "invoiceNo")]
    pub invoice_no: Option<String>,
    /// 开票日期 (Invoice date).
    #[serde(rename = "invoiceDate")]
    pub invoice_date: Option<String>,
    /// 税前金额 (Pre-tax amount).
    #[serde(rename = "preTaxAmount")]
    pub pre_tax_amount: Option<String>,
    /// 税率 (Tax rate).
    #[serde(rename = "taxRate")]
    pub tax_rate: Option<String>,
    /// 税额 (Tax amount).
    #[serde(rename = "taxAmount")]
    pub tax_amount: Option<String>,
    /// 电子客票号 (E-ticket number).
    #[serde(rename = "elecTicketNo")]
    pub elec_ticket_no: Option<String>,
    /// 原发票号码 (Original invoice number).
    #[serde(rename = "originInvoiceNo")]
    pub origin_invoice_no: Option<String>,
    /// 购买方名称 (Buyer name).
    #[serde(rename = "buyerName")]
    pub buyer_name: Option<String>,
    /// 统一社会信用代码 (Social credit code).
    #[serde(rename = "socialCreditCode")]
    pub social_credit_code: Option<String>,
    /// 退票标识 (Refund tag).
    #[serde(rename = "refundTag")]
    pub refund_tag: Option<String>,
    /// 换开标识 (Replace tag).
    #[serde(rename = "replaceTag")]
    pub replace_tag: Option<String>,
    /// 其他信息 (Other info).
    #[serde(rename = "otherInfo")]
    pub other_info: Option<String>,
}

/// Structured fields from a flight e-ticket itinerary (航空运输电子客票行程单).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AirportTicketElements {
    /// 标题 (Title).
    pub title: Option<String>,
    /// 国内国际标识 (Domestic / international tag).
    #[serde(rename = "domesticTag")]
    pub domestic_tag: Option<String>,
    /// GP单号 (GP bill number).
    #[serde(rename = "gpBillNo")]
    pub gp_bill_no: Option<String>,
    /// 开具状态 (Issue status).
    #[serde(rename = "issueStatus")]
    pub issue_status: Option<String>,
    /// 发票号码 (Invoice number).
    #[serde(rename = "invoiceNo")]
    pub invoice_no: Option<String>,
    /// 印刷序号 (Serial number).
    #[serde(rename = "serialNumber")]
    pub serial_number: Option<String>,
    /// 旅客姓名 (Passenger name).
    #[serde(rename = "passengerName")]
    pub passenger_name: Option<String>,
    /// 身份证号码 (ID number).
    #[serde(rename = "identifyIdNo")]
    pub identify_id_no: Option<String>,
    /// 签注 (Endorsement).
    pub endorsement: Option<String>,
    /// OPEN标示 (Open mark).
    #[serde(rename = "openMark")]
    pub open_mark: Option<String>,
    /// 退票费标示 (Refund mark).
    #[serde(rename = "refundMark")]
    pub refund_mark: Option<String>,
    /// 票价 (Ticket price).
    #[serde(rename = "ticketPrice")]
    pub ticket_price: Option<String>,
    /// 燃油附加费 (Fuel surcharge).
    #[serde(rename = "fuleDischarge")]
    pub fuel_discharge: Option<String>,
    /// 民航发展基金 (Civil aviation fund).
    #[serde(rename = "civilAviationFund")]
    pub civil_aviation_fund: Option<String>,
    /// 增值税税率 (Tax rate).
    #[serde(rename = "taxRate")]
    pub tax_rate: Option<String>,
    /// 增值税税额 (Tax amount).
    #[serde(rename = "taxAmount")]
    pub tax_amount: Option<String>,
    /// 其他税费 (Other taxes).
    #[serde(rename = "otherTaxes")]
    pub other_taxes: Option<String>,
    /// 合计金额 (Total amount).
    #[serde(rename = "totalAmount")]
    pub total_amount: Option<String>,
    /// 电子客票号码 (E-ticket number).
    #[serde(rename = "ticketNo")]
    pub ticket_no: Option<String>,
    /// 验证码 (Check code).
    #[serde(rename = "checkCode")]
    pub check_code: Option<String>,
    /// 提示信息 (Reminder info).
    #[serde(rename = "reminderInfo")]
    pub reminder_info: Option<String>,
    /// 保险费 (Insurance charge).
    #[serde(rename = "insuranceCharge")]
    pub insurance_charge: Option<String>,
    /// 销售网点代号 (Sales outlet code).
    #[serde(rename = "salesOutletCode")]
    pub sales_outlet_code: Option<String>,
    /// 填开单位 (Issue unit).
    #[serde(rename = "issueUnit")]
    pub issue_unit: Option<String>,
    /// 填开日期 (Issue date).
    #[serde(rename = "issueDate")]
    pub issue_date: Option<String>,
    /// 购买方名称 (Buyer name).
    #[serde(rename = "buyerName")]
    pub buyer_name: Option<String>,
    /// 纳税人识别号 (Taxpayer code).
    #[serde(rename = "taxPayerCode")]
    pub tax_payer_code: Option<String>,
    /// 行程信息 (Route information).
    #[serde(rename = "airTransportRoutes")]
    pub air_transport_routes: Option<AirTransportRoute>,
}

/// Air transport route details in a flight itinerary.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AirTransportRoute {
    /// 始发地 (Departure place).
    #[serde(rename = "departPlace")]
    pub depart_place: Option<String>,
    /// 目的地 (Destination).
    #[serde(rename = "destinationPlace")]
    pub destination_place: Option<String>,
    /// 承运人 (Carrier).
    pub carrier: Option<String>,
    /// 航班号 (Flight number).
    #[serde(rename = "flightNo")]
    pub flight_no: Option<String>,
    /// 座位等级 (Seat class).
    #[serde(rename = "seatLevel")]
    pub seat_level: Option<String>,
    /// 航班日期 (Departure date).
    #[serde(rename = "departDate")]
    pub depart_date: Option<String>,
    /// 航班时间 (Departure time).
    #[serde(rename = "departTime")]
    pub depart_time: Option<String>,
    /// 客票级别 (Ticket level).
    #[serde(rename = "ticketLevel")]
    pub ticket_level: Option<String>,
    /// 客票生效日期 (Effective date).
    #[serde(rename = "ticketEffectiveDate")]
    pub ticket_effective_date: Option<String>,
    /// 客票失效日期 (Expiration date).
    #[serde(rename = "ticketExpirationDate")]
    pub ticket_expiration_date: Option<String>,
    /// 免费行李 (Free luggage).
    #[serde(rename = "freeLuggage")]
    pub free_luggage: Option<String>,
}

/// Structured fields from a vehicle sale invoice (机动车销售统一发票).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VehicleSaleInvoiceElements {
    /// 发票名称 (Invoice title).
    pub title: Option<String>,
    /// 发票联次 (Invoice form).
    #[serde(rename = "invoiceForm")]
    pub invoice_form: Option<String>,
    /// 发票代码 (Invoice code).
    #[serde(rename = "invoiceCode")]
    pub invoice_code: Option<String>,
    /// 发票号码 (Invoice number).
    #[serde(rename = "invoiceNo")]
    pub invoice_no: Option<String>,
    /// 开票日期 (Issue date).
    #[serde(rename = "issueDate")]
    pub issue_date: Option<String>,
    /// 机打代码 (Printed code).
    #[serde(rename = "printedCode")]
    pub printed_code: Option<String>,
    /// 机打号码 (Printed number).
    #[serde(rename = "printedNo")]
    pub printed_no: Option<String>,
    /// 机器编号 (Machine code).
    #[serde(rename = "machineCode")]
    pub machine_code: Option<String>,
    /// 税控码 (Tax control code).
    #[serde(rename = "taxControlCode")]
    pub tax_control_code: Option<String>,
    /// 购方名称 (Buyer name).
    #[serde(rename = "buyerName")]
    pub buyer_name: Option<String>,
    /// 购方纳税人识别号 (Buyer tax ID).
    #[serde(rename = "buyerTaxId")]
    pub buyer_tax_id: Option<String>,
    /// 购买方身份证或组织机构代码 (Buyer code).
    #[serde(rename = "buyerCode")]
    pub buyer_code: Option<String>,
    /// 车辆类型 (Vehicle type).
    #[serde(rename = "vehicleType")]
    pub vehicle_type: Option<String>,
    /// 厂牌型号 (Brand model).
    #[serde(rename = "brandModel")]
    pub brand_model: Option<String>,
    /// 产地 (Origin).
    #[serde(rename = "originalPlace")]
    pub original_place: Option<String>,
    /// 合格证号 (Qualified number).
    #[serde(rename = "qualifiedNo")]
    pub qualified_no: Option<String>,
    /// 进口证明书号 (Import certificate number).
    #[serde(rename = "importCertificateNo")]
    pub import_certificate_no: Option<String>,
    /// 商检单号 (Commodity inspection number).
    #[serde(rename = "commodityInspectionNo")]
    pub commodity_inspection_no: Option<String>,
    /// 发动机号码 (Engine number).
    #[serde(rename = "engineNo")]
    pub engine_no: Option<String>,
    /// 车辆识别代号 (Vehicle identification number).
    #[serde(rename = "vehicleIdentificationNo")]
    pub vehicle_identification_no: Option<String>,
    /// 价税合计大写 (Total in words).
    #[serde(rename = "totalAmountUpper")]
    pub total_amount_upper: Option<String>,
    /// 价税合计小写 (Total in figures).
    #[serde(rename = "totalAmountLower")]
    pub total_amount_lower: Option<String>,
    /// 销售方名称 (Seller name).
    #[serde(rename = "sellerName")]
    pub seller_name: Option<String>,
    /// 销售方纳税人识别号 (Seller tax ID).
    #[serde(rename = "sellerTaxId")]
    pub seller_tax_id: Option<String>,
    /// 销售方地址及电话 (Seller address & phone).
    #[serde(rename = "sellerAddressAndPhone")]
    pub seller_address_and_phone: Option<String>,
    /// 销售方开户行及账号 (Seller bank & account).
    #[serde(rename = "sellerBankAndAccount")]
    pub seller_bank_and_account: Option<String>,
    /// 增值税税率 (Tax rate).
    #[serde(rename = "taxRate")]
    pub tax_rate: Option<String>,
    /// 增值税税额 (Tax amount).
    #[serde(rename = "taxAmount")]
    pub tax_amount: Option<String>,
    /// 主管税务机关名称 (Tax authority name).
    #[serde(rename = "taxAuthorityName")]
    pub tax_authority_name: Option<String>,
    /// 主管税务机关代码 (Tax authority code).
    #[serde(rename = "taxAuthorityCode")]
    pub tax_authority_code: Option<String>,
    /// 不含税价 (Pre-tax amount).
    #[serde(rename = "preTaxAmount")]
    pub pre_tax_amount: Option<String>,
    /// 完税凭证号码 (Tax payment voucher).
    #[serde(rename = "taxPaymentVoucher")]
    pub tax_payment_voucher: Option<String>,
    /// 吨位 (Tonnage).
    pub tonnage: Option<String>,
    /// 限乘人数 (Max capacity).
    #[serde(rename = "maxCapacity")]
    pub max_capacity: Option<String>,
    /// 开票人 (Drawer).
    pub drawer: Option<String>,
    /// 备注 (Remarks).
    pub remark: Option<String>,
}

/// Structured fields from a quota invoice (定额发票).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QuotaInvoiceElements {
    /// 发票名称 (Invoice title).
    pub title: Option<String>,
    /// 发票代码 (Invoice code).
    #[serde(rename = "invoiceCode")]
    pub invoice_code: Option<String>,
    /// 发票号码 (Invoice number).
    #[serde(rename = "invoiceNo")]
    pub invoice_no: Option<String>,
    /// 金额大写 (Amount in words).
    #[serde(rename = "amountUpper")]
    pub amount_upper: Option<String>,
    /// 金额小写 (Amount in figures).
    #[serde(rename = "amountLower")]
    pub amount_lower: Option<String>,
}

/// Structured fields from a toll invoice (过路过桥费发票).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TollInvoiceElements {
    /// 标题 (Title).
    pub title: Option<String>,
    /// 发票代码 (Invoice code).
    #[serde(rename = "invoiceCode")]
    pub invoice_code: Option<String>,
    /// 发票号码 (Invoice number).
    #[serde(rename = "invoiceNo")]
    pub invoice_no: Option<String>,
    /// 开票日期 (Invoice date).
    #[serde(rename = "invoiceDate")]
    pub invoice_date: Option<String>,
    /// 入口 (Entrance).
    #[serde(rename = "entranceLocation")]
    pub entrance_location: Option<String>,
    /// 出口 (Exit).
    #[serde(rename = "exitLocation")]
    pub exit_location: Option<String>,
    /// 出口时间 (Exit time).
    #[serde(rename = "exitTime")]
    pub exit_time: Option<String>,
    /// 合计金额小写 (Total amount).
    #[serde(rename = "totalAmountLower")]
    pub total_amount_lower: Option<String>,
}

/// Structured fields from a medical outpatient invoice (医疗门诊发票).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MedicalInvoiceElements {
    /// 标题 (Title).
    pub title: Option<String>,
    /// 发票代码 (Invoice code).
    #[serde(rename = "invoiceCode")]
    pub invoice_code: Option<String>,
    /// 发票号码 (Invoice number).
    #[serde(rename = "invoiceNo")]
    pub invoice_no: Option<String>,
    /// 开票日期 (Invoice date).
    #[serde(rename = "invoiceDate")]
    pub invoice_date: Option<String>,
    /// 校验码 (Check code).
    #[serde(rename = "checkCode")]
    pub check_code: Option<String>,
    /// 交款人 (Payer name).
    #[serde(rename = "payerName")]
    pub payer_name: Option<String>,
    /// 交款人统一社会信用代码 (Payer account).
    #[serde(rename = "payerAccount")]
    pub payer_account: Option<String>,
    /// 收款单位 (Payee name).
    #[serde(rename = "payeeName")]
    pub payee_name: Option<String>,
    /// 合计金额大写 (Total in words).
    #[serde(rename = "totalAmountUpper")]
    pub total_amount_upper: Option<String>,
    /// 合计金额小写 (Total in figures).
    #[serde(rename = "totalAmountLower")]
    pub total_amount_lower: Option<String>,
}

/// Structured fields from a tax payment certificate (税收完税证明).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TaxCertificateElements {
    /// 标题 (Title).
    pub title: Option<String>,
    /// 验证码 (Verification code).
    #[serde(rename = "verifyCode")]
    pub verify_code: Option<String>,
    /// 票据号码 (Bill number).
    #[serde(rename = "billNo")]
    pub bill_no: Option<String>,
    /// 填发日期 (Fill date).
    #[serde(rename = "fillDate")]
    pub fill_date: Option<String>,
    /// 税务机关 (Tax authority).
    #[serde(rename = "taxAuthority")]
    pub tax_authority: Option<String>,
    /// 纳税人识别号 (Tax code).
    #[serde(rename = "taxCode")]
    pub tax_code: Option<String>,
    /// 纳税人名称 (Taxpayer name).
    #[serde(rename = "taxPayerName")]
    pub tax_payer_name: Option<String>,
    /// 合计金额大写 (Total in words).
    #[serde(rename = "totalAmountUpper")]
    pub total_amount_upper: Option<String>,
    /// 合计金额小写 (Total in figures).
    #[serde(rename = "totalAmountLower")]
    pub total_amount_lower: Option<String>,
    /// 填票人 (Issuer).
    pub issuer: Option<String>,
    /// 备注 (Remarks).
    pub remarks: Option<String>,
    /// 纳税明细 (Tax line items).
    #[serde(rename = "taxItems")]
    pub tax_items: Option<Vec<TaxItem>>,
}

/// Individual tax item in a tax certificate.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TaxItem {
    /// 原凭证号 (Original bill number).
    #[serde(rename = "originBillNo")]
    pub origin_bill_no: Option<String>,
    /// 税种 (Tax type).
    #[serde(rename = "taxType")]
    pub tax_type: Option<String>,
    /// 品目名称 (Item name).
    #[serde(rename = "itemName")]
    pub item_name: Option<String>,
    /// 税款所属时期 (Tax period).
    #[serde(rename = "taxPeriod")]
    pub tax_period: Option<String>,
    /// 入(退)库日期 (Treasury date).
    #[serde(rename = "treasuryDate")]
    pub treasury_date: Option<String>,
    /// 实缴(退)金额 (Actual payment amount).
    #[serde(rename = "actualPayAmount")]
    pub actual_pay_amount: Option<String>,
}

/// Structured fields from a non-tax bill (非税票据).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NonTaxBillElements {
    /// 标题 (Title).
    pub title: Option<String>,
    /// 发票代码 (Invoice code).
    #[serde(rename = "invoiceCode")]
    pub invoice_code: Option<String>,
    /// 发票号码 (Invoice number).
    #[serde(rename = "invoiceNo")]
    pub invoice_no: Option<String>,
    /// 交款人 (Payer name).
    #[serde(rename = "payerName")]
    pub payer_name: Option<String>,
    /// 交款人统一社会信用代码 (Payer social credit code).
    #[serde(rename = "payerSocialCreditCode")]
    pub payer_social_credit_code: Option<String>,
    /// 校验码 (Check code).
    #[serde(rename = "checkCode")]
    pub check_code: Option<String>,
    /// 开票日期 (Invoice date).
    #[serde(rename = "invoiceDate")]
    pub invoice_date: Option<String>,
    /// 合计金额大写 (Total in words).
    #[serde(rename = "totalAmountUpper")]
    pub total_amount_upper: Option<String>,
    /// 合计金额小写 (Total in figures).
    #[serde(rename = "totalAmountLower")]
    pub total_amount_lower: Option<String>,
    /// 收款单位 (Payee company).
    #[serde(rename = "payeeCompany")]
    pub payee_company: Option<String>,
    /// 复核人 (Checker).
    pub checker: Option<String>,
    /// 收款人 (Payee).
    pub payee: Option<String>,
    /// 项目明细 (Item details).
    #[serde(rename = "itemDetails")]
    pub item_details: Option<Vec<NonTaxItemDetail>>,
}

/// Line item in a non-tax bill.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NonTaxItemDetail {
    /// 项目编码 (Item code).
    #[serde(rename = "itemCode")]
    pub item_code: Option<String>,
    /// 项目名称 (Item name).
    #[serde(rename = "itemName")]
    pub item_name: Option<String>,
    /// 单位 (Unit).
    #[serde(rename = "itemUnit")]
    pub item_unit: Option<String>,
    /// 数量 (Count).
    #[serde(rename = "itemCount")]
    pub item_count: Option<String>,
    /// 标准 (Charge).
    #[serde(rename = "itemCharge")]
    pub item_charge: Option<String>,
    /// 金额 (Amount).
    #[serde(rename = "itemAmt")]
    pub item_amt: Option<String>,
    /// 备注 (Remarks).
    #[serde(rename = "itemRemark")]
    pub item_remark: Option<String>,
}

/// Structured fields from a general machine-printed invoice (通用机打发票).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GeneralMachineInvoiceElements {
    /// 标题 (Title).
    pub title: Option<String>,
    /// 发票代码 (Invoice code).
    #[serde(rename = "invoiceCode")]
    pub invoice_code: Option<String>,
    /// 发票号码 (Invoice number).
    #[serde(rename = "invoiceNo")]
    pub invoice_no: Option<String>,
    /// 开票日期 (Invoice date).
    #[serde(rename = "invoiceDate")]
    pub invoice_date: Option<String>,
    /// 验证码 (Check code).
    #[serde(rename = "checkCode")]
    pub check_code: Option<String>,
    /// 购方名称 (Buyer name).
    #[serde(rename = "buyerName")]
    pub buyer_name: Option<String>,
    /// 购方纳税人识别号 (Buyer code).
    #[serde(rename = "buyerCode")]
    pub buyer_code: Option<String>,
    /// 购方地址及电话 (Buyer address & phone).
    #[serde(rename = "buyerAddressAndPhone")]
    pub buyer_address_and_phone: Option<String>,
    /// 购方开户行及账号 (Buyer bank & account).
    #[serde(rename = "buyerBankAndAccount")]
    pub buyer_bank_and_account: Option<String>,
    /// 销售方名称 (Seller name).
    #[serde(rename = "sellerName")]
    pub seller_name: Option<String>,
    /// 销售方纳税人识别号 (Seller code).
    #[serde(rename = "sellerCode")]
    pub seller_code: Option<String>,
    /// 销售方地址及电话 (Seller address & phone).
    #[serde(rename = "sellerAddressAndPhone")]
    pub seller_address_and_phone: Option<String>,
    /// 销售方开户行及账号 (Seller bank & account).
    #[serde(rename = "sellerBankAndAccount")]
    pub seller_bank_and_account: Option<String>,
    /// 税前合计金额 (Pre-tax total).
    #[serde(rename = "preTaxTotalAmount")]
    pub pre_tax_total_amount: Option<String>,
    /// 合计税额 (Total tax).
    #[serde(rename = "totalTaxAmount")]
    pub total_tax_amount: Option<String>,
    /// 价税合计大写 (Total in words).
    #[serde(rename = "totalAmountUpper")]
    pub total_amount_upper: Option<String>,
    /// 价税合计小写 (Total in figures).
    #[serde(rename = "totalAmountLower")]
    pub total_amount_lower: Option<String>,
    /// 备注 (Remarks).
    pub remarks: Option<String>,
    /// 收款人 (Payee).
    pub payee: Option<String>,
    /// 复核 (Checker).
    pub checker: Option<String>,
    /// 开票人 (Drawer).
    pub drawer: Option<String>,
    /// 发票商品明细 (Goods details).
    #[serde(rename = "goodsDetails")]
    pub goods_details: Option<Vec<InvoiceGoodsDetail>>,
}

/// Structured fields from a ship ticket (船票).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ShipTicketElements {
    /// 标题 (Title).
    pub title: Option<String>,
    /// 发票代码 (Invoice code).
    #[serde(rename = "invoiceCode")]
    pub invoice_code: Option<String>,
    /// 发票号码 (Invoice number).
    #[serde(rename = "invoiceNo")]
    pub invoice_no: Option<String>,
    /// 开船日期 (Departure date).
    #[serde(rename = "departureDate")]
    pub departure_date: Option<String>,
    /// 开船时间 (Departure time).
    #[serde(rename = "departureTime")]
    pub departure_time: Option<String>,
    /// 起始站 (Departure station).
    #[serde(rename = "departStation")]
    pub depart_station: Option<String>,
    /// 终止站 (Destination station).
    #[serde(rename = "destinationStation")]
    pub destination_station: Option<String>,
    /// 合计金额小写 (Total amount).
    #[serde(rename = "totalAmountLower")]
    pub total_amount_lower: Option<String>,
    /// 旅客姓名 (Passenger name).
    #[serde(rename = "passengerName")]
    pub passenger_name: Option<String>,
}

/// Structured fields from a bus ticket (汽车票).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BusTicketElements {
    /// 标题 (Title).
    pub title: Option<String>,
    /// 发票代码 (Invoice code).
    #[serde(rename = "invoiceCode")]
    pub invoice_code: Option<String>,
    /// 发票号码 (Invoice number).
    #[serde(rename = "invoiceNo")]
    pub invoice_no: Option<String>,
    /// 开票日期 (Invoice date).
    #[serde(rename = "invoiceDate")]
    pub invoice_date: Option<String>,
    /// 开车日期 (Departure date).
    #[serde(rename = "departureDate")]
    pub departure_date: Option<String>,
    /// 开车时间 (Departure time).
    #[serde(rename = "departureTime")]
    pub departure_time: Option<String>,
    /// 起始站 (Departure station).
    #[serde(rename = "departStation")]
    pub depart_station: Option<String>,
    /// 终止站 (Destination station).
    #[serde(rename = "destinationStation")]
    pub destination_station: Option<String>,
    /// 合计金额小写 (Total amount).
    #[serde(rename = "totalAmountLower")]
    pub total_amount_lower: Option<String>,
    /// 旅客姓名 (Passenger name).
    #[serde(rename = "passengerName")]
    pub passenger_name: Option<String>,
}
