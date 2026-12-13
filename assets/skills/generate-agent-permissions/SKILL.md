---
description: Generate least-privilege agent permission configuration from a project's required workflows. Use when setting up or reviewing tool, filesystem, command, and network access.
---

## Description

Translate the workflows a project actually requires into explicit, minimal
permission configuration for an agent: every grant traced to an operation
those workflows need, and nothing beyond.

## When to Use

When setting up an agent's permissions for the first time, auditing existing
permissions, onboarding a repository to an agent, or adjusting access after
the project's workflows change.

## Inputs

The target agent and its version; the repository whose workflows drive the
grants; any existing permission configuration; the workflows the agent is
expected to run; and the caller's risk constraints — which operations demand
approval or must be refused outright.

## Instructions

1. **Read the target's documentation first.** Inspect the target agent's
   authoritative permission documentation before writing anything. Never
   invent syntax and never assume another agent's format carries over:
   permission semantics differ enough between agents that a copied rule can
   silently mean something else.
2. **Inventory the operations the workflows require.** Derive them from the
   project itself — manifests and lockfiles, scripts and task runners, CI
   configuration, contributor guidance. An operation is required only when a
   workflow the caller named actually invokes it.
3. **Classify each operation** as read, local write, destructive, network,
   deployment, or credential-sensitive. The class, not the command name,
   decides how much caution the grant gets.
4. **Default to least privilege.** Allow only the inventoried operations.
   Scope paths to the directories a workflow touches and commands to the
   exact invocations it makes. Where the target supports approval-gated
   grants, prefer them over silent allowance for consequential actions.
5. **Protect the sensitive classes.** Secrets, environment files,
   authentication material, destructive commands, package publication, and
   deployments get denial or approval gates even when a workflow could
   technically use them. Never copy a secret's value into configuration —
   grant access to the material, not a copy of it.
6. **Merge without weakening.** When configuration already exists, merge
   into it without loosening controls you did not examine. Explain the
   rationale for every material grant and every material restriction.
7. **Emit the result.** Write the target-native configuration; when the
   target's format is not yet known, emit a target-neutral permission
   matrix — operation, classification, resource, decision — that a later
   pass can translate.

## Output

The permission configuration, a concise rationale mapping each permission to
the operation that needs it, and any questions the target's documentation
could not settle.

## Verification

Validate or reload the configuration with the target's native mechanism,
then smoke-test both sides: a representative allowed operation succeeds, and
a representative denied or approval-gated operation is refused or asks.

## Gotchas

- A narrow command rule is bypassed the moment a workflow shells out — a
  wrapper that can run arbitrary commands is an arbitrary-command grant.
- Overbroad wildcards: a wildcard on a path or command class grants every
  future workflow, not just the one being configured.
- Read access is not safe access — a readable credentials file, or a command
  that prints environment variables, is already exfiltration.
- Never assume deny wins: precedence between allow and deny differs across
  agents. Read the target's semantics; do not carry them over.
- Configuration that parses is not configuration that means what you meant:
  a rule can validate and still grant unintended authority, which is why
  the smoke test probes both sides.

## References

- The target agent's current permission documentation — the operative
  source for syntax, semantics, and precedence. Read it fresh; it moves
  between versions.
