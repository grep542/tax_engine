use crate::ai::response_parser::ClaudeCreditResponse;
use anyhow::Result;
use std::path::Path;

pub struct Reporter;

impl Reporter {
    pub fn write_json(analysis: &ClaudeCreditResponse, output_dir: &Path) -> Result<()> {
        std::fs::create_dir_all(output_dir)?;
        let file_name = "analysis.json".to_string();
        let output_path = output_dir.join(file_name);
        let json = serde_json::to_string_pretty(analysis)?;
        std::fs::write(&output_path, json)?;
        println!("  report written: {}", output_path.display());
        Ok(())
    }

    pub fn write_portfolio_csv(
        analyses: &[(&str, ClaudeCreditResponse)],
        output_path: &Path,
    ) -> Result<()> {
        let mut writer = csv::Writer::from_path(output_path)?;
        writer.write_record([
            "Company",
            "Credit Type",
            "IRC Section",
            "Confidence",
            "Est Low",
            "Est High",
            "Evidence",
        ])?;

        for (company_name, analysis) in analyses {
            for credit in &analysis.credits {
                writer.write_record([
                    company_name,
                    credit.name.as_str(),
                    "",
                    &credit.confidence.to_string(),
                    &credit.estimated_value.to_string(),
                    &credit.estimated_value.to_string(),
                    credit.reasoning.as_str(),
                ])?;
            }
        }

        writer.flush()?;
        println!("portfolio report written: {}", output_path.display());
        Ok(())
    }

    pub fn print_summary(company_name: &str, analysis: &ClaudeCreditResponse) {
        println!("\n==========================================");
        println!("Company: {}", company_name);

        if analysis.credits.is_empty() {
            println!("No credits detected.");
            println!("==========================================\n");
            return;
        }

        for credit in &analysis.credits {
            println!("\nCredit: {}", credit.name);
            println!("Confidence: {}", credit.confidence);
            println!("Estimated value: ${:.0}", credit.estimated_value);
            println!("Reasoning: {}", credit.reasoning);
        }

        println!("==========================================\n");
    }
}
