mod payee;
mod transaction;

use std::env;
use std::fs::{self, File};
use std::io::Write;

use mt940::{
    parse_mt940,
    sanitizers::sanitize,
    ExtDebitOrCredit::{Credit, Debit},
    StatementLine,
};
use ollama_rs::Ollama;

use payee::{get_payee_known, get_payee_via_llm, load_known_payees};
use transaction::YNABTransaction;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Parse command-line arguments
    let args: Vec<String> = env::args().collect();
    if args.len() < 3 || args.len() > 4 {
        eprintln!("Usage: {} <input.sta> <output.csv> [model]", args[0]);
        eprintln!("  model: Optional LLM model name (e.g., 'devstral:24b')");
        eprintln!("         If not provided, unknown payees will be left empty");
        std::process::exit(1);
    }

    let input_file = &args[1];
    let output_file = &args[2];
    let model = args.get(3).map(|s| s.as_str());

    // Load known payees from file (empty vec if file doesn't exist)
    let known_payees = load_known_payees();

    let input = fs::read_to_string(input_file)?;
    let sanitized = sanitize(&input);

    let parsed = parse_mt940(&sanitized)?;

    // Define Ollama LLM client only if model is provided
    let ollama = if model.is_some() {
        Some(Ollama::default())
    } else {
        None
    };

    let statements: Vec<StatementLine> =
        parsed.into_iter().flat_map(|m| m.statement_lines).collect();

    let mut transactions = Vec::new();
    for s in statements {
        let mut ynab = YNABTransaction::new();

        // Skip transactions without a date
        let Some(date) = s.entry_date else {
            eprintln!("Warning: Skipping transaction without date");
            continue;
        };
        ynab.date = date;
        let amount = s.amount;
        let transactiontype = &s.ext_debit_credit_indicator;
        ynab.amount = match transactiontype {
            Debit => -amount, // Outflow is negative
            Credit => amount, // Inflow is positive
            _ => amount,
        };
        if let Some(mt940::InformationToAccountOwner::Plain(v)) = s.information_to_account_owner {
            // Clean up the transaction description
            let info = v
                .replace(['\n', ','], "")
                .replace("BEA", "")
                .replace("STICHTING MOLLIE PAYMENTS", "")
                .replace("BETAALPAS", "")
                .split_whitespace()
                .collect::<Vec<_>>()
                .join(" ");

            ynab.payee = match get_payee_known(&info, &known_payees) {
                Some(p) => p,
                None => {
                    ynab.memo = info.clone();
                    // Only use LLM if model is provided
                    if let (Some(ollama_client), Some(model_name)) = (&ollama, model) {
                        get_payee_via_llm(ollama_client, &info, model_name).await
                    } else {
                        String::new() // Leave payee empty if no model
                    }
                }
            };
        }

        // println!("{}", ynab);

        transactions.push(ynab);
    }

    // Save to CSV file
    let mut output = File::create(output_file)?;
    writeln!(output, "Date,Payee,Memo,Amount")?;
    for transaction in &transactions {
        writeln!(output, "{}", transaction)?;
    }

    println!(
        "Successfully converted {} transactions to {}",
        transactions.len(),
        output_file
    );
    Ok(())
}
