use tx_sure::cli::{Command, parse_args};
use tx_sure::client::StellarClient;
use tx_sure::core::{verify_transaction, wait_for_transaction};
use tx_sure::types::TransactionDetails;

fn print_json_output(
    success: bool,
    message: &str,
    details: Option<&TransactionDetails>,
    error: Option<&str>,
) {
    let mut output = serde_json::json!({
        "success": success,
        "message": message,
    });

    if let Some(details) = details {
        output["transaction"] = serde_json::to_value(details).unwrap();
    }

    if let Some(e) = error {
        output["error"] = serde_json::json!(e);
    }

    println!("{}", serde_json::to_string_pretty(&output).unwrap());
}

#[tokio::main]
async fn main() {
    let args = parse_args();
    let client = StellarClient::new(&args.horizon_url);

    match args.command {
        Command::Verify {
            from,
            to,
            amount,
            json,
        } => match verify_transaction(&client, &from, &to, amount).await {
            Ok(Some(details)) => {
                if json {
                    print_json_output(true, "Transaction verified.", Some(&details), None);
                } else {
                    println!("[OK] Transaction verified!");
                    println!("   Signature: {}", details.signature);
                    println!("   From: {}", details.from);
                    println!("   To: {}", details.to);
                    println!(
                        "   Amount: {} XLM ({} stroops)",
                        details.amount_xlm, details.amount_stroops
                    );
                    println!("   Status: {}", details.status);
                    println!("   Asset Type: {}", details.asset_type);
                    if let Some(code) = details.asset_code {
                        println!("   Asset Code: {}", code);
                    }
                    if let Some(time) = details.timestamp {
                        println!("   Time: {}", time);
                    }
                    if let Some(fee) = details.fee {
                        println!("   Fee: {} stroops", fee);
                    }
                    if let Some(ledger) = details.ledger {
                        println!("   Ledger: {}", ledger);
                    }
                }
            }
            Ok(None) => {
                if json {
                    print_json_output(false, "No matching transaction found.", None, None);
                } else {
                    println!("[NOT FOUND] No matching transaction found.");
                }
            }
            Err(e) => {
                if json {
                    print_json_output(false, "Verification failed.", None, Some(&e.to_string()));
                } else {
                    eprintln!("Error: {}", e);
                }
            }
        },

        Command::Wait {
            from,
            to,
            amount,
            timeout,
            json,
        } => {
            if !json {
                println!("Waiting for transaction (timeout: {}s)...", timeout);
            }
            match wait_for_transaction(&client, &from, &to, amount, timeout).await {
                Ok(Some(details)) => {
                    if json {
                        print_json_output(true, "Transaction confirmed.", Some(&details), None);
                    } else {
                        println!("[OK] Transaction confirmed!");
                        println!("   Signature: {}", details.signature);
                        println!("   From: {}", details.from);
                        println!("   To: {}", details.to);
                        println!(
                            "   Amount: {} XLM ({} stroops)",
                            details.amount_xlm, details.amount_stroops
                        );
                        if let Some(time) = details.timestamp {
                            println!("   Time: {}", time);
                        }
                        if let Some(fee) = details.fee {
                            println!("   Fee: {} stroops", fee);
                        }
                    }
                }
                Ok(None) => {
                    if json {
                        print_json_output(false, "Timed out. Transaction not found.", None, None);
                    } else {
                        println!("[TIMEOUT] Timed out. Transaction not found.");
                    }
                }
                Err(e) => {
                    if json {
                        print_json_output(false, "Wait failed.", None, Some(&e.to_string()));
                    } else {
                        eprintln!("Error: {}", e);
                    }
                }
            }
        }
    }
}