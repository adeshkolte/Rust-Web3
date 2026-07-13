---
title: Runnable audit labs
description: Thirty-two vulnerable and fixed Rust models for exploit and regression practice.
---

# Runnable audit labs

The 32 dependency-free labs model security properties without pretending to be full blockchain runtimes. Review the implementation before reading its `#[cfg(test)]` section.

## Lab collections

| Collection | Labs | Primary security focus | Source |
| --- | ---: | --- | --- |
| Arithmetic | 01–08 | boundaries, rounding, shares, fees and decimal normalization | [`arithmetic.rs`](https://github.com/adeshkolte/Rust-Web3/blob/main/crates/audit-labs/src/arithmetic.rs) |
| Authorization | 09–14 | roles, replay, domains, supplied identities and integrations | [`authorization.rs`](https://github.com/adeshkolte/Rust-Web3/blob/main/crates/audit-labs/src/authorization.rs) |
| State machines | 15–20 | asynchronous state, exactly-once behavior, reentrancy and migration | [`state_machines.rs`](https://github.com/adeshkolte/Rust-Web3/blob/main/crates/audit-labs/src/state_machines.rs) |
| Platform models | 21–28 | Solana accounts and CPI, NEAR callbacks, Soroban auth and expiry | [`platform_models.rs`](https://github.com/adeshkolte/Rust-Web3/blob/main/crates/audit-labs/src/platform_models.rs) |
| Resources & serialization | 29–32 | parsing, canonical encoding, bounds and resource denial of service | [`resource_and_serialization.rs`](https://github.com/adeshkolte/Rust-Web3/blob/main/crates/audit-labs/src/resource_and_serialization.rs) |

## Exploit/fix workflow

1. Write the invariant before reading the implementation.
2. Review production code without opening the test module.
3. Record candidates and at least one invalidating condition for each.
4. Write the smallest deterministic exploit test.
5. Confirm it fails for the intended reason.
6. Apply the smallest root-cause fix.
7. Run the exploit against the fix and add a benign regression test.
8. Write the finding with [`templates/finding.md`](../templates/finding.md).

## Run the labs

```bash
cargo test -p audit-labs
```

List individual test names:

```bash
cargo test -p audit-labs -- --list
```

Continue with the [twelve timed mini-audits](../portfolio/MINI-AUDITS.md) after you can reproduce the relevant lab family without a walkthrough.
