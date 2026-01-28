# Start OPA Server >> opa run --server --set=decision_logs.console=true
# cargo run --example opa_rego --features file-logger,opa-rego-reasoner,serde,workflow -- ./tests/workflow/jedis.json --config ./tests/posix/jedis.json
cargo run --example opa-rego --features file-logger,opa-rego-reasoner,serde
