use std::collections::HashMap;
use strsim::jaro_winkler;

const FUZZY_THRESHOLD: f64 = 0.88;

pub fn map_column(raw_header: &str) -> Option<&'static str> {
    let normalized = raw_header.trim().to_lowercase();

    if let Some(exact) = exact_match(&normalized) {
        return Some(exact);
    }

    fuzzy_match(&normalized)
}

fn exact_match(header: &str) -> Option<&'static str> {
    let patterns: &[(&str, &str)] = &[
        ("employee_id", "employee_id"),
        ("emp_id", "employee_id"),
        ("worker_id", "employee_id"),
        ("employee name", "employee_name"),
        ("employee full name", "employee_name"),
        ("full name", "employee_name"),
        ("worker name", "employee_name"),
        ("job title", "role"),
        ("position", "role"),
        ("title", "role"),
        ("department", "department"),
        ("dept", "department"),
        ("division", "department"),
        ("cost center", "department"),
        ("annual salary", "salary"),
        ("base salary", "salary"),
        ("salary", "salary"),
        ("wages", "wages"),
        ("gross pay", "wages"),
        ("gross wages", "wages"),
        ("w-2 wages", "wages"),
        ("w2 wages", "wages"),
        ("fica tax", "payroll_tax"),
        ("payroll tax", "payroll_tax"),
        ("employer fica", "payroll_tax"),
        ("ss tax", "payroll_tax"),
        ("expense category", "expense_category"),
        ("category", "expense_category"),
        ("expense type", "expense_category"),
        ("amount", "amount"),
        ("expense amount", "amount"),
        ("cost", "amount"),
        ("total", "amount"),
        ("project", "project"),
        ("project name", "project"),
        ("job code", "project"),
        ("activity", "project"),
        ("qre", "rd_expense"),
        ("qualified research", "rd_expense"),
        ("r&d", "rd_expense"),
        ("research expense", "rd_expense"),
        ("company", "company_name"),
        ("company name", "company_name"),
        ("industry", "industry"),
        ("sector", "industry"),
        ("naics", "naics_code"),
        ("sic", "sic_code"),
        ("date", "date"),
        ("pay date", "date"),
        ("period", "period"),
        ("pay period", "period"),
    ];

    patterns
        .iter()
        .find_map(|(pattern, canonical)| header.contains(pattern).then_some(*canonical))
}

fn fuzzy_match(header: &str) -> Option<&'static str> {
    let candidates: &[&str] = &[
        "employee_id",
        "employee_name",
        "role",
        "department",
        "salary",
        "wages",
        "payroll_tax",
        "expense_category",
        "amount",
        "project",
        "rd_expense",
        "company_name",
        "industry",
        "date",
        "period",
    ];

    candidates
        .iter()
        .map(|candidate| (*candidate, jaro_winkler(header, candidate)))
        .filter(|(_, score)| *score >= FUZZY_THRESHOLD)
        .max_by(|left, right| left.1.total_cmp(&right.1))
        .map(|(candidate, _)| candidate)
}

pub fn build_mapping(raw_headers: &[String]) -> HashMap<String, &'static str> {
    raw_headers
        .iter()
        .filter_map(|header| map_column(header).map(|canonical| (header.clone(), canonical)))
        .collect()
}
