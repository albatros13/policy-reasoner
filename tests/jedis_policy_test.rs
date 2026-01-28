#[cfg(test)]
mod tests {
    use policy_reasoner::reasoners::opa_rego::{OpaError};
    use opa_rego_reasoner::opa_client::OpaRegoClient;
    use serde_json::json;
    use std::path::Path;
    use tokio;

    // Helper function to authorize custom JSON inputs using the real OPA server
    async fn authorize_with_opa(
        client: &OpaRegoClient,
        policy_name: &str,
        policy_file_path: &Path,
        subject: &serde_json::Value,
        object: &serde_json::Value,
        action: &str,
    ) -> Result<bool, OpaError> {
        println!("Testing Jedis policy with OPA server");
        println!("Policy: {}", policy_name);
        println!("Policy file: {}", policy_file_path.display());

        // Create the input JSON for the OPA server
        let input = json!({
            "subject": subject,
            "object": object,
            "action": action
        });

        println!("Input: {}", input);

        // Evaluate the policy using the OPA server
        let result = client.evaluate_rego_file(policy_name, policy_file_path, input)
            .await
            .map_err(|e| OpaError::Client(e.to_string()))?;

        println!("OPA server response: {}", result);

        // Extract the allow value from the result
        let allow = result
            .get("result")
            .and_then(|r| r.get("allow"))
            .and_then(|a| a.as_bool())
            .unwrap_or(false);

        Ok(allow)
    }

    #[tokio::test]
    async fn test_jedis_policy() {
        // Create the OPA client
        let client = OpaRegoClient::new("http://localhost:8181/v1");

        // Path to the Jedis policy file
        let policy_file_path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests")
            .join("opa-rego")
            .join("jedis_policy.rego");

        println!("Policy file path: {}", policy_file_path.display());

        // Policy name for OPA
        let policy_name = "jedis_policy";

        // Test cases
        let test_cases = vec![
            // Jedi Masters can execute any task
            ("Yoda", "execute", "any-task", "any-planet", true),
            ("Mace Windu", "execute", "any-task", "any-planet", true),

            // Obi-Wan can color his own lightsaber on Tatooine
            ("Obi-Wan Kenobi", "execute", "color-obi-wan-lightsaber", "tatooine", true),
            ("Obi-Wan Kenobi", "execute", "color-obi-wan-lightsaber", "coruscant", true), // Still allowed as a Jedi Master

            // Only Darth Sidious can promote Anakin to master on Moraband
            ("Darth Sidious", "execute", "promote-anakin-to-master", "moraband", true),
            ("Yoda", "execute", "promote-anakin-to-master", "moraband", true), // Allowed as a Jedi Master
            ("Anakin Skywalker", "execute", "promote-anakin-to-master", "moraband", false),

            // Jedi Knights can view but not modify the workflow
            ("Anakin Skywalker", "view", "any-task", "any-planet", true),
            ("Anakin Skywalker", "execute", "any-task", "any-planet", false),

            // Sith Lords can view the workflow
            ("Darth Vader", "view", "any-task", "any-planet", true),
            ("Darth Vader", "execute", "any-task", "any-planet", false), // Not explicitly allowed

            // Default deny
            ("Count Dooku", "view", "any-task", "any-planet", false),
            ("Count Dooku", "execute", "any-task", "any-planet", false),
        ];

        // Run the tests
        for (subject_id, action, task, location, expected) in test_cases {
            let result = authorize_with_opa(
                &client,
                policy_name,
                &policy_file_path,
                &json!({"id": subject_id}),
                &json!({"task": task, "location": location}),
                action,
            ).await;

            assert_eq!(
                result.unwrap(), 
                expected, 
                "Failed for subject={}, action={}, task={}, location={}",
                subject_id, action, task, location
            );

            println!(
                "Subject: {}, Action: {}, Task: {}, Location: {}, Result: {}",
                subject_id, action, task, location, expected
            );
        }
    }
}
