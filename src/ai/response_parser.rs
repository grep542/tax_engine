use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClaudeCreditResponse {
    pub credits: Vec<ClaudeCredit>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClaudeCredit {
    pub name: String,
    pub confidence: i32,
    pub estimated_value: f64,
    pub reasoning: String,
}

pub fn parse_claude_response(raw_text: &str) -> Result<ClaudeCreditResponse> {
    let cleaned = raw_text
        .trim()
        .trim_start_matches("```json")
        .trim_start_matches("```")
        .trim_end_matches("```")
        .trim();

    let parsed: ClaudeCreditResponse = serde_json::from_str(cleaned)
        .context("Claude response was not valid JSON in the expected schema")?;

    for credit in &parsed.credits {
        anyhow::ensure!(
            (0..=100).contains(&credit.confidence),
            "Claude confidence must be between 0 and 100"
        );
        anyhow::ensure!(
            !credit.name.trim().is_empty(),
            "Claude credit name must not be empty"
        );
        anyhow::ensure!(
            !credit.reasoning.trim().is_empty(),
            "Claude reasoning must not be empty"
        );
    }

    Ok(parsed)
}

#[cfg(test)]
mod tests {
    use super::parse_claude_response;

    #[test]
    fn parses_valid_credit_response() {
        let parsed = parse_claude_response(
            r#"{
                "credits": [
                    {
                        "name": "R&D Tax Credit",
                        "confidence": 85,
                        "estimated_value": 120000,
                        "reasoning": "Engineering payroll indicates R&D activity"
                    }
                ]
            }"#,
        )
        .expect("valid response");

        assert_eq!(parsed.credits.len(), 1);
        assert_eq!(parsed.credits[0].confidence, 85);
    }
}
