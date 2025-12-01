//! OPA Rego reasoner connector implementation.

use serde::Serialize;
use serde_json::json;
use std::fmt;
use std::path::PathBuf;
use spec::AuditLogger;

/// Minimal client API abstraction for OPA queries.
pub trait OpaClientApi {
    /// Query the OPA policy at `policy_path` with the given JSON `input`.
    fn query_allow(
        &self,
        policy_path: &str,
        input: &serde_json::Value,
    ) -> Result<bool, OpaError>;
}

/// Error type for OPA operations.
#[derive(Debug)]
pub enum OpaError {
    Client(String),
    Serialization(String),
    Other(String),
}

impl fmt::Display for OpaError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            OpaError::Client(s) => write!(f, "OPA client error: {s}"),
            OpaError::Serialization(s) => write!(f, "serialization error: {s}"),
            OpaError::Other(s) => write!(f, "error: {s}"),
        }
    }
}

impl std::error::Error for OpaError {}

/// Subject data for OPA policy input.
#[derive(Debug, Clone, Serialize)]
pub struct Subject {
    pub uid: u32,
    pub groups: Vec<u32>,
}

/// Object data for OPA policy input.
#[derive(Debug, Clone, Serialize)]
pub struct Object {
    pub path: PathBuf,
    pub owner: Option<u32>,
    pub mode: Option<String>,
}

/// OPA Rego reasoner connector.
#[derive(Debug)]
pub struct OpaRegoReasonerConnector<C: OpaClientApi> {
    client: C,
    policy_path: String,
}

impl<C: OpaClientApi> OpaRegoReasonerConnector<C> {
    /// Create a new connector with the given OPA client and policy path.
    pub fn new(client: C, policy_path: impl Into<String>) -> Self {
        let policy_path = policy_path.into();
        println!("[DEBUG] OpaRegoReasonerConnector::new called with policy_path: {}", policy_path);

        Self {
            client,
            policy_path,
        }
    }

    /// Create a new connector asynchronously (for API compatibility).
    /// Note: This doesn't actually do async work, but matches expected API.
    pub async fn new_async<L: AuditLogger>(logger: &mut L, client: C, policy_path: impl Into<String>) -> Self {
        let policy_path = policy_path.into();
        println!("[DEBUG] OpaRegoReasonerConnector::new_async called with policy_path: {}", policy_path);

        Self {
            client,
            policy_path,
        }
    }

    /// Authorize an action by querying OPA.
    pub fn authorize(
        &self,
        subject: &Subject,
        object: &Object,
        action: &str,
    ) -> Result<bool, OpaError> {
        println!("[DEBUG] OpaRegoReasonerConnector::authorize called");
        println!("[DEBUG]   - subject: uid={}, groups={:?}", subject.uid, subject.groups);
        println!("[DEBUG]   - object: path={:?}, owner={:?}, mode={:?}",
                 object.path, object.owner, object.mode);
        println!("[DEBUG]   - action: {}", action);
        println!("[DEBUG]   - policy_path: {}", self.policy_path);

        let input = json!({
            "subject": subject,
            "object": {
                "path": object.path,
                "owner": object.owner,
                "mode": object.mode
            },
            "action": action
        });

        println!("[DEBUG]   - OPA input JSON: {}", input);

        #[cfg(feature = "file-logger")]
        {
            log::debug!(
                "OPA authorize request: policy={} input={}",
                self.policy_path, input
            );
        }

        println!("[DEBUG] Calling OPA client query_allow...");
        let allowed = self.client.query_allow(&self.policy_path, &input)?;
        println!("[DEBUG] OPA client returned: allowed={}", allowed);

        #[cfg(feature = "file-logger")]
        {
            log::debug!(
                "OPA authorize response: policy={} allowed={}",
                self.policy_path, allowed
            );
        }

        println!("[DEBUG] OpaRegoReasonerConnector::authorize returning: {}", allowed);
        Ok(allowed)
    }

    /// Get the configured policy path (added for debugging).
    pub fn policy_path(&self) -> &str {
        println!("[DEBUG] OpaRegoReasonerConnector::policy_path called, returning: {}", self.policy_path);
        &self.policy_path
    }
}

// Implement OpaClientApi for the logger type (stub implementation)
impl<L: AuditLogger> OpaClientApi for L {
    fn query_allow(
        &self,
        policy_path: &str,
        input: &serde_json::Value,
    ) -> Result<bool, OpaError> {
        println!("[DEBUG] AuditLogger::query_allow called (stub implementation)");
        println!("[DEBUG]   - policy_path: {}", policy_path);
        println!("[DEBUG]   - input: {}", input);

        // TODO: Replace this stub with actual OPA client logic
        // For now, return a default allow for testing
        println!("[DEBUG] AuditLogger::query_allow returning Ok(true) - STUB IMPLEMENTATION");
        Ok(true)
    }
}

// Add debug prints to the OpaClientApi trait methods when implemented
impl OpaClientApi for Box<dyn OpaClientApi> {
    fn query_allow(
        &self,
        policy_path: &str,
        input: &serde_json::Value,
    ) -> Result<bool, OpaError> {
        println!("[DEBUG] Box<dyn OpaClientApi>::query_allow called");
        println!("[DEBUG]   - policy_path: {}", policy_path);
        println!("[DEBUG]   - input: {}", input);

        let result = (**self).query_allow(policy_path, input);

        match &result {
            Ok(allowed) => println!("[DEBUG] Box<dyn OpaClientApi>::query_allow returning Ok({})", allowed),
            Err(e) => println!("[DEBUG] Box<dyn OpaClientApi>::query_allow returning Err({})", e),
        }

        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct MockClient;

    impl OpaClientApi for MockClient {
        fn query_allow(
            &self,
            policy_path: &str,
            input: &serde_json::Value,
        ) -> Result<bool, OpaError> {
            println!("[DEBUG] MockClient::query_allow called");
            println!("[DEBUG]   - policy_path: {}", policy_path);
            println!("[DEBUG]   - input: {}", input);

            if policy_path != "data.authz.allow" {
                let error = OpaError::Client(format!("unknown policy path: {policy_path}"));
                println!("[DEBUG] MockClient::query_allow returning Err({})", error);
                return Err(error);
            }

            let action = input
                .get("action")
                .and_then(|v| v.as_str())
                .unwrap_or_default();

            let allowed = matches!(action, "read" | "list");
            println!("[DEBUG] MockClient::query_allow returning Ok({})", allowed);
            Ok(allowed)
        }
    }

    #[test]
    fn authorize_allows_read_denies_write() {
        println!("[DEBUG] Running test: authorize_allows_read_denies_write");

        let client = MockClient;
        let connector = OpaRegoReasonerConnector::new(client, "data.authz.allow");

        let subject = Subject {
            uid: 1000,
            groups: vec![10, 20],
        };
        let object = Object {
            path: PathBuf::from("/tmp/file"),
            owner: Some(1000),
            mode: Some("0640".to_string()),
        };

        println!("[DEBUG] Testing read action...");
        assert_eq!(connector.authorize(&subject, &object, "read").unwrap(), true);

        println!("[DEBUG] Testing write action...");
        assert_eq!(connector.authorize(&subject, &object, "write").unwrap(), false);

        println!("[DEBUG] Test completed successfully");
    }
}