# MT940 Converter

Converts MT940 bank statement files to CSV format (YNAB-compatible).

## Features

- Parses MT940 bank statements
- Extracts payee names using known patterns or LLM (Ollama)
- Outputs CSV with Date, Payee, Memo, and Amount (with +/- signs)

## Requirements

- Rust (latest stable)
- Ollama running locally (optional, only needed if using LLM for payee extraction)

## Setup

1. Clone the repository
2. Copy `payee.txt.example` to `payee.txt` and add your known payees (one per line)

## Usage

```bash
cargo run --release <input.sta> <output.csv> [model]
```

### Without LLM (faster, no Ollama required)

```bash
cargo run --release my-statement.sta transactions.csv
```

This will:

- Match transactions against known payees from `payee.txt`
- Leave payee empty for unknown transactions (memo will still be filled)

### With LLM for unknown payees

```bash
cargo run --release my-statement.sta transactions.csv devstral:24b
```

This will:

- Match transactions against known payees from `payee.txt`
- Use the specified LLM model to extract payee names for unknown transactions

## Configuration

Create a `payee.txt` file with known payee names (one per line). The converter
will match transaction descriptions against these names.

If `payee.txt` doesn't exist:

- Without model: All payees will be empty (only memo filled)
- With model: All payees will be extracted using the LLM

## Output Format

CSV with 4 columns:

- Date (DD/MM/YYYY)
- Payee
- Memo
- Amount (+123.45 for inflow, -123.45 for outflow)
