use crate::error::TxSureError;
use reqwest::Client;
use serde_json::Value;

#[derive(Clone)]
pub struct StellarClient {
    horizon_url: String,
    http_client: Client,
}

impl StellarClient {
    pub fn new(horizon_url: &str) -> Self {
        Self {
            horizon_url: horizon_url.to_string(),
            http_client: Client::new(),
        }
    }

    pub async fn get_account_transactions(
        &self,
        account_id: &str,
        limit: usize,
        cursor: Option<&str>,
    ) -> Result<Vec<Value>, TxSureError> {
        let mut url = format!(
            "{}/accounts/{}/transactions?order=desc&limit={}",
            self.horizon_url, account_id, limit
        );
        
        if let Some(c) = cursor {
            url.push_str(&format!("&cursor={}", c));
        }

        let response = self
            .http_client
            .get(&url)
            .send()
            .await
            .map_err(|e| TxSureError::from(e))?;

        if !response.status().is_success() {
            return Err(TxSureError::HttpStatusError(response.status().as_u16()));
        }

        let json: Value = response
            .json()
            .await
            .map_err(|e| TxSureError::JsonParseError(e.to_string()))?;

        let records = json
            .get("_embedded")
            .and_then(|e| e.get("records"))
            .and_then(|r| r.as_array())
            .ok_or(TxSureError::MissingField)?;

        Ok(records.clone())
    }

    pub async fn get_transaction(&self, tx_hash: &str) -> Result<Value, TxSureError> {
        let url = format!("{}/transactions/{}", self.horizon_url, tx_hash);

        let response = self
            .http_client
            .get(&url)
            .send()
            .await
            .map_err(|e| TxSureError::from(e))?;

        if response.status().as_u16() == 404 {
            return Err(TxSureError::TransactionNotFound);
        }

        if !response.status().is_success() {
            return Err(TxSureError::HttpStatusError(response.status().as_u16()));
        }

        let json: Value = response
            .json()
            .await
            .map_err(|e| TxSureError::JsonParseError(e.to_string()))?;

        Ok(json)
    }

    pub async fn get_account_payments(
        &self,
        account_id: &str,
        limit: usize,
        cursor: Option<&str>,
    ) -> Result<Vec<Value>, TxSureError> {
        let mut url = format!(
            "{}/accounts/{}/payments?order=desc&limit={}",
            self.horizon_url, account_id, limit
        );
        
        if let Some(c) = cursor {
            url.push_str(&format!("&cursor={}", c));
        }

        let response = self
            .http_client
            .get(&url)
            .send()
            .await
            .map_err(|e| TxSureError::from(e))?;

        if !response.status().is_success() {
            return Err(TxSureError::HttpStatusError(response.status().as_u16()));
        }

        let json: Value = response
            .json()
            .await
            .map_err(|e| TxSureError::JsonParseError(e.to_string()))?;

        let records = json
            .get("_embedded")
            .and_then(|e| e.get("records"))
            .and_then(|r| r.as_array())
            .ok_or(TxSureError::MissingField)?;

        Ok(records.clone())
    }

    pub async fn get_payments_for_account_in_time_range(
        &self,
        account_id: &str,
        start_time: Option<i64>,
        end_time: Option<i64>,
    ) -> Result<Vec<Value>, TxSureError> {
        let mut all_payments: Vec<Value> = Vec::new();
        let mut cursor: Option<String> = None;

        loop {
            let batch = self
                .get_account_payments(account_id, 200, cursor.as_deref())
                .await?;

            if batch.is_empty() {
                break;
            }

            for payment in &batch {
                let created_at = payment
                    .get("created_at")
                    .and_then(|v| v.as_str())
                    .and_then(|s| chrono::DateTime::parse_from_rfc3339(s).ok())
                    .map(|dt| dt.timestamp());

                // Stop if we've gone past the start time
                if let (Some(start), Some(ct)) = (start_time, created_at) {
                    if ct < start {
                        return Ok(all_payments);
                    }
                }

                // Skip payments newer than end time
                if let (Some(end), Some(ct)) = (end_time, created_at) {
                    if ct > end {
                        continue;
                    }
                }

                all_payments.push(payment.clone());
            }

            if batch.len() < 200 {
                break;
            }

            cursor = batch
                .last()
                .and_then(|p| p.get("paging_token"))
                .and_then(|v| v.as_str())
                .map(|s| s.to_string());
        }

        Ok(all_payments)
    }
}