# Platform audit playbooks

The Rust compiler protects memory and type rules inside each program. A platform defines the caller, state, storage, authentication, cross-program calls, rollback, resource limits and upgrade model. Audit the platform model first.

## 1. Universal platform worksheet

Fill this before platform-specific checks:

| Question | Answer |
| --- | --- |
| What is one atomic execution unit? | |
| Who supplies inputs/accounts/storage handles? | |
| How is the immediate caller represented? | |
| How is a signature/authorization proven? | |
| Who owns persistent state? | |
| How are external calls made? | |
| Can the callee reenter synchronously? | |
| What happens to state on returned error or panic? | |
| What happens if an async call fails later? | |
| What resource is metered: gas, compute, weight, storage, TTL? | |
| How are code and state upgraded/migrated? | |
| How is reviewed source tied to deployed bytes? | |

Never import an answer from another chain because both use Rust/Wasm.

# Solana

## 2. Execution model

A Solana instruction names a program and supplies account metadata/data. Programs are generally stateless code; mutable state lives in accounts. An instruction can invoke another program through CPI. A transaction is atomic, but compute and account constraints still matter.

Native Rust exposes accounts directly. Anchor generates validation from account constraints and deserializes typed accounts. The handler must still validate business relationships not expressed by constraints.

## 3. Account matrix

For every instruction build:

| Account | Expected key/derivation | Owner | Signer | Writable | Type/init | Relationship |
| --- | --- | --- | --- | --- | --- | --- |

Check:

- account is owned by the program expected to define its data;
- exact signer represents the intended authority;
- writable aliases cannot be supplied for two logically distinct roles;
- executable program accounts are the intended programs;
- sysvars come from known addresses or typed safe access;
- mint, token account, owner/authority and token-program relationships match;
- account is initialized once and cannot be revived/reused incorrectly;
- close recipient and lamport movement are intended;
- realloc/space changes preserve data and rent assumptions.

## 4. PDA review

PDAs derive addresses from seeds plus a program ID. A PDA is not secure merely because seeds exist.

Review:

- each security domain includes all required values, such as vault + mint + user;
- seed component boundaries cannot be confused by concatenation in custom derivation schemes;
- the validated address uses the expected program ID;
- the bump policy matches creation/signing and is canonical when uniqueness assumes it;
- seed length/count limits cannot cause unexpected failure;
- signer seeds at CPI exactly match the authorized PDA;
- one role’s PDA cannot be reused as another role through shared prefixes/tags.

## 5. CPI review

Treat CPI as an external trust boundary.

- Validate the target program when behavior matters.
- Do not pass PDA signer power to an arbitrary program.
- Validate every account relationship expected by the callee and by your postconditions.
- Re-read/reload account state when the framework/runtime pattern requires it after CPI.
- Check return data provenance and format.
- Consider nested invocation and callback-like control flow.
- Avoid remaining-account logic that accepts arbitrary ordering/types without a schema.

## 6. Solana bug hunt

- missing signer, owner, address or executable check;
- account substitution/type confusion;
- missing `has_one`/relationship validation;
- arbitrary CPI target;
- insecure PDA seeds/signer seeds;
- duplicate mutable accounts;
- reinitialization and close/revival mistakes;
- SPL Token vs Token-2022 extension assumptions;
- decimals/mint mismatch;
- stale oracle/confidence/status/slot;
- unchecked remaining accounts;
- compute exhaustion and oversized account lists;
- precision, overflow and rounding;
- upgrade authority/deployment mismatch.

## 7. Solana mini-audit protocol

1. Trace one instruction end to end.
2. Replace each supplied account with an attacker-controlled account and record which check stops it.
3. Replace each trusted program with a fake program.
4. Duplicate accounts across roles.
5. Vary mint, token program, owner, decimals and authority independently.
6. Run arithmetic boundary values and repeated operations.
7. Record post-CPI state assumptions.

# NEAR

## 8. Execution model

