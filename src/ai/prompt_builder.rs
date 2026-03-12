use crate::analysis::summarizer::CompanySummary;
use crate::entities::canonical::NormalizedDataset;
use crate::graph::graph_builder::TaxGraph;
use anyhow::Result;
use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
pub struct ClaudePromptInput {
    pub task: &'static str,
    pub instructions: &'static str,
    pub summary: CompanySummary,
}

pub fn build_prompt_input(
    company_name: &str,
    dataset: &NormalizedDataset,
    industry: Option<&str>,
) -> ClaudePromptInput {
    let graph = TaxGraph::build(company_name, industry, dataset);
    let summary = CompanySummary::from_graph_and_dataset(&graph, dataset, company_name, industry);

    ClaudePromptInput {
        task: "analyze_company_for_unclaimed_tax_credits",
        instructions:
            "Use only the supplied JSON summary. Return strict JSON matching the requested schema.",
        summary,
    }
}

pub fn build_prompt_json(
    company_name: &str,
    dataset: &NormalizedDataset,
    industry: Option<&str>,
) -> Result<String> {
    serde_json::to_string_pretty(&build_prompt_input(company_name, dataset, industry))
        .map_err(Into::into)
}
