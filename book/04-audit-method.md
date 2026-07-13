# Professional Rust/Web3 audit method

Use this workflow on every capstone and real engagement. Scale the depth to scope, but do not skip the reasoning stages.

## 1. Intake and scope freeze

Record before review:

- repository and exact commit;
- directories/files/contracts included and excluded;
- deployment addresses and networks if relevant;
- compiler, target, SDK/runtime, feature flags and lockfile;
- upgrade model and privileged actors;
- documentation/specification version;
- known issues, previous audits and expected changes;
- external dependencies, oracles, token variants and trusted programs;
- test/build commands;
- audit dates, team and communication channel.

If the scope does not build, preserve the failure. Ask before modifying dependencies, generated files or toolchain. A private local patch may help exploration, but findings must refer to scoped behavior.

## 2. Build and baseline

Run the project’s documented commands first. Then add proportionate checks:

```bash
cargo test --workspace --all-features
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo fmt --all -- --check
cargo tree -e features
cargo audit
cargo deny check
```

Framework test commands belong here too. Record failures, ignored tests, warnings, network assumptions and nondeterminism.

Baseline questions:

- Do tests exercise production feature/target choices?
- Is overflow behavior correct for the deployed build?
- Are generated artifacts reproducible?
- Are examples/test utilities accidentally shipped?
- Does the deployed bytecode match reviewed source?

## 3. Architecture map

Do not begin with random line comments. Build a small model:

1. Components and contracts.
2. Public entrypoints.
3. Assets and accounting units.
4. Roles and keys.
5. Persistent state and ownership.
6. External calls/accounts/oracles/tokens.
7. Upgrade and emergency paths.
8. Cross-chain/off-chain actors.

For complex systems, draw value flow separately from control flow. An admin key may not hold tokens but can change the route that does.

## 4. Assets, actors and trust

Assets include more than funds:

- tokens, shares, collateral, rewards;
- authorization/signature capability;
- governance power;
- price and accounting integrity;
- user privacy;
- availability and exit rights;
- upgrade control;
- proofs, messages and replay state.

Role matrix:

| Role | Can call | Can change | Trust assumption | Failure impact |
| --- | --- | --- | --- | --- |
| user | deposit/withdraw | own position | untrusted input | own/all funds depending on bug |
| admin | configure/upgrade | global state | privileged but may be compromised | protocol-wide |
| oracle | price update | valuation | fresh/correct/bounded | bad debt/theft |
| callback | finalize | pending state | correct origin/result | partial state/double spend |

Do not downgrade a bug simply because an admin is required. Decide whether the action exceeds documented privilege, can result from compromise, or breaks user guarantees.

## 5. Invariants

Write invariants before searching for bugs.

Categories:

- conservation: assets in = assets out + accounted balance;
- authorization: only role X can perform transition Y;
- uniqueness: nonce/order/claim used at most once;
- solvency: claimable liabilities do not exceed controlled assets;
- monotonicity: counters/nonces/indexes never decrease unless specified;
- state machine: only allowed transitions occur;
- price/rounding: operations favor or bound the intended party;
- liveness: honest user can exit within documented conditions;
- cross-system: a message is accepted once on the correct domain.

Good invariant:

> After every successful mint or burn, `sum(user_shares) == total_shares`, excluding explicitly documented virtual/dead shares.

Weak statement:

> Share math should be correct.

## 6. Entrypoint and write/read maps

For every entrypoint record:

- caller/authentication;
- required roles/accounts;
- inputs and units;
- state read;
- state written;
- external calls/messages;
- errors and postconditions;
- emitted events;
- resource bound.

Make two reverse indexes:

- state variable → every writer;
- state variable → every security-sensitive reader.

This exposes initialization and upgrade paths that bypass normal checks.

## 7. Manual review passes

### Authority pass

Trace the exact identity checked and the exact authority exercised. Validate relationships, not just individual accounts.

### State-machine pass

List states and permitted transitions. Look for replays, skipped steps, double finalization, cancellation after payment, and stale pending states.

### Accounting pass

Annotate each value with unit and decimal. Recompute formulas. Check boundary values 0, 1, maximum, just below/above thresholds, first user, last user and repeated small operations.

### External-interaction pass

For every call/CPI/promise/message:

