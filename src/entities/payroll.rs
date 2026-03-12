use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PayrollProfile {
    pub wages: f64,
    pub payroll_tax: f64,
}
