use crate::entities::canonical::{ExpenseClass, NormalizedDataset, RoleClass};
use crate::graph::{graph_builder::TaxGraph, traversal::project_has_rd_expense};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CompanySummary {
    pub company_name: String,
    pub industry: Option<String>,
    pub total_employees: usize,
    pub departments: Vec<String>,
    pub role_breakdown: HashMap<String, usize>,
    pub rd_eligible_employee_count: usize,
    pub rd_eligible_wages: f64,
    pub total_expenses: f64,
    pub expense_breakdown: HashMap<String, f64>,
    pub rd_expenses: f64,
    pub cloud_expenses: f64,
    pub contract_labor: f64,
    pub project_names: Vec<String>,
    pub projects_with_rd_expenses: Vec<String>,
    pub total_payroll: f64,
    pub total_payroll_tax: f64,
    pub evidence_notes: Vec<String>,
}

impl CompanySummary {
    pub fn from_graph_and_dataset(
        graph: &TaxGraph,
        dataset: &NormalizedDataset,
        company_name: &str,
        industry: Option<&str>,
    ) -> Self {
        let mut role_breakdown = HashMap::new();
        let mut rd_eligible_employee_count = 0usize;
        let mut rd_eligible_wages = 0.0f64;
        let mut departments = HashSet::new();

        for record in &dataset.payroll_records {
            let role_class = RoleClass::from_str(&record.role);
            *role_breakdown
                .entry(format!("{role_class:?}"))
                .or_insert(0usize) += 1;

            if !record.department.is_empty() {
                departments.insert(record.department.clone());
            }

            if role_class.is_rd_eligible() {
                rd_eligible_employee_count += 1;
                rd_eligible_wages += record.wages;
            }
        }

        let total_payroll = dataset
            .payroll_records
            .iter()
            .map(|record| record.wages)
            .sum();
        let total_payroll_tax = dataset
            .payroll_records
            .iter()
            .map(|record| record.payroll_tax)
            .sum();

        let mut expense_breakdown = HashMap::new();
        let mut rd_expenses = 0.0f64;
        let mut cloud_expenses = 0.0f64;
        let mut contract_labor = 0.0f64;

        for expense in &dataset.expenses {
            *expense_breakdown
                .entry(expense.category.clone())
                .or_insert(0.0) += expense.amount;

            match ExpenseClass::from_str(&expense.category) {
                ExpenseClass::ResearchDevelopment => rd_expenses += expense.amount,
                ExpenseClass::CloudInfrastructure => cloud_expenses += expense.amount,
                ExpenseClass::ContractLabor => contract_labor += expense.amount,
                _ => {}
            }
        }

        let total_expenses = dataset.expenses.iter().map(|expense| expense.amount).sum();

        let mut project_names: Vec<String> = graph.project_nodes.keys().cloned().collect();
        project_names.sort();

        let projects_with_rd_expenses = project_names
            .iter()
            .filter(|project_name| project_has_rd_expense(graph, project_name))
            .cloned()
            .collect::<Vec<_>>();

        let mut evidence_notes = Vec::new();
        if rd_eligible_employee_count > 0 {
            evidence_notes.push(format!(
                "{rd_eligible_employee_count} employees in engineering/developer/researcher roles with ${rd_eligible_wages:.0} total wages"
            ));
        }
        if rd_expenses > 0.0 {
            evidence_notes.push(format!("${rd_expenses:.0} in expenses categorized as R&D"));
        }
        if !projects_with_rd_expenses.is_empty() {
            evidence_notes.push(format!(
                "Projects with R&D expenses: {}",
                projects_with_rd_expenses.join(", ")
            ));
        }
        if cloud_expenses > 0.0 {
            evidence_notes.push(format!(
                "${cloud_expenses:.0} in cloud infrastructure expenses"
            ));
        }
        if contract_labor > 0.0 {
            evidence_notes.push(format!("${contract_labor:.0} in contract labor"));
        }

        Self {
            company_name: company_name.to_string(),
            industry: industry.map(ToString::to_string),
            total_employees: dataset.payroll_records.len(),
            departments: departments.into_iter().collect(),
            role_breakdown,
            rd_eligible_employee_count,
            rd_eligible_wages,
            total_expenses,
            expense_breakdown,
            rd_expenses,
            cloud_expenses,
            contract_labor,
            project_names,
            projects_with_rd_expenses,
            total_payroll,
            total_payroll_tax,
            evidence_notes,
        }
    }
}
