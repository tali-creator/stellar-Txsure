use crate::client::StellarClient;
use crate::error::TxSureError;
use crate::types::TransactionDetails;
use serde_json::Value;

// Amount precision for Stellar (XLM has 7 decimal places)
const STROOPS_PER_XLM: f64 = 10_000_000.0;

#[derive(Debug, Clone)]
pub struct ExtractedPayment {
    pub from: String,
    pub to: String,
    pub amount_stroops: i64,
    pub amount_xlm: f64,
    pub success: bool,
    pub asset_type: String,
    pub asset_code: Option<String>,
    pub asset_issuer: Option<String>,
}

pub fn extract_payments(tx: &Value) -> Vec<ExtractedPayment> {
    let mut payments = Vec::new();

    let successful = tx
        .get("successful")
        .and_then(|v| v.as_bool())
        .unwrap_or(false);

    let _tx_hash = tx.get("hash").and_then(|v| v.as_str()).unwrap_or("");

    // Get operations for this transaction
    let _operations_url = tx
        .get("_links")
        .and_then(|l| l.get("operations"))
        .and_then(|o| o.get("href"))
        .and_then(|h| h.as_str());

    // For simplicity, we'll use the operations embedded in the transaction record
    // In a full implementation, you'd fetch operations via the link
    
    // Many Horizon responses include embedded operations
    if let Some(embedded) = tx.get("_embedded") {
        if let Some(ops) = embedded.get("operations") {
            if let Some(operations) = ops.as_array() {
                for op in operations {
                    let op_type = op.get("type").and_then(|t| t.as_str());
                    
                    if op_type != Some("payment") && op_type != Some("create_account") {
                        continue;
                    }

                    let from = match op_type {
                        Some("payment") => op.get("from").and_then(|f| f.as_str()).unwrap_or(""),
                        Some("create_account") => op.get("funder").and_then(|f| f.as_str()).unwrap_or(""),
                        _ => "",
                    };

                    let to = match op_type {
                        Some("payment") => op.get("to").and_then(|t| t.as_str()).unwrap_or(""),
                        Some("create_account") => op.get("account").and_then(|a| a.as_str()).unwrap_or(""),
                        _ => "",
                    };

                    let amount_str = match op_type {
                        Some("payment") => op.get("amount").and_then(|a| a.as_str()),
                        Some("create_account") => op.get("starting_balance").and_then(|b| b.as_str()),
                        _ => None,
                    };

                    let amount_xlm: f64 = amount_str
                        .and_then(|s| s.parse().ok())
                        .unwrap_or(0.0);
                    
                    let amount_stroops = (amount_xlm * STROOPS_PER_XLM) as i64;

                    let asset_type = op
                        .get("asset_type")
                        .and_then(|a| a.as_str())
                        .unwrap_or("native")
                        .to_string();
                    
                    let asset_code = op.get("asset_code").and_then(|c| c.as_str()).map(|s| s.to_string());
                    let asset_issuer = op.get("asset_issuer").and_then(|i| i.as_str()).map(|s| s.to_string());

                    payments.push(ExtractedPayment {
                        from: from.to_string(),
                        to: to.to_string(),
                        amount_stroops,
                        amount_xlm,
                        success: successful,
                        asset_type,
                        asset_code,
                        asset_issuer,
                    });
                }
            }
        }
    }

    payments
}

pub async fn verify_transaction(
    client: &StellarClient,
    from: &str,
    to: &str,
    amount_xlm: f64,
) -> Result<Option<TransactionDetails>, TxSureError> {
    let amount_stroops = (amount_xlm * 10_000_000.0) as i64;
    
    let payments = client.get_account_payments(to, 50, None).await?;

    for payment in payments {
        let tx_hash = payment
            .get("transaction_hash")
            .and_then(|h| h.as_str())
            .unwrap_or("");
        
        let _tx = client.get_transaction(tx_hash).await.ok();
        
        let extracted = extract_payments(&payment);
        
        for extracted_payment in extracted {
            if extracted_payment.from == from
                && extracted_payment.to == to
                && extracted_payment.amount_stroops == amount_stroops
                && extracted_payment.success
                && extracted_payment.asset_type == "native"
            {
                let created_at = payment
                    .get("created_at")
                    .and_then(|v| v.as_str())
                    .and_then(|s| chrono::DateTime::parse_from_rfc3339(s).ok())
                    .map(|dt| dt.timestamp());
                
                let ledger = payment.get("ledger").and_then(|v| v.as_u64());
                
                let details = TransactionDetails {
                    signature: tx_hash.to_string(),
                    from: extracted_payment.from,
                    to: extracted_payment.to,
                    amount_stroops: extracted_payment.amount_stroops,
                    amount_xlm: extracted_payment.amount_xlm,
                    success: extracted_payment.success,
                    timestamp: created_at,
                    ledger,
                    fee: None, // Would need to fetch from transaction
                    status: if extracted_payment.success { "success" } else { "failed" }.to_string(),
                    asset_type: extracted_payment.asset_type,
                    asset_code: extracted_payment.asset_code,
                    asset_issuer: extracted_payment.asset_issuer,
                };
                
                return Ok(Some(details));
            }
        }
    }

    Ok(None)
}