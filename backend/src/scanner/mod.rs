use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};
use tokio::sync::Mutex;
use tokio::time::{Duration, sleep};

use crate::client::StellarClient;
use crate::core::extract_payments;
use crate::error::TxSureError;
use crate::types::TransactionInfo;

pub struct TransactionScanner {
    client: StellarClient,
    account: String,
    last_cursor: Arc<Mutex<Option<String>>>,
    running: Arc<AtomicBool>,
}

impl TransactionScanner {
    pub fn new(client: StellarClient, account: &str) -> Self {
        Self {
            client,
            account: account.to_string(),
            last_cursor: Arc::new(Mutex::new(None)),
            running: Arc::new(AtomicBool::new(false)),
        }
    }

    pub async fn start<F>(&self, on_payment: F) -> Result<(), TxSureError>
    where
        F: Fn(TransactionInfo) + Send + Sync + 'static,
    {
        self.running.store(true, Ordering::SeqCst);

        let running = Arc::clone(&self.running);
        let last_cursor_arc = Arc::clone(&self.last_cursor);
        let client = self.client.clone();
        let account = self.account.clone();
        let _scanner_self = self.clone();

        match client.get_account_payments(&account, 1, None).await {
            Ok(payments) if !payments.is_empty() => {
                let cursor = payments[0]
                    .get("paging_token")
                    .and_then(|t| t.as_str())
                    .map(|s| s.to_string());
                let mut last = last_cursor_arc.lock().await;
                *last = cursor;
                eprintln!("[scanner] anchored at: {:?}", *last);
            }
            Ok(_) => {
                eprintln!("[scanner] account has no payments yet");
            }
            Err(e) => {
                eprintln!("[scanner] anchor fetch failed: {}", e);
            }
        }

        tokio::spawn(async move {
            while running.load(Ordering::SeqCst) {
                sleep(Duration::from_secs(3)).await;

                let payments = match client.get_account_payments(&account, 50, None).await {
                    Ok(p) => p,
                    Err(e) if e.is_retryable() => {
                        eprintln!("[scanner] retryable error, backing off: {}", e);
                        sleep(Duration::from_secs(5)).await;
                        continue;
                    }
                    Err(e) => {
                        eprintln!("[scanner] fatal error, stopping: {}", e);
                        break;
                    }
                };

                if payments.is_empty() {
                    continue;
                }

                let mut last = last_cursor_arc.lock().await;

                let new_payments: Vec<serde_json::Value> = match last.as_ref() {
                    Some(anchor) => payments
                        .iter()
                        .take_while(|p| {
                            p.get("paging_token")
                                .and_then(|t| t.as_str())
                                .map(|t| t != anchor)
                                .unwrap_or(false)
                        })
                        .cloned()
                        .collect(),
                    None => {
                        *last = payments
                            .first()
                            .and_then(|p| p.get("paging_token"))
                            .and_then(|t| t.as_str())
                            .map(|s| s.to_string());
                        continue;
                    }
                };

                if new_payments.is_empty() {
                    continue;
                }

                eprintln!("[scanner] found {} new payment(s)", new_payments.len());

                *last = payments
                    .first()
                    .and_then(|p| p.get("paging_token"))
                    .and_then(|t| t.as_str())
                    .map(|s| s.to_string());
                drop(last);

                for payment in new_payments.into_iter().rev() {
                    let tx_hash = payment
                        .get("transaction_hash")
                        .and_then(|h| h.as_str())
                        .unwrap_or("");
                    
                    eprintln!("[scanner] processing: {}...", &tx_hash[..16.min(tx_hash.len())]);

                    let created_at = payment
                        .get("created_at")
                        .and_then(|v| v.as_str())
                        .and_then(|s| chrono::DateTime::parse_from_rfc3339(s).ok())
                        .map(|dt| dt.timestamp());
                    
                    let ledger = payment.get("ledger").and_then(|v| v.as_u64());
                    
                    let extracted = extract_payments(&payment);

                    if extracted.is_empty() {
                        eprintln!("[scanner] no payments found in operation, skipping");
                        continue;
                    }

                    for extracted_payment in extracted {
                        eprintln!(
                            "[scanner] ✅ DETECTED: {} -> {} @ {} XLM",
                            &extracted_payment.from[..8.min(extracted_payment.from.len())],
                            &extracted_payment.to[..8.min(extracted_payment.to.len())],
                            extracted_payment.amount_xlm
                        );

                        on_payment(TransactionInfo {
                            signature: tx_hash.to_string(),
                            from: extracted_payment.from,
                            to: extracted_payment.to,
                            amount_stroops: extracted_payment.amount_stroops,
                            amount_xlm: extracted_payment.amount_xlm,
                            success: extracted_payment.success,
                            timestamp: created_at,
                            ledger,
                            fee: None,
                            asset_type: extracted_payment.asset_type.clone(),
                            asset_code: extracted_payment.asset_code.clone(),
                            asset_issuer: extracted_payment.asset_issuer.clone(),
                        });
                    }
                }
            }

            eprintln!("[scanner] stopped");
        });

        Ok(())
    }

    pub fn stop(&self) {
        self.running.store(false, Ordering::SeqCst);
    }

    pub fn is_running(&self) -> bool {
        self.running.load(Ordering::SeqCst)
    }
}

impl Clone for TransactionScanner {
    fn clone(&self) -> Self {
        Self {
            client: self.client.clone(),
            account: self.account.clone(),
            last_cursor: Arc::clone(&self.last_cursor),
            running: Arc::clone(&self.running),
        }
    }
}