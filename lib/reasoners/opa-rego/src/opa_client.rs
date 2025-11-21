use reqwest::Client; // HTTP client for interacting with OPA's REST API
use reqwest::Error as ReqwestError;
use serde_json::{Value, json};
use std::{fs, path::Path};


#[derive(Debug, Clone)]
pub struct OpaRegoClient {
    /// The OPA base URL (e.g., http://localhost:8181/v1/data/).
    base_url: String,
    /// HTTP client used internally.
    http_client: Client,
}

impl OpaRegoClient {
    /// Creates a new instance of the `OpaRegoClient`.
    ///
    /// # Parameters
    /// - `base_url`: Base URL of the OPA server (e.g., `http://localhost:8181/v1/data`).
    ///
    /// # Returns
    /// A new `OpaRegoClient` instance.
    pub fn new(base_url: &str) -> Self {
        Self {
            base_url: base_url.trim_end_matches('/').to_string(),
            http_client: Client::new(),
        }
    }

    /// Evaluates a Rego policy by sending a POST request with input data.
    ///
    /// # Parameters
    /// - `policy_path`: The policy path (e.g., `example/allow`) appended to the OPA base URL.
    /// - `input_data`: JSON input for policy evaluation.
    ///
    /// # Returns
    /// A `Result` containing the evaluated response as `serde_json::Value` or a `ReqwestError`.
    pub async fn evaluate(&self, input_data: Value) -> Result<Value, ReqwestError> {
        // Construct the full OPA endpoint URL
        let policy_path= "policies";
        let url = format!("{}/{}", self.base_url, policy_path);

        println!("Policy path: {:?}", url);

        // Send a POST request with the input data
        let response = self
            .http_client
            .post(&url)
            .json(&serde_json::json!({ "input": input_data }))
            .send()
            .await?;

        // Parse the response as JSON
        let json_response: Value = response.json().await?;
        Ok(json_response)
    }

    /// Retrieves a policy from the OPA server by doing a GET request to the given path.
    ///
    /// # Parameters
    /// - `policy_path`: Path to the policy being retrieved (e.g., "example/allow").
    ///
    /// # Returns
    /// A `Result` with retrieved JSON or a `ReqwestError`.
    pub async fn get_policy(&self, policy_path: &str) -> Result<Value, ReqwestError> {
        // Construct the full OPA endpoint URL
        let url = format!("{}/{}", self.base_url, policy_path);

        // Send a GET request to retrieve the policy
        let response = self.http_client.get(&url).send().await?;

        // Parse the response as JSON
        let json_response: Value = response.json().await?;
        Ok(json_response)
    }

    //

    /// Evaluates a given `.rego` policy file directly by uploading it to the OPA server temporarily
    /// and querying the policy with the provided input data.
    ///
    /// # Parameters
    /// - `policy_name`: A unique identifier for the policy (e.g., "example_policy").
    /// - `rego_file_path`: The file path to the `.rego` file to be used.
    /// - `input_data`: A `serde_json::Value` containing the input for evaluation.
    ///
    /// # Returns
    /// The evaluation result as a JSON `Value` or an error (`ReqwestError`).
    pub async fn evaluate_rego_file(
        &self,
        policy_name: &str,
        rego_file_path: &Path,
        input_data: Value,
    ) -> Result<Value, ReqwestError> {
        // Step 1: Read the `.rego` file into a string.
        let rego_policy = fs::read_to_string(rego_file_path)
            .expect("Failed to read the .rego file");

        // Step 2: Upload the policy to the OPA server via the `/v1/policies/<policy_name>` endpoint.
        let upload_url = format!("{}/policies/{}", self.base_url, policy_name);
        let upload_response = self
            .http_client
            .put(&upload_url) // PUT is used for uploading policies
            .body(rego_policy)
            .send()
            .await?;

        // Check if the upload was successful.
        if !upload_response.status().is_success() {
            panic!(
                "Failed to upload the .rego policy: {}",
                upload_response.text().await?
            );
        }

        // Step 3: Evaluate the uploaded policy with the provided input data.
        let query_url = format!("{}/data/{}", self.base_url, policy_name);
        let query_response = self
            .http_client
            .post(&query_url)
            .json(&json!({ "input": input_data }))
            .send()
            .await?;

        // Parse the evaluation response as JSON.
        let result: Value = query_response.json().await?;

        // Step 4: Optionally delete the policy (clean up).
        self.cleanup_policy(policy_name).await?;

        // Return the evaluation result.
        Ok(result)
    }

    /// Cleans up the policy from OPA by deleting it from the server.
    ///
    /// # Parameters
    /// - `policy_name`: The name of the policy to remove.
    ///
    /// # Returns
    /// A `Result` indicating success or failure of the cleanup.
    async fn cleanup_policy(&self, policy_name: &str) -> Result<(), ReqwestError> {
        let delete_url = format!("{}/policies/{}", self.base_url, policy_name);
        self.http_client.delete(&delete_url).send().await?;
        Ok(())
    }

}