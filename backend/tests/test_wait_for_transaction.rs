/// Test for `wait_for_transaction`
///
/// Before running, send a payment on the Stellar testnet, then immediately
/// run this test. It will poll until the transaction is found or timeout expires.
///
/// Run with:
///   cargo test --test test_wait_for_transaction -- --nocapture

use tx_sure::{StellarClient, wait_for_transaction};

const HORIZON: &str = "https://horizon-testnet.stellar.org";

// --- UPDATE THESE ---
const SENDER: &str = "SENDER_PUBLIC_KEY_HERE";
const RECEIVER: &str = "RECEIVER_PUBLIC_KEY_HERE";
const AMOUNT: f64 = 10.0; // XLM amount to wait for
const TIMEOUT_SECS: u64 = 60;
// --------------------

#[tokio::test]
async fn test_wait_for_transaction_found() {
    let client = StellarClient::new(HORIZON);

    let result = wait_for_transaction(&client, SENDER, RECEIVER, AMOUNT, TIMEOUT_SECS)
        .await
        .expect("wait_for_transaction returned an error");

    assert!(result.is_some(), "Transaction not found within timeout");

    let details = result.unwrap();
    println!("Transaction confirmed: {:#?}", details);

    assert_eq!(details.from, SENDER);
    assert_eq!(details.to, RECEIVER);
    assert!(details.success);
}

#[tokio::test]
async fn test_wait_for_transaction_timeout() {
    let client = StellarClient::new(HORIZON);

    // Use an amount that will never arrive to force a timeout
    let result = wait_for_transaction(&client, SENDER, RECEIVER, 0.0000001, 6)
        .await
        .expect("wait_for_transaction returned an error");

    assert!(result.is_none(), "Expected timeout (None) but got a result");
    println!("Timed out as expected");
}
