[![Audit](https://github.com/BraneFramework/policy-reasoner/actions/workflows/audit.yml/badge.svg)](https://github.com/BraneFramework/policy-reasoner/actions/workflows/audit.yml)
[![CI](https://github.com/BraneFramework/policy-reasoner/actions/workflows/ci.yml/badge.svg)](https://github.com/BraneFramework/policy-reasoner/actions/workflows/ci.yml)
[![Coverage](https://codecov.io/github/BraneFramework/policy-reasoner/graph/badge.svg?token=HP09WOG59G)](https://codecov.io/github/BraneFramework/policy-reasoner)
<!-- [![Release](https://img.shields.io/github/release/braneframework/policy-reasoner.svg)](https://github.com/braneframework/policy-reasoner/releases/latest) -->
<!-- [![License: Apache-2.0](https://img.shields.io/github/license/braneframework/policy-reasoner.svg)](https://github.com/braneframework/policy-reasoner/blob/main/LICENSE) -->

# policy-reasoner

This is a clone of the [policy-reasoner](https://github.com/BraneFramework/policy-reasoner) project that provides 
various policy evaluation backends for [Brane](https://github.com/braneframework/brane).

## OPA/Rego backend

Integration of [Open Policy Agent (OPA)](https://www.openpolicyagent.org/), a general-purpose policy engine that 
unifies policy enforcement across the stack. 
OPA provides a high-level declarative language that lets you specify policy for a wide range 
of use cases.   

Integrating OPA/Rego with Brane would provide a robust, industry-standard policy engine to 
enforce fine-grained access control and compliance rules across distributed computational 
workflows, ensuring that data governance requirements are met when orchestrating applications 
across geographically dispersed IT resources. This integration would particularly benefit 
Brane's policy experts role by offering a declarative policy language 
that can dynamically evaluate authorization decisions based on user identity, 
resource attributes, and organizational constraints.

