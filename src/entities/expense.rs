use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExpenseProfile {
    pub category: String,
    pub amount: f64,
}
