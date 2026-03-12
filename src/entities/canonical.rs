use serde::{Deserialize, Serialize};

#[derive(Debug, Default, Clone, Serialize, Deserialize)]
pub struct NormalizedDataset {
    pub payroll_records: Vec<PayrollRecord>,
    pub expenses: Vec<ExpenseRecord>,
    pub company_name: Option<String>,
    pub industry: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PayrollRecord {
    pub employee_id: String,
    pub employee_name: String,
    pub role: String,
    pub department: String,
    pub wages: f64,
    pub payroll_tax: f64,
    pub project: Option<String>,
    pub period: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExpenseRecord {
    pub category: String,
    pub amount: f64,
    pub project: Option<String>,
    pub department: Option<String>,
    pub description: Option<String>,
    pub date: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum RoleClass {
    Engineer,
    Developer,
    Researcher,
    Manager,
    Sales,
    Operations,
    Finance,
    Unknown,
}

impl RoleClass {
    pub fn from_str(role: &str) -> Self {
        let normalized = role.to_lowercase();
        if normalized.contains("engineer") || normalized.contains("engineering") {
            return Self::Engineer;
        }
        if normalized.contains("developer")
            || normalized.contains("dev")
            || normalized.contains("software")
        {
            return Self::Developer;
        }
        if normalized.contains("research")
            || normalized.contains("scientist")
            || normalized.contains("r&d")
        {
            return Self::Researcher;
        }
        if normalized.contains("manager")
            || normalized.contains("director")
            || normalized.contains("vp")
        {
            return Self::Manager;
        }
        if normalized.contains("sales") || normalized.contains("account executive") {
            return Self::Sales;
        }
        if normalized.contains("finance")
            || normalized.contains("accounting")
            || normalized.contains("cfo")
        {
            return Self::Finance;
        }
        if normalized.contains("ops") || normalized.contains("operations") {
            return Self::Operations;
        }
        Self::Unknown
    }

    pub fn is_rd_eligible(&self) -> bool {
        matches!(self, Self::Engineer | Self::Developer | Self::Researcher)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ExpenseClass {
    ResearchDevelopment,
    CloudInfrastructure,
    ContractLabor,
    Equipment,
    Travel,
    Supplies,
    Other,
}

impl ExpenseClass {
    pub fn from_str(category: &str) -> Self {
        let normalized = category.to_lowercase();
        if normalized.contains("r&d")
            || normalized.contains("research")
            || normalized.contains("development")
            || normalized.contains("qre")
        {
            return Self::ResearchDevelopment;
        }
        if normalized.contains("cloud")
            || normalized.contains("aws")
            || normalized.contains("azure")
            || normalized.contains("gcp")
            || normalized.contains("hosting")
        {
            return Self::CloudInfrastructure;
        }
        if normalized.contains("contract")
            || normalized.contains("consultant")
            || normalized.contains("freelance")
        {
            return Self::ContractLabor;
        }
        if normalized.contains("equipment")
            || normalized.contains("hardware")
            || normalized.contains("computer")
        {
            return Self::Equipment;
        }
        if normalized.contains("travel")
            || normalized.contains("flight")
            || normalized.contains("hotel")
        {
            return Self::Travel;
        }
        if normalized.contains("supplies") || normalized.contains("materials") {
            return Self::Supplies;
        }
        Self::Other
    }

    pub fn is_rd_eligible(&self) -> bool {
        matches!(
            self,
            Self::ResearchDevelopment | Self::CloudInfrastructure | Self::ContractLabor
        )
    }
}
