use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TransactionDetails {
    pub signature: String,
    pub from: String,
    pub to: String,
    pub amount_stroops: i64,
    pub amount_xlm: f64,
    pub success: bool,
    pub timestamp: Option<i64>,
    pub ledger: Option<u64>,
    pub fee: Option<u64>,
    pub status: String,
    pub asset_type: String,
    pub asset_code: Option<String>,
    pub asset_issuer: Option<String>,
}

impl TransactionDetails {
    pub fn to_json_string(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string_pretty(self)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct TransactionInfo {
    pub signature: String,
    pub from: String,
    pub to: String,
    pub amount_stroops: i64,
    pub amount_xlm: f64,
    pub success: bool,
    pub timestamp: Option<i64>,
    pub ledger: Option<u64>,
    pub fee: Option<u64>,
    pub asset_type: String,
    pub asset_code: Option<String>,
    pub asset_issuer: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TimeRange {
    pub start: Option<i64>,
    pub end: Option<i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum ScanStatus {
    Active,
    Stopped,
    TransactionFound(TransactionInfo),
    Error(String),
}