NEAR contracts compile to Wasm and live at accounts. A function call has context such as signer, predecessor and current account. Cross-contract calls are promises/receipts processed asynchronously; the originating call’s state can commit before the remote result is known. A callback handles results in a later receipt.

## 9. Identity

- `signer_account_id`: original transaction signer.
- `predecessor_account_id`: immediate caller.
- `current_account_id`: contract being executed.

Use predecessor for immediate-caller authorization unless the design deliberately authorizes the original signer across calls. Using signer can create confused-deputy paths through another contract.

Private callbacks should be callable only by the current contract and should validate promise results/counts.

## 10. Deposits and storage

Review:

- exact one-yocto patterns or other attached-deposit requirements are enforced where intended;
- payable/nonpayable methods match behavior;
- storage growth is measured and charged to the correct account;
- refunds use checked values and safe recipients;
- deletion releases/refunds storage consistently;
- failed registration/deposit cannot strand value;
- collections have unique storage prefixes;
- serialization/migration preserves existing state.

## 11. Promise/state review

For every promise chain record:

1. State before scheduling.
2. Value/gas attached.
3. Remote target and method.
4. Callback and who can call it.
5. Success state.
6. Failure compensation/refund.
7. Duplicate/stale callback protection.
8. What happens if callback lacks gas or panics.

Use explicit pending records and idempotent finalization when value crosses an async boundary.

## 12. NEAR bug hunt

- signer/predecessor confusion;
- public callback or unverified promise result;
- state marked complete before remote success;
- missing refund/compensation;
- attached-deposit/storage-accounting bugs;
- unbounded persistent collection iteration;
- cross-contract target or token substitution;
- gas griefing and callback starvation;
- promise return/chain mistakes;
- integer precision/overflow;
- state migration/reinitialization;
- access-key and upgrade authority assumptions.

# Stellar/Soroban

## 13. Execution model

Soroban contracts are Rust programs compiled to Wasm and executed through a host environment. Contract code commonly uses `#![no_std]` and host-managed values/collections. Resource budgets, authorization and ledger-entry lifetime are part of correctness.

## 14. Authorization

An address argument is data until authorization is required.

Review:

- `require_auth` is invoked on the exact principal whose authority is consumed;
- `require_auth_for_args` arguments bind all security-relevant action data when used;
- nested contract authorization trees match the actual call chain;
- delegated authorization cannot approve a broader action;
- admin initialization/rotation requires current authority and prevents reinit;
- contract-as-address authorization is understood for cross-contract flows.

## 15. Storage and TTL

Soroban storage types have different semantics. Audit the exact SDK/protocol version, then review:

- instance storage for contract-wide configuration;
- persistent storage for durable per-key state;
- temporary storage for deliberately expiring state;
- TTL extension thresholds and maximums;
- what safety/liveness property fails if an entry expires;
- whether anyone can force expensive extension or unbounded storage;
- migration/version keys and initialization.

Expiry is not just cleanup. If replay nonces or debt records expire unexpectedly, a security invariant may disappear.

## 16. Soroban resource and call review

- bound host `Vec`, `Map`, storage scans and event data;
- validate contract/token addresses and asset identities;
- inspect cross-contract failure and authorization propagation;
- use integer/fixed-point arithmetic with explicit rounding;
- consider ledger sequence/timestamp assumptions;
- validate token interface behavior and balance deltas where needed;
- review upgrade/admin and Wasm hash controls.

## 17. Soroban bug hunt

- missing/wrong address authorization;
- auth args omit recipient/amount/nonce/domain;
- replay state expires too soon;
- persistent data unintentionally temporary;
- resource exhaustion through collections/auth trees;
- token/contract substitution;
- precision and decimal mismatch;
- initialization or admin takeover;
- cross-contract partial workflow;
- stale ledger/time boundary.

# Substrate/FRAME and Polkadot SDK

## 18. Scope distinction

