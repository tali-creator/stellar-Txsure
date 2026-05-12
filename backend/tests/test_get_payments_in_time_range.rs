/// Test for `get_payments_for_receiver_in_time_range`
///
/// Before running, ensure the RECEIVER account has received payments
/// on the Stellar testnet within the time range you set below.
///
/// Run with:
///   cargo test --test test_get_payments_in_time_range -- --nocapture

use tx_sure::{StellarClient, get_payments_for_receiver_in_time_range, types::TimeRange};

const HORIZON: &str = "https://horizon-testnet.stellar.org";

// --- UPDATE THESE ---
const RECEIVER: &str = "RECEIVER_PUBLIC_KEY_HERE";

// Unix timestamps — set a window that covers your test transactions.
// Example: last 24 hours
fn time_range() -> TimeRange {
    let now = chrono::Utc::now().timestamp();
    TimeRange {
        start: Some(now - 86_400), // 24 hours ago
        end: Some(now),
    }
}
// --------------------

#[tokio::test]
async fn test_get_payments_in_time_range_returns_results() {
    let client = StellarClient::new(HORIZON);

    let results = get_payments_for_receiver_in_time_range(&client, RECEIVER, time_range())
        .await
        .expect("get_payments_for_receiver_in_time_range returned an error");

    println!("Found {} payment(s) in range", results.len());
    for tx in &results {
        println!("  {} -> {} | {} XLM | ts: {:?}", tx.from, tx.to, tx.amount_xlm, tx.timestamp);
    }

    assert!(!results.is_empty(), "Expected at least one payment in the time range");

    // All results should be addressed to the receiver
    for tx in &results {
        assert_eq!(tx.to, RECEIVER);
    }
}

#[tokio::test]
async fn test_get_payments_empty_range() {
    let client = StellarClient::new(HORIZON);

    // A time range far in the past — should return nothing
    let range = TimeRange {
        start: Some(0),
        end: Some(1),
    };

    let results = get_payments_for_receiver_in_time_range(&client, RECEIVER, range)
        .await
        .expect("get_payments_for_receiver_in_time_range returned an error");

    assert!(results.is_empty(), "Expected no results for ancient time range");
    println!("Correctly returned empty results for out-of-range window");
}
