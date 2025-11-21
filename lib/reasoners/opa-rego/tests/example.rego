package example_policy

default allow = false

allow if {
    input.user == "alice"
    input.action == "read"
    input.resource == "document:123"
}