FRAME pallets are Rust modules compiled into a blockchain runtime. This is different from auditing a smart contract deployed to a contract VM. Current Polkadot Hub options can include EVM and PVM paths; audit the actual execution backend, not the ecosystem name.

## 19. FRAME model

Pallets expose dispatchables, use origins for caller authority, store typed state, charge weights, run hooks, emit events and participate in runtime upgrades. The runtime is consensus-critical.

Review:

- origin checks: signed, root, collective, custom origin, ensure-none;
- storage map key/hashers and bounded values;
- reserve/hold/lock/transfer semantics of currencies/assets;
- transactional storage boundaries and error paths;
- weight matches worst-case work and proof size;
- hooks (`on_initialize`, `on_finalize`, idle) are bounded;
- unsigned transaction validation, replay/longevity/priority and source;
- off-chain worker submissions and trust;
- runtime APIs and inherent data;
- migrations, storage version and try-runtime checks;
- benchmarking coverage;
- XCM origin/location, asset identity, barrier/filter and fee execution.

## 20. FRAME invariants

- aggregate issuance equals account/reserve state under documented exceptions;
- each dispatchable changes only state authorized by its origin;
- failed dispatch does not leave forbidden partial writes;
- weight upper-bounds attacker-controlled work;
- migration maps every old valid state into a new valid state once;
- XCM message accepts only intended origin/location/asset and cannot replay.

## 21. FRAME bug hunt

- permissive origin or origin conversion;
- unsigned validation missing unique `provides`/replay binding;
- undercharged weight/unbounded vector;
- partial storage mutation on error;
- unsafe arithmetic and existential-deposit edge cases;
- incorrect reserve/hold accounting;
- migration default/data loss/double run;
- XCM asset/location confusion;
- privileged call filters/bypass;
- randomness and block-author influence.

# CosmWasm

## 22. Execution model

CosmWasm contracts are Rust compiled to Wasm. Common entrypoints include instantiate, execute, query, migrate, reply and IBC callbacks. Contracts return messages or submessages for the chain to execute. The exact atomicity and reply behavior must be traced through the message model.

## 23. Core review

- `info.sender` is the immediate caller; validate intended role.
- sent funds denom/amount/count match the endpoint’s expectation.
- contract addresses/denoms/channels are canonical and configured.
- storage keys and indexes stay consistent.
- execute and query schemas preserve units and variants.
- messages vs submessages are chosen intentionally.
- reply IDs are unique and reply data/result is matched to pending state.
- migration verifies contract name/version and authorization.
- queries do not become stale authorization proofs.
- loops and returned message lists are bounded.

## 24. IBC review

Record channel/order/version, packet encoding, timeout, acknowledgement and state transitions.

- authenticate expected channel/connection/counterparty as available to the contract model;
- bind replay/sequence state;
- handle success, error acknowledgement and timeout exactly once;
- avoid mint/release before the matching acknowledgement model permits it;
- handle channel close/upgrade/liveness;
- normalize remote asset/domain identity;
- keep refunds and escrow solvent.

## 25. CosmWasm bug hunt

- sender/admin confusion;
- unexpected/multiple funds denoms;
- reply-ID collision or forged pending association;
- state changed before submessage success with wrong reply policy;
- stale query/price;
- unbounded vector/batch;
- migration/reinitialization;
- IBC acknowledgement/timeout double processing;
- denom/channel confusion;
- rounding and share inflation.

# Arbitrum Stylus

## 26. Scope distinction

Stylus lets programs written in Rust and other languages compile to Wasm and interoperate with the EVM. Rust memory safety does not remove EVM-level authorization, storage, token, external-call or economic bugs.

## 27. Review focus

- ABI selectors and encoding match intended external interface;
- storage layout survives upgrades and language boundaries;
- caller/value semantics are understood;
- external EVM calls validate target and return data;
- reentrancy is considered across Rust↔EVM calls;
- state updates and guards follow the actual call model;
- ERC token quirks and return values are handled;
- `delegatecall`-like or proxy behavior is reviewed where used;
- gas/memory costs and large Wasm operations are bounded;
- Rust panics/errors map to expected EVM revert behavior;
- unsafe/FFI host bindings uphold their contracts.

