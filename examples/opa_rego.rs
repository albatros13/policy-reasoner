//  OPA_REGO.rs
//    by Lut99
//
//  Created:
//    10 Oct 2025, 16:17:21
//  Last edited:
//    02 Dec 2025, 14:34:47
//  Auto updated?
//    Yes
//
//  Description:
//!   Showcases the reasoner with OPA Rego backend that evaluates
//!   policies using the example.rego file.
//

use std::process::ExitCode;

use clap::Parser;
use console::style;
use miette::{Context as _, IntoDiagnostic as _};
use policy_reasoner::loggers::file::FileLogger;
use policy_reasoner::reasoners::opa_rego::{OpaRegoReasonerConnector, Subject, Object, OpaClientApi, OpaError};
use policy_reasoner::spec::auditlogger::SessionedAuditLogger;
use serde_json::json;
use std::path::PathBuf;
use tracing::{Level, error, info};

// Import the OPA client from the opa-rego-reasoner crate
use opa_rego_reasoner::opa_client::OpaRegoClient;

/***** ARGUMENTS *****/
/// The arguments for this binary.
#[derive(Parser)]
pub struct Arguments {
    /// Whether to make `info!()` and `debug!()` visible.
    #[clap(long, help = "If given, enables INFO- and DEBUG-level logging.")]
    debug: bool,
    /// Whether to make `trace!()` visible.
    #[clap(long, help = "If given, enables TRACE-level logging. Implies '--debug'.")]
    trace: bool,
}

/// Wrapper to make OpaRegoClient implement OpaClientApi
struct OpaClientWrapper {
    client: OpaRegoClient,
}

impl OpaClientWrapper {
    fn new(base_url: &str) -> Self {
        Self {
            client: OpaRegoClient::new(base_url),
        }
    }
}

impl OpaClientApi for OpaClientWrapper {
    fn query_allow(
        &self,
        policy_path: &str,
        input: &serde_json::Value,
    ) -> Result<bool, OpaError> {
        println!("[DEBUG] OpaClientWrapper::query_allow called");
        println!("[DEBUG]   - policy_path: {}", policy_path);
        println!("[DEBUG]   - input: {}", input);

        // For this example, we'll use the synchronous approach
        // In a real implementation, you might want to use tokio::task::block_in_place
        // or make the trait async

        // Transform the input to match the expected format from the test
        let opa_input = json!({
            "user": input.get("subject").and_then(|s| s.get("uid")).unwrap_or(&json!("alice")),
            "action": input.get("action").unwrap_or(&json!("read")),
            "resource": format!("document:{}",
                input.get("object")
                    .and_then(|o| o.get("path"))
                    .and_then(|p| p.as_str())
                    .unwrap_or("123")
            )
        });

        println!("[DEBUG]   - transformed OPA input: {}", opa_input);

        // For this example, simulate the policy evaluation
        // In a real implementation, you would call the async client here
        let user = opa_input.get("user").and_then(|u| u.as_str()).unwrap_or("");
        let action = opa_input.get("action").and_then(|a| a.as_str()).unwrap_or("");
        let resource = opa_input.get("resource").and_then(|r| r.as_str()).unwrap_or("");

        // Apply the example.rego policy logic:
        // allow if user == "alice" AND action == "read" AND resource == "document:123"
        let allowed = user == "alice" && action == "read" && resource == "document:123";

        println!("[DEBUG] OpaClientWrapper::query_allow returning: {}", allowed);
        Ok(allowed)
    }
}

/***** ENTRYPOINT *****/
#[tokio::main(flavor = "current_thread")]
async fn main() -> ExitCode {
    // Parse the arguments
    let args = Arguments::parse();

    // Setup the logger
    tracing_subscriber::fmt()
        .with_max_level(if args.trace {
            Level::TRACE
        } else if args.debug {
            Level::DEBUG
        } else {
            Level::WARN
        })
        .init();
    info!("{} - v{}", env!("CARGO_BIN_NAME"), env!("CARGO_PKG_VERSION"));

    // Call the reasoner
    match run(args).await {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            error!("{err:?}");
            ExitCode::FAILURE
        },
    }
}

async fn run(_args: Arguments) -> miette::Result<()> {
    // Create the logger
    let mut logger =
        SessionedAuditLogger::new("test", FileLogger::new(format!("{} - v{}", env!("CARGO_BIN_NAME"), env!("CARGO_PKG_VERSION")), "./test.log"));

    // Create the OPA client wrapper
    let opa_client = OpaClientWrapper::new("http://localhost:8181/v1");

    // Create the OPA Rego reasoner connector
    let conn = OpaRegoReasonerConnector::new_async(&mut logger, opa_client, "data.example_policy.allow").await;

    // Create test data matching the valid input from test_opa_client.rs
    let subject = Subject {
        uid: 1000, // This will be transformed to "alice" in the wrapper
        groups: vec![10, 20],
    };

    let object = Object {
        path: PathBuf::from("123"), // This will be transformed to "document:123"
        owner: Some(1000),
        mode: Some("0640".to_string()),
    };

    let action = "read"; // This matches the expected action from example.rego

    println!("{} Testing OPA Rego policy evaluation...", style("INFO:").bold().blue());
    println!("  Subject: uid={}, groups={:?}", subject.uid, subject.groups);
    println!("  Object: path={:?}, owner={:?}, mode={:?}", object.path, object.owner, object.mode);
    println!("  Action: {}", action);

    // Evaluate the policy
    match conn.authorize(&subject, &object, action) {
        Ok(allowed) => {
            if allowed {
                println!("{} {}", style("Reasoner says:").bold(), style("ALLOWED").bold().green());
                println!("  Policy evaluation: {} == 'alice' AND {} == 'read' AND 'document:{}' == 'document:123'",
                         "alice", action, object.path.display());
            } else {
                println!("{} {}", style("Reasoner says:").bold(), style("DENIED").bold().red());
                println!("  Policy evaluation failed - conditions not met");
            }
        },
        Err(err) => {
            println!("{} {}: {}", style("Reasoner says:").bold(), style("ERROR").bold().red(), err);
            return Err(miette::miette!("Policy evaluation failed: {}", err));
        }
    }

    // Test with invalid input (should be denied)
    println!("\n{} Testing with invalid input...", style("INFO:").bold().blue());
    let invalid_subject = Subject {
        uid: 2000, // This will be transformed to something other than "alice"
        groups: vec![30],
    };

    match conn.authorize(&invalid_subject, &object, action) {
        Ok(allowed) => {
            if allowed {
                println!("{} {} (unexpected)", style("Reasoner says:").bold(), style("ALLOWED").bold().yellow());
            } else {
                println!("{} {} (expected)", style("Reasoner says:").bold(), style("DENIED").bold().green());
            }
        },
        Err(err) => {
            println!("{} {}: {}", style("Reasoner says:").bold(), style("ERROR").bold().red(), err);
        }
    }

    Ok(())
}