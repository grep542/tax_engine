use tax_engine::db::models::JobStatus;
use tax_engine::jobs::job::AnalysisJobPayload;
use uuid::Uuid;

#[test]
fn job_payload_round_trips_as_json() {
    let job = AnalysisJobPayload {
        job_id: Uuid::new_v4(),
        company_id: "company_123".to_string(),
        company_name: "ABC Software".to_string(),
        payroll_path: Some("uploads/company_123/payroll.csv".to_string()),
        expenses_path: Some("uploads/company_123/expenses.csv".to_string()),
        normalized_payload_path: None,
        status: JobStatus::Pending,
        attempts: 0,
    };

    let json = serde_json::to_string(&job).expect("serialize");
    let round_trip: AnalysisJobPayload = serde_json::from_str(&json).expect("deserialize");

    assert_eq!(round_trip.company_id, "company_123");
    assert_eq!(round_trip.status, JobStatus::Pending);
}
