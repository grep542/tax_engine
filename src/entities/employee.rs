use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EmployeeProfile {
    pub employee_id: String,
    pub employee_name: String,
    pub role: String,
    pub department: String,
}
