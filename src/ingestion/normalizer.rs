use crate::entities::canonical::{ExpenseRecord, NormalizedDataset, PayrollRecord};
use crate::ingestion::column_mapper::build_mapping;
use crate::ingestion::csv_loader::RawRow;
use std::collections::HashMap;

pub struct Normalizer;

impl Normalizer {
    pub fn normalize(rows: &[RawRow]) -> NormalizedDataset {
        if rows.is_empty() {
            return NormalizedDataset::default();
        }

        let headers: Vec<String> = rows
            .iter()
            .flat_map(|row| row.keys().cloned())
            .collect::<std::collections::HashSet<_>>()
            .into_iter()
            .collect();
        let mapping = build_mapping(&headers);

        let mut dataset = NormalizedDataset::default();

        for row in rows {
            let mapped: HashMap<&str, &str> = row
                .iter()
                .filter_map(|(key, value)| {
                    mapping
                        .get(key)
                        .map(|canonical| (*canonical, value.as_str()))
                })
                .collect();

            if dataset.company_name.is_none() {
                dataset.company_name = mapped.get("company_name").map(|value| (*value).to_string());
            }
            if dataset.industry.is_none() {
                dataset.industry = mapped.get("industry").map(|value| (*value).to_string());
            }

            let is_payroll = mapped.contains_key("wages")
                || mapped.contains_key("salary")
                || mapped.contains_key("employee_name");
            let is_expense = mapped.contains_key("expense_category")
                || mapped.contains_key("amount")
                || mapped.contains_key("rd_expense");

            if is_payroll {
                if let Some(record) = Self::parse_payroll_row(&mapped) {
                    dataset.payroll_records.push(record);
                }
            } else if is_expense {
                if let Some(expense) = Self::parse_expense_row(&mapped) {
                    dataset.expenses.push(expense);
                }
            }
        }

        dataset
    }

    fn parse_payroll_row(row: &HashMap<&str, &str>) -> Option<PayrollRecord> {
        let employee_name = row
            .get("employee_name")
            .copied()
            .unwrap_or("Unknown")
            .trim();
        let wages = parse_currency(
            row.get("wages")
                .or(row.get("salary"))
                .copied()
                .unwrap_or("0"),
        );
        let payroll_tax = parse_currency(row.get("payroll_tax").copied().unwrap_or("0"));

        if employee_name.is_empty() && wages == 0.0 && payroll_tax == 0.0 {
            return None;
        }

        Some(PayrollRecord {
            employee_id: row.get("employee_id").copied().unwrap_or("").to_string(),
            employee_name: if employee_name.is_empty() {
                "Unknown".to_string()
            } else {
                employee_name.to_string()
            },
            role: row.get("role").copied().unwrap_or("").to_string(),
            department: row.get("department").copied().unwrap_or("").to_string(),
            wages,
            payroll_tax,
            project: row
                .get("project")
                .map(|value| (*value).to_string())
                .filter(|value| !value.is_empty()),
            period: row
                .get("period")
                .or(row.get("date"))
                .map(|value| (*value).to_string())
                .filter(|value| !value.is_empty()),
        })
    }

    fn parse_expense_row(row: &HashMap<&str, &str>) -> Option<ExpenseRecord> {
        let amount = parse_currency(
            row.get("rd_expense")
                .or(row.get("amount"))
                .copied()
                .unwrap_or("0"),
        );

        if amount == 0.0 {
            return None;
        }

        Some(ExpenseRecord {
            category: row
                .get("expense_category")
                .or(row.get("rd_expense"))
                .copied()
                .unwrap_or("Uncategorized")
                .to_string(),
            amount,
            project: row
                .get("project")
                .map(|value| (*value).to_string())
                .filter(|value| !value.is_empty()),
            department: row
                .get("department")
                .map(|value| (*value).to_string())
                .filter(|value| !value.is_empty()),
            description: None,
            date: row
                .get("date")
                .map(|value| (*value).to_string())
                .filter(|value| !value.is_empty()),
        })
    }
}

fn parse_currency(raw: &str) -> f64 {
    let cleaned: String = raw
        .chars()
        .filter(|ch| ch.is_ascii_digit() || *ch == '.' || *ch == '-')
        .collect();

    if raw.trim_start().starts_with('(') {
        cleaned.parse::<f64>().map(|value| -value).unwrap_or(0.0)
    } else {
        cleaned.parse::<f64>().unwrap_or(0.0)
    }
}

#[cfg(test)]
mod tests {
    use super::parse_currency;

    #[test]
    fn parses_currency_formats() {
        assert_eq!(parse_currency("$1,234.56"), 1234.56);
        assert_eq!(parse_currency("(1234.56)"), -1234.56);
        assert_eq!(parse_currency("abc"), 0.0);
    }
}
