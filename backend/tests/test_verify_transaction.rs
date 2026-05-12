/// Test for `verify_transaction`
///
/// Before running, update SENDER, RECEIVER, and AMOUNT to match
/// a real transaction you have already sent on the Stellar testnet.
///
/// Run with:
///   cargo test --test test_verify_transaction -- --nocapture

use tx_sure::{StellarClient, verify_transaction};

const HORIZON: &str = "https://horizon-testnet.stellar.org";

// --- UPDATE THESE ---
const SENDER: &str = "SENDER_PUBLIC_KEY_HERE";
const RECEIVER: &str = "RECEIVER_PUBLIC_KEY_HERE";
const AMOUNT: f64 = 10.0; // XLM sent in the transaction
// --------------------

#[tokio::test]
async fn test_verify_transaction_found() {
    let client = StellarClient::new(HORIZON);

    let result = verify_transaction(&client, SENDER, RECEIVER, AMOUNT)
        .await
        .expect("verify_transaction returned an error");

    assert!(result.is_some(), "Expected to find the transaction but got None");

    let details = result.unwrap();
    println!("Transaction found: {:#?}", details);

    assert_eq!(details.from, SENDER);
    assert_eq!(details.to, RECEIVER);
    assert!(details.success);
    assert!((details.amount_xlm - AMOUNT).abs() < 0.0000001);
}

#[tokio::test]
async fn test_verify_transaction_not_found() {
    let client = StellarClient::new(HORIZON);

    // Use an amount that was never sent to ensure no match
    let result = verify_transaction(&client, SENDER, RECEIVER, 0.0000001)
        .await
        .expect("verify_transaction returned an error");

    assert!(result.is_none(), "Expected None for a non-existent transaction");
}
