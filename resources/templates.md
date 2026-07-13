---
title: Audit templates
description: Reusable templates for threat models, candidates, findings, reports and fix verification.
---

# Audit templates

Use these artifacts throughout the course. Keep candidate IDs stable even when a candidate becomes invalid or is promoted to a finding.

| Template | Use it for |
| --- | --- |
| [Threat model](../templates/threat-model.md) | Assets, actors, invariants, transitions and trusted dependencies |
| [Candidate](../templates/candidate.md) | A hypothesis that still needs reachability and impact proof |
| [Finding](../templates/finding.md) | Root cause, scenario, impact, evidence, severity and remediation |
| [Audit report](../templates/audit-report.md) | Scope, methodology, executive summary and final findings |
| [Fix verification](../templates/fix-verification.md) | Patch review, regression evidence and residual risk |
| [Platform entrypoint checklist](../templates/platform-entrypoint-checklist.md) | Caller, identity, state, external calls, arithmetic and liveness |

## Recommended audit notebook

```text
audit-name/
  scope.md
  build.md
  architecture.md
  assets-and-roles.md
  invariants.md
  entrypoints.md
  questions.md
  candidates.md
  test-log.md
  findings/
  fix-review.md
```

The [`portfolio/`](../portfolio/README.md) guide defines the final evidence expected from each capstone.