## 28. Stylus attack exercise

Take a Rust vault that calls an ERC-777-like external token before reducing user credit. Model a callback into `withdraw`. Then:

1. Prove whether reentry is possible in the exact SDK/runtime version.
2. If possible, write the double-withdraw trace.
3. Move effects before interactions or add a correct guard.
4. Test the proxy/storage layout after the fix.

# MultiversX

## 29. Execution model

MultiversX contracts use Rust framework macros/types and compile to Wasm. Endpoints, storage mappers, roles, token identifiers/nonces, async calls and callbacks define the security surface.

## 30. Review focus

- endpoint caller/owner/role checks;
- EGLD vs ESDT transfer parsing and expected token/nonce/count;
- storage mapper keys, defaults and iteration bounds;
- async call state, callback origin/result, refunds and gas;
- token issue/local roles and privileged configuration;
- shard/cross-shard timing assumptions;
- upgrade/init and storage compatibility;
- managed type conversions and arithmetic;
- randomness/block metadata assumptions;
- payable annotations match accepted assets.

# Cairo/Starknet cross-language module

## 31. Why it is included

The original syllabus names a Cairo audit. Cairo is not Rust, so this module teaches transfer of audit method without pretending language equivalence.

## 32. Review focus

- caller/account authorization and signature validation;
- field elements vs bounded integers and explicit conversions;
- storage addressing/components and upgrade layout;
- interface/dispatcher and external call targets;
- nonce, replay and domain separation;
- L1/L2 message sender, payload and consumption;
- reentrancy and state ordering;
- sequencer timestamp/block assumptions;
- token standards and hooks;
- class hash/upgrade authority;
- panic/revert and resource behavior.

Read generated component/trait code where it creates entrypoints or storage behavior. Test with the target Cairo/Starknet toolchain.

# Halo2 and Rust ZK systems

## 33. Scope distinction

Halo2 is a Rust framework for zero-knowledge circuits and proving systems. The central question is not “can Rust access invalid memory?” It is “do the constraints prove exactly the claimed statement?”

## 34. Circuit audit workflow

1. Write the mathematical statement in plain language.
2. List public inputs, private witnesses and commitments.
3. Map each statement relation to constraints.
4. Search for unconstrained witness cells.
5. Check copy/equality constraints connect the intended cells.
6. Check range, boolean and non-zero constraints.
7. Review selector/gate enable conditions.
8. Test boundary and malicious witnesses.
9. Review transcript, domain separation, parameter and key handling.
10. Review host Rust code that parses inputs and decides what to verify.

## 35. Common ZK bugs

- missing constraint or selector;
- witness used in output but not constrained;
- range check omitted;
- field equality confused with integer equality;
- incorrect public-input ordering;
- copy constraint missing;
- zero denominator/inverse not constrained;
- lookup table incomplete or mis-enabled;
- padding/length ambiguity;
- transcript/domain mismatch;
- verifying wrong key/circuit/version;
- host/circuit serialization disagreement.

# Platform comparison gate

The learner passes when they can take a security property and express the platform-specific proof:

| Property | Solana | NEAR | Soroban | FRAME | CosmWasm |
| --- | --- | --- | --- | --- | --- |
| Immediate caller | signer/account constraints | predecessor | authorized `Address` | dispatch origin | `info.sender` |
| External success | CPI return/post-state | later promise callback | host contract-call result/auth | dispatch/XCM semantics | message/submessage + optional reply |
| Resource bound | compute/accounts/data | gas/storage | budget/TTL/storage | weight/proof size | gas/storage/message count |
| State identity | account key/owner/PDA | contract account/storage | storage key/type | pallet storage key | contract storage key |

This table is a starting map, not a substitute for the scoped runtime documentation.

