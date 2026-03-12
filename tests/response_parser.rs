use tax_engine::ai::response_parser::parse_claude_response;

#[test]
fn rejects_out_of_bounds_confidence() {
    let result = parse_claude_response(
        r#"{
            "credits": [
                {
                    "name": "R&D Tax Credit",
                    "confidence": 101,
                    "estimated_value": 120000,
                    "reasoning": "invalid confidence"
                }
            ]
        }"#,
    );

    assert!(result.is_err());
}
