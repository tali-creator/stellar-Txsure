use crate::client::StellarClient;
use crate::core::extract_payments;
use crate::error::TxSureError;
use crate::types::{TimeRange, TransactionInfo};

pub async fn get_payments_for_receiver_in_time_range(
    client: &StellarClient,
    receiver: &str,
    time_range: TimeRange,
) -> Result<Vec<TransactionInfo>, TxSureError> {
    let payments = client
        .get_payments_for_account_in_time_range(receiver, time_range.start, time_range.end)
        .await?;

    let mut results: Vec<TransactionInfo> = Vec::new();

    for payment in payments {
        let tx_hash = payment
            .get("transaction_hash")
            .and_then(|h| h.as_str())
            .unwrap_or("")
            .to_string();
        
        let created_at = payment
            .get("created_at")
            .and_then(|v| v.as_str())
            .and_then(|s| chrono::DateTime::parse_from_rfc3339(s).ok())
            .map(|dt| dt.timestamp());
        
        let ledger = payment.get("ledger").and_then(|v| v.as_u64());
        
        let extracted = extract_payments(&payment);
        
        for extracted_payment in extracted {
            if extracted_payment.to != receiver {
                continue;
            }
            
            results.push(TransactionInfo {
                signature: tx_hash.clone(),
                from: extracted_payment.from,
                to: extracted_payment.to,
                amount_stroops: extracted_payment.amount_stroops,
                amount_xlm: extracted_payment.amount_xlm,
                success: extracted_payment.success,
                timestamp: created_at,
                ledger,
                fee: None,
                asset_type: extracted_payment.asset_type,
                asset_code: extracted_payment.asset_code,
                asset_issuer: extracted_payment.asset_issuer,
            });
        }
    }

    results.sort_by(|a, b| b.timestamp.cmp(&a.timestamp));
    Ok(results)
}

pub async fn get_latest_transactions_for_account(
    client: &StellarClient,
    account_id: &str,
    limit: usize,
) -> Result<Vec<TransactionInfo>, TxSureError> {
    let transactions = client.get_account_transactions(account_id, limit, None).await?;
    let mut results: Vec<TransactionInfo> = Vec::new();

    for tx in transactions {
        let tx_hash = tx.get("hash").and_then(|h| h.as_str()).unwrap_or("").to_string();
        let created_at = tx
            .get("created_at")
            .and_then(|v| v.as_str())
            .and_then(|s| chrono::DateTime::parse_from_rfc3339(s).ok())
            .map(|dt| dt.timestamp());
        let ledger = tx.get("ledger").and_then(|v| v.as_u64());
        let successful = tx.get("successful").and_then(|v| v.as_bool()).unwrap_or(false);
        
        let fee_charged = tx
            .get("fee_charged")
            .and_then(|v| v.as_u64());
        
        results.push(TransactionInfo {
            signature: tx_hash,
            from: "".to_string(), // Would need to parse operations
            to: "".to_string(),
            amount_stroops: 0,
            amount_xlm: 0.0,
            success: successful,
            timestamp: created_at,
            ledger,
            fee: fee_charged,
            asset_type: "unknown".to_string(),
            asset_code: None,
            asset_issuer: None,
        });
    }

    Ok(results)
}