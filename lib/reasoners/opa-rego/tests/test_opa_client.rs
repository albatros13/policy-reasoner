#[cfg(test)]
mod tests {
    use opa_rego_reasoner::opa_client::OpaRegoClient;
    use serde_json::json;
    use tokio::test;

    #[tokio::test]
    async fn test_evaluate_rego_file() {
        use opa_rego_reasoner::opa_client::OpaRegoClient;
        use serde_json::json;
        use std::path::Path;

        // Initialize the OpaRegoClient
        let opa_client = OpaRegoClient::new("http://localhost:8181/v1");

        // Path to a sample `.rego` file
        // let rego_path = Path::new("C:\Users\natal\RustRoverProjects\policy-reasoner\lib\reasoners\opa-rego\tests\example.rego");
        let rego_path = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/example.rego");

        // Mock input
        let input_data = json!({
            "user": "alice",
            "action": "read",
            "resource": "document:123"
        });

        // Evaluate the policy using the .rego file
        let result = opa_client.evaluate_rego_file("example_policy", &rego_path, input_data).await;

        // Assert that the evaluation succeeds
        assert!(result.is_ok());
        assert_eq!(result.unwrap()["result"]["allow"], true);
    }

    #[tokio::test]
    async fn test_eval_policy_with_valid_input() {
        // Prepare mock or sample input data for the OPA client.
        let input_data = json!({
            "user": "alice",
            "action": "read",
            "resource": "document:123"
        });

        // Expected response (depends on policy logic, but here's a simple example)
        let expected_response = json!({
            "allow": true
        });

        // Initialize the OPA client (adjust parameters as per your OPA client's constructor).
        // For example:
        let opa_url = "http://localhost:8181/v1/data/example/allow"; // Mock endpoint or local OPA server
        let opa_client = OpaRegoClient::new(opa_url); // Replace with your actual OPA client initialization

        // Call the evaluate function using the prepared input.
        let result = opa_client.evaluate(input_data).await;

        // Assert that the result matches the expected response.
        match result {
            Ok(response) => {
                assert_eq!(response, expected_response, "Policy evaluation failed with incorrect result");
            },
            Err(err) => {
                panic!("Policy evaluation failed with an error: {:?}", err);
            },
        }
    }

    #[tokio::test]
    async fn test_eval_policy_with_invalid_input() {
        // Prepare invalid input data
        let input_data = json!({ "user": "unknown" });

        // Initialize the OPA client
        let opa_url = "http://localhost:8181/v1/data/example/allow"; // Mock endpoint or local OPA server
        let opa_client = OpaRegoClient::new(opa_url); // Replace with your actual OPA client initialization

        // Call the evaluate function and expect an error
        let result = opa_client.evaluate(input_data).await;

        // Assert that an error occurs (e.g., policy evaluates to deny or malformed input)
        assert!(result.is_err(), "Expected an error for invalid input but received a valid response");
    }

    #[tokio::test]
    async fn test_eval_policy_no_policy_found() {
        // Prepare input data
        let input_data = json!({
            "user": "alice",
            "action": "read",
            "resource": "unknown_resource"
        });

        // Initialize the OPA client with a non-existent policy path
        let opa_url = "http://localhost:8181/v1/data/unknown/package"; // Non-existent package or policy
        let opa_client = OpaRegoClient::new(opa_url); // Replace with your actual OPA client initialization

        // Call the evaluate function
        let result = opa_client.evaluate(input_data).await;

        // Assert that the evaluation fails due to a missing policy
        assert!(result.is_err(), "Expected an error for a missing policy but received a valid response");
    }
}
