/// Test for `TransactionScanner`
///
/// This test starts the scanner on an account, then waits to detect
/// a new incoming payment. Send a payment to RECEIVER on the testnet
/// after starting the test.
///
/// Run with:
///   cargo test --test test_transaction_scanner -- --nocapture
///
/// The test will wait up to SCAN_TIMEOUT_SECS for a new payment to arrive.

use std::sync::{Arc, Mutex};
use tokio::time::{Duration, sleep};
use tx_sure::{StellarClient, scanner::TransactionScanner, types::TransactionInfo};

const HORIZON: &str = "https://horizon-testnet.stellar.org";

// --- UPDATE THIS ---
const RECEIVER: &str = "RECEIVER_PUBLIC_KEY_HERE";
const SCAN_TIMEOUT_SECS: u64 = 60;
// -------------------

#[tokio::test]
async fn test_scanner_detects_new_payment() {
    let client = StellarClient::new(HORIZON);
    let scanner = TransactionScanner::new(client, RECEIVER);

    let received: Arc<Mutex<Vec<TransactionInfo>>> = Arc::new(Mutex::new(Vec::new()));
    let received_clone = Arc::clone(&received);

    scanner
        .start(move |tx| {
            println!(
                "[scanner] detected: {} -> {} | {} XLM",
                tx.from, tx.to, tx.amount_xlm
            );
            received_clone.lock().unwrap().push(tx);
        })
        .await
        .expect("Failed to start scanner");

    println!("Scanner running. Send a payment to {} now...", RECEIVER);

    let deadline = tokio::time::Instant::now() + Duration::from_secs(SCAN_TIMEOUT_SECS);
    loop {
        if !received.lock().unwrap().is_empty() {
            break;
        }
        if tokio::time::Instant::now() >= deadline {
            break;
        }
        sleep(Duration::from_secs(2)).await;
    }

    scanner.stop();

    let txs = received.lock().unwrap();
    assert!(!txs.is_empty(), "Scanner did not detect any new payment within timeout");

    let tx = &txs[0];
    assert_eq!(tx.to, RECEIVER);
    assert!(tx.success);
    println!("Scanner correctly detected payment: {:#?}", tx);
}