- target identity;
- authority forwarded;
- state before call;
- possible return/failure/reentry;
- state after call;
- retry/duplication;
- attacker control over callback or accounts.

### Resource/liveness pass

Bound loops, allocation, storage, gas/weight, TTL, message queues, callbacks and cleanup. Ask whether one malicious item blocks a batch.

### Upgrade/migration pass

Review initialization, reinitialization, storage layout, version flags, migration atomicity, rollback, privileged key and old-code compatibility.

### Diff pass

Review changed code plus callers, callees, types, tests, configs and assumptions. A one-line type change can invalidate distant arithmetic.

## 8. Candidate pipeline

Every suspicion starts as a candidate:

```text
ID:
Hypothesis:
Broken invariant:
Attacker:
Controlled input/account:
Reachable path:
Expected impact:
Needed proof:
Invalidating fact to check:
Status:
```

Statuses: open, proven, design question, informational, duplicate, invalid, accepted risk.

Do not assign severity to an unproven hypothesis. Proof first.

## 9. From candidate to proof

Preferred evidence order:

1. Existing test extended with the attack.
2. Minimal integration/unit exploit test.
3. Framework-local validator/test runtime.
4. Deterministic model when full runtime is unavailable.
5. Exact step-by-step trace when execution is impractical.

A good PoC:

- uses the scoped code;
- contains only necessary setup;
- identifies attacker/victim assets;
- asserts the broken invariant;
- fails on a correct fix;
- is deterministic;
- does not depend on undefined environmental magic.

## 10. False-positive checklist

Before reporting, ask:

- Is the code reachable in production features and target?
- Does the attacker control every required input/account/state?
- Does an earlier check dominate the vulnerable operation?
- Does the runtime roll back all relevant state?
- Is the behavior explicitly intended and documented?
- Is the affected asset actually controlled by the contract?
- Does another component enforce the missing property?
- Is the numeric example within valid ranges/decimals?
- Is the issue duplicate/rooted in another finding?
- Is impact possible without assuming compromised fully trusted authority—and if authority is involved, is it beyond its intended power?

## 11. Severity

Evaluate impact and likelihood separately.

Impact examples:

- Critical: broad direct loss/irreversible takeover under plausible conditions.
- High: substantial loss, permanent freeze, major integrity failure.
- Medium: limited loss, temporary freeze, meaningful constraint bypass.
- Low: narrow edge case, recoverable/low-value effect, defense-in-depth gap.
- Informational: quality/documentation/design improvement without demonstrated security impact.

Likelihood considers attacker access, required capital/timing, detectable prerequisites, user action, oracle/market conditions, and repeatability.

Do not use dollar value alone. State the maximum affected scope and assumptions.

## 12. Finding structure

### Title

Root cause + impact. Example: “Missing token-program validation allows forged deposit credit.”

### Summary

Two to four sentences: what check/logic is missing, what attacker controls, and what breaks.

### Affected code

Precise function/path and minimal relevant excerpt. Avoid dumping large files.

### Impact

Name the invariant, assets/users and maximum scope.

### Attack scenario

Numbered steps using realistic identities and units.

### Proof

Test/trace plus expected and actual results.

### Recommendation

Fix root cause, specify validation/formula/order, and add regression property.

### Severity rationale

Impact and likelihood with assumptions.

## 13. Fix verification

For each patch:

1. Pin the fix commit/diff.
2. Confirm it addresses the root cause.
3. Run the original PoC; it must no longer break the invariant.
4. Add/inspect a regression test.
5. Check bypasses and sibling paths.
6. Review new code for new issues.
7. Record status: resolved, partially resolved, acknowledged, unresolved, or cannot verify.

Never mark resolved only because vulnerable lines changed.

## 14. Audit completion checklist

- Scope and toolchain recorded.
- Build/tests and limitations recorded.
- Architecture, assets, roles, entrypoints and invariants complete.
- All public/privileged/external-call paths reviewed.
- Arithmetic units and rounding reviewed.
- Resource and upgrade paths reviewed.
- Candidates triaged with invalid reasons.
- Findings reproduced and peer-reviewed.
- Severity consistent.
- Report internally consistent and free of speculative language.
- Fixes verified against original proof.
- Residual risks and out-of-scope assumptions stated.

