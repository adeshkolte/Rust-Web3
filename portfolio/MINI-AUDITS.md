# Twelve mini-audits

Do these before capstones. For each, use the candidate and finding templates. Do not read the corresponding `#[cfg(test)]` block until your own review is complete.

## 1. Payment arithmetic

Scope: `arithmetic.rs`, labs 01–03.  
Time: 60 minutes.  
Deliver: arithmetic boundary table, two candidates, one exploit test.

## 2. Tokenized vault

Scope: `arithmetic.rs`, `Vault` and labs 04–07.  
Time: 120 minutes.  
Deliver: asset/share invariant, attacker profit calculation, rounding policy.

## 3. Admin and permits

Scope: `authorization.rs`, `AdminState`, `Permit`, `PermitBook`.  
Time: 90 minutes.  
Deliver: role matrix, replay/domain tests, severity rationale.

## 4. Supplied accounts and integrations

Scope: `authorization.rs`, `DataAccount`, `Target`, approval functions.  
Time: 90 minutes.  
Deliver: substitution matrix, one invalid candidate, two fixes.

## 5. Withdrawal state machine

Scope: `state_machines.rs`, `WithdrawalBook`, `AsyncLedger`.  
Time: 120 minutes.  
Deliver: transition table, failure-path trace, exactly-once property.

## 6. Reentrancy, initialization and migration

Scope: remaining `state_machines.rs`.  
Time: 120 minutes.  
Deliver: reentry trace, initialization invariant, versioned migration test.

## 7. Solana account model

Scope: `platform_models.rs`, Solana account and token models.  
Time: 90 minutes.  
Deliver: account matrix, forged-account PoC, token relationship fix.

## 8. Solana PDA/CPI model

Scope: seed and program functions in `platform_models.rs`.  
Time: 90 minutes.  
Deliver: collision case, signer-power diagram, target validation.

## 9. NEAR identity and callbacks

Scope: NEAR functions in `platform_models.rs` plus `AsyncLedger`.  
Time: 120 minutes.  
Deliver: signer/predecessor call chain, callback proof, compensation state.

## 10. Soroban auth and expiry

Scope: Soroban auth model and `ExpiringNonceBook`.  
Time: 90 minutes.  
Deliver: authorization tree, TTL dependency diagram, replay test.

## 11. CosmWasm reply lifecycle

Scope: `ReplyBook` plus withdrawal state-machine functions.  
Time: 90 minutes.  
Deliver: submessage/reply mapping, reorder/replay tests, terminal states.

## 12. Parser and resource boundary

Scope: `resource_and_serialization.rs`, labs 29–31.  
Time: 120 minutes.  
Deliver: fuzz properties, canonical codec tests, DoS reachability calculation.

## Mini-audit scoring

Ten points each:

- 2 threat/invariant accuracy;
- 2 code-path coverage;
- 2 exploit/reproduction;
- 1 invalid-candidate control;
- 1 root-cause fix;
- 1 severity restraint;
- 1 clear writing.

Pass: 90/120 total and no repeated miss of the same high-risk family.

