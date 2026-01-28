# Star Wars Jedis Workflow Policy

This directory contains an OPA/REGO policy for the Star Wars-themed "test-jedis" workflow.

## Policy Overview

The `jedis_policy.rego` file implements a role-based access control policy for the Jedis workflow, which consists of two tasks:
1. `color-obi-wan-lightsaber` on Tatooine
2. `promote-anakin-to-master` on Moraband

The policy defines different access levels for different Star Wars characters:

### Character Roles
- **Jedi Masters**: Yoda, Mace Windu, Obi-Wan Kenobi
- **Jedi Knights**: Anakin Skywalker, Kit Fisto, Plo Koon
- **Sith Lords**: Darth Sidious, Darth Vader, Darth Maul

### Access Rules
1. **Jedi Masters** can execute any task on any planet
2. **Obi-Wan Kenobi** can specifically color his own lightsaber on Tatooine
3. **Darth Sidious** can specifically promote Anakin to master on Moraband
4. **Jedi Knights** can view but not modify the workflow
5. **Sith Lords** can view but not modify the workflow (except for Darth Sidious's specific permission)
6. All other characters are denied access by default

## Using the Policy

To use this policy with the OPA/REGO reasoner:

1. Start an OPA server with this policy loaded
2. Create an OPA client that connects to the server
3. Create a reasoner connector with the policy path "data.jedis_policy.allow"
4. Use the connector to authorize actions by providing:
   - Subject: The character attempting the action (e.g., "Darth Sidious")
   - Object: The task and location (e.g., task="promote-anakin-to-master", location="moraband")
   - Action: The action being performed (e.g., "execute" or "view")

## Testing

The `test_jedis_policy.rs` file contains tests for the policy, demonstrating various access scenarios.

## Integration with Workflow

This policy can be integrated with the "test-jedis" workflow defined in `tests/workflow/jedis.json` to enforce access control for the workflow tasks.

When a user attempts to execute a task in the workflow, the policy will be consulted to determine if the user has permission to perform that task at the specified location.