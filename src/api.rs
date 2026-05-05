use reqwest::blocking::Client;
use crate::model::*;

pub fn call_openai(api_key: &str, language: &str, code: &str) -> Result<String, String> {
    if api_key.trim().is_empty() {
        return Err("API key is required.".into());
    }
    if code.trim().is_empty() {
        return Err("Please paste some source code first.".into());
    }

    let prompt = format!(
        "You are an expert {} developer and technical writer. \
         Add clear, concise inline comments to the following {} code. \
         Explain what each function, block, and non-obvious line does. \
         Return ONLY the commented code — no markdown fences, no preamble.\n\n{}",
        language, language, code
    );

    let body = OpenAIRequest {
        model: "gpt-4o".into(),
        messages: vec![Message {
            role: "user".into(),
            content: prompt,
        }],
        temperature: 0.2,
        max_tokens: 2000,
    };

    let client = Client::new();
    let resp = client
        .post("https://openrouter.ai/api/v1/chat/completions")
        .bearer_auth(api_key)
        .json(&body)
        .send()
        .map_err(|e| format!("Network error: {e}"))?;

    if !resp.status().is_success() {
        let status = resp.status();
        let text = resp.text().unwrap_or_default();
        return Err(format!("Open Router error {status}: {text}"));
    }

    let parsed: OpenAIResponse =
        resp.json().map_err(|e| format!("Parse error: {e}"))?;

    parsed
        .choices
        .into_iter()
        .next()
        .map(|c| c.message.content)
        .ok_or_else(|| "Empty response from Open Router".into())
}