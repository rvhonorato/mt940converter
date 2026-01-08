use ollama_rs::{generation::completion::request::GenerationRequest, Ollama};
use std::fs;
use std::path::Path;

const PROMPT_TEMPLATE: &str =
    "Extract the company name from this text and respond ONLY with the company name: ";
const PAYEE_FILE: &str = "payee.txt";

/// Load known payees from payee.txt file
/// Returns an empty vector if the file doesn't exist
pub fn load_known_payees() -> Vec<String> {
    if Path::new(PAYEE_FILE).exists() {
        fs::read_to_string(PAYEE_FILE)
            .ok()
            .map(|content| {
                content
                    .lines()
                    .map(|line| line.trim())
                    .filter(|line| !line.is_empty())
                    .map(String::from)
                    .collect()
            })
            .unwrap_or_default()
    } else {
        Vec::new()
    }
}

/// Check if the transaction info matches any known payee
pub fn get_payee_known(info: &str, known_payees: &[String]) -> Option<String> {
    let info_lower = info.to_lowercase();
    known_payees
        .iter()
        .find(|payee| info_lower.contains(&payee.to_lowercase()))
        .map(|payee| payee.to_string())
}

/// Use LLM to extract payee name from transaction info
pub async fn get_payee_via_llm(ollama: &Ollama, info: &str, model: &str) -> String {
    let prompt = PROMPT_TEMPLATE.to_string() + info;

    let res = ollama
        .generate(GenerationRequest::new(model.to_string(), prompt))
        .await;
    match res {
        Ok(v) => v.response.to_string(),
        Err(_) => String::new(),
    }
}
