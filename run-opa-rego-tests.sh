#!/bin/bash
# RUN OPA REGO TESTS.sh
#
# Script for running the OPA REGO tests for the Jedis policy.
#
# Make this script executable with: chmod +x run-opa-rego-tests.sh
#

# Execute from the script's folder
cd "$(dirname "$0")"

# Read CLI
debug=""
for arg in $@; do
    if [[ "$arg" == "--debug" ]]; then
        debug="--debug"
    fi
done

# Run the specific test for the Jedis policy
echo "Running tests for Jedis policy..."
cargo test --test jedis_policy_test --features file-logger,opa-rego-reasoner,serde -- --nocapture

# Exit with the cargo test exit code
exit $?
