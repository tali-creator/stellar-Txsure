/// Test for `get_latest_transactions_for_account`
///
/// Before running, ensure the ACCOUNT has transaction history on the testnet.
///
/// Run with:
///   cargo test --test test_get_latest_transactions -- --nocapture

use tx_sure::{StellarClient, get_latest_transactions_for_account};

const HORIZON: &str = "https://horizon-testnet.stellar.org";

// --- UPDATE THIS ---
const ACCOUNT: &str = "ACCOUNT_PUBLIC_KEY_HERE";
// -------------------

#[tokio::test]
async fn test_get_latest_transactions_returns_results() {
    let client = StellarClient::new(HORIZON);

    let results = get_latest_transactions_for_account(&client, ACCOUNT, 10)
        .await
        .expect("get_latest_transactions_for_account returned an error");

    println!("Fetched {} transaction(s)", results.len());
    for tx in &results {
        println!("  hash: {} | success: {} | ts: {:?}", tx.signature, tx.success, tx.timestamp);
    }

    assert!(!results.is_empty(), "Expected at least one transaction");
    assert!(results.len() <= 10, "Should not exceed requested limit");
}

#[tokio::test]
async fn test_get_latest_transactions_limit_respected() {
    let client = StellarClient::new(HORIZON);

    let results = get_latest_transactions_for_account(&client, ACCOUNT, 3)
        .await
        .expect("get_latest_transactions_for_account returned an error");

    println!("Fetched {} transaction(s) with limit 3", results.len());
    assert!(results.len() <= 3);
}
