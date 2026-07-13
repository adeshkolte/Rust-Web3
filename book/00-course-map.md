# Course map

## Final outcome

At the end, the learner can take a pinned Rust/Web3 repository, build a threat model, review it manually, write adversarial tests, assess findings, and deliver a professional report with reproducible evidence.

## Five phases

| Phase | Weeks | Result |
| --- | ---: | --- |
| 0. Orientation | 0 | Working environment, diagnostic, personal study plan |
| 1. Original bootcamp core | 1–3 | Rust language foundations plus first NEAR, Solana, Soroban, and Cairo reviews |
| 2. Secure Rust engineering | 4–8 | Advanced type/system reasoning, testing, unsafe and supply-chain review |
| 3. Web3 execution models | 9–14 | Platform-specific trust boundaries and exploit patterns |
| 4. Professional auditing | 15–20 | Full audit workflow, economic bugs, fuzzing, report quality |
| 5. Capstones | 21–24 | Four independent reviews and a portfolio |

## The 24-week sequence

Each week has four parts: learn, predict, break, report. A week is complete only after its gate passes.

### Week 0 — Setup and diagnostic

Learn:

- Rust toolchain, Cargo, rust-analyzer, formatting, Clippy, tests, documentation.
- Git, commits, pinned scope, lockfiles, reproducible notes.
- How this course separates language bugs, framework bugs, runtime bugs, and business-logic bugs.

Build:

- A local workspace.
- An audit notebook with `scope.md`, `questions.md`, `attack-surface.md`, and `findings/`.

Gate:

- Run a test, intentionally trigger a compiler error, explain the error in plain English, and fix it.
- Score the diagnostic honestly; the score changes pacing, not eligibility.

### Week 1 — Types, mutability, scope, ownership, borrowing

Learn:

- Scalars, tuples, arrays, slices, strings, references, casts, integer boundaries.
- `let`, `mut`, shadowing, statements, expressions, functions, blocks and scope.
- stack/heap as a working model; moves, `Copy`, `Clone`, references, mutable references.
- aliasing rule: many readers or one writer; non-lexical lifetimes; why dangling references are rejected.

Security lens:

- overflow/underflow, truncation, signedness, rounding, unit mismatch, stale aliases, unexpected clones, secret copies.

Build:

- Implement checked token arithmetic and a borrow-safe ledger.
- Complete exercise families 01–12.

Gate:

- Trace 20 move/borrow snippets with at least 18 correct before compiling.
- Find all five arithmetic bugs in the Week 1 mini-lab.

### Week 2 — Structs, traits, generics; first NEAR audit

Learn:

- structs, tuple structs, methods, associated functions, visibility, modules.
- traits, trait bounds, blanket implementations, associated types, generic types.
- invariants: what must remain true for every public method.
- NEAR account model, predecessor vs signer, attached deposits, storage, promises and callbacks.

Security lens:

- invalid states represented by public fields; over-generic trust; unsafe default implementations; cross-contract asynchronous state.

Build:

- A typestate withdrawal model.
- A simplified NEAR escrow review with an exploit test.
- Complete exercise families 13–24.

Gate:

- Write an invariant table and two findings for the NEAR mini-audit.
- Each finding must include a passing exploit test or a precise state trace.

### Week 3 — Enums, patterns, errors, Option; Solana, Soroban, Cairo

Learn:

- enums, exhaustive `match`, destructuring, guards, `if let`, `let else`.
- `Option`, `Result`, `?`, custom error types, panic boundaries, recovery vs abort.
- Solana account model, signer/owner/writable checks, PDA derivation, CPI trust.
- Soroban authorization, storage classes, TTL/resource limits, cross-contract calls.
- Cairo’s field-oriented model and Starknet account/contract differences.

Security lens:

- swallowed errors, fail-open defaults, panic DoS, impossible variants that become reachable, unchecked accounts, missing authorization.

Build:

- Three mini-audits and one cross-language Cairo review.
- Complete exercise families 25–32.

Gate:

- Identify every seeded high-severity bug in one randomly chosen mini-audit.
- Explain why the Cairo audit is not a Rust audit.

### Week 4 — Collections, iterators, closures and complexity

Learn:

- `Vec`, `VecDeque`, `HashMap`, `BTreeMap`, sets, entries, iterators, closures.
- allocation, capacity, algorithmic complexity, deterministic vs nondeterministic order.

Security lens:

- unbounded storage/gas, duplicate entries, order-dependent consensus, quadratic work, iterator invalid assumptions.

Gate:

- Prove a loop bound and turn one O(n²) path into a bounded or amortized design.

### Week 5 — Lifetimes, smart pointers and interior mutability

Learn:

- explicit lifetime relationships, elision, `'static` myths.
- `Box`, `Rc`, `Arc`, `Cell`, `RefCell`, `Mutex`, `RwLock`, `Weak`, `Pin` at a practical level.

Security lens:

- runtime borrow panics, reference cycles, lock poisoning, deadlocks, holding guards across external work.

Gate:

- Review a graph service and find the memory leak plus one runtime panic path.

### Week 6 — Modules, macros, serialization and API boundaries

Learn:

- crates, features, visibility, re-exports, declarative/procedural macro reading.
- Serde/Borsh/SCALE concepts, canonical encodings, discriminants, versioning.

Security lens:

- feature-dependent security, hidden generated checks, type confusion, ambiguous encodings, upgrade incompatibility.

Gate:

- Expand or inspect one macro-generated API and produce its real callable surface.

### Week 7 — Unsafe Rust, FFI, memory layout

Learn:

- the five unsafe superpowers, raw pointers, `unsafe fn`, invariants, `repr`, unions, FFI, `MaybeUninit`.
- soundness: safe callers must not be able to trigger undefined behavior.

Security lens:

- aliasing violations, invalid values, use-after-free, double free, out-of-bounds, unwinding across FFI.

Gate:

- For every unsafe block in a small crate, write a safety contract and test the safe boundary.

### Week 8 — Async, concurrency and supply chain

Learn:

- futures, async state machines, cancellation, `Send`/`Sync`, tasks, channels.
- dependency graph, build scripts, proc macros, features, advisories, reproducible builds.

Security lens:

- cancellation after partial state, races, deadlocks, blocking executors, compromised build path.

Gate:

- Threat-model a dependency update and a cancel-unsafe workflow.

### Week 9 — Blockchain security model

Learn:

- state transition systems, transactions, atomicity, asynchronous calls, finality.
- authorization vs authentication, capabilities, custody, upgrade keys, oracle trust.

Gate:

- Produce a system map, asset list, roles matrix, state machine and top ten abuse cases from a new specification.

### Week 10 — Solana deep dive

Learn:

- native Rust and Anchor boundary; accounts, ownership, signers, mutability, rent/space, PDAs, CPIs, sysvars, token programs.

Gate:

- Complete a timed review of a vault with account substitution, seed, CPI and arithmetic bugs.

### Week 11 — NEAR deep dive

Learn:

- Wasm runtime, account IDs, access keys, predecessor/signer/current account, storage staking, deposits, promises, callbacks, gas.

Gate:

- Find an async partial-state bug, a refund bug and a storage-accounting bug.

### Week 12 — Soroban/Stellar deep dive

Learn:

- `no_std`, host types, authorization trees, contract and persistent/temporary/instance storage, TTL, budgets, token interface.

Gate:

- Review a tokenized vault for missing auth, TTL liveness and precision loss.

### Week 13 — Substrate/FRAME and CosmWasm

Learn:

- FRAME origins, dispatchables, storage, weights, hooks, migrations, unsigned validation, XCM trust.
- CosmWasm entrypoints, messages/submessages, replies, queries, IBC, storage and migration.

Gate:

- Write one runtime invariant and one cross-chain invariant; break each with a test/model.

### Week 14 — Stylus, MultiversX, Cairo and Halo2 boundaries

Learn:

- Stylus Rust/Wasm plus EVM calls and reentrancy boundary.
- MultiversX endpoints, storage mappers, roles, async calls and callbacks.
- Cairo contract review differences.
- Halo2 circuits: constraints, witnesses, public inputs, range/copy constraints, underconstraint.

Gate:

- Classify 30 snippets by the correct execution model and security checklist with 90% accuracy.

### Week 15 — Audit intake and architecture

Learn:

- scope freeze, commit pin, excluded code, deployment assumptions, build, tests, docs/questions, change log.
- architecture map, assets, actors, entrypoints, trusted dependencies, privileged paths.

Gate:

- Produce a complete pre-audit pack in 90 minutes.

### Week 16 — Manual review and invariant-led analysis

Learn:

- line-by-line vs flow-by-flow review, write/read maps, privilege matrix, state-machine review, diff review.

Gate:

- Review the same module using two passes and show what the second pass found.

### Week 17 — Arithmetic and DeFi economics

Learn:

- fixed point, decimal normalization, order of operations, rounding direction, shares, first depositor, fees, interest, liquidation, oracle freshness and manipulation.

Gate:

- Derive invariants for a vault and lending market, then falsify a vulnerable version.

### Week 18 — Adversarial testing

Learn:

- unit, integration, property, fuzz, invariant, differential, model and mutation testing.

Gate:

- Convert five manual hypotheses into executable properties; at least two must discover seeded bugs.

### Week 19 — Exploitability, severity and false positives

Learn:

- prerequisites, attacker control, reachability, blast radius, likelihood, environmental constraints, intended behavior.

Gate:

- Triage 20 candidates: real, invalid, informational, duplicate, design question. Defend each classification.

### Week 20 — Reporting, fixes and verification

Learn:

- title, summary, impact, scenario, proof, recommendation, severity; fix review; regression tests; residual risk.

Gate:

- Rewrite five weak findings to professional standard and verify three patches.

### Week 21 — Capstone A: Solana

Deliver threat model, notes, exploit tests, report and fix verification.

### Week 22 — Capstone B: NEAR or Soroban

Use the platform you found harder. No answer guide before submission.

### Week 23 — Capstone C: FRAME/CosmWasm or Stylus

Include one cross-contract or cross-chain trust analysis.

### Week 24 — Capstone D: unseen repository and portfolio defense

Time-boxed audit, live explanation of two findings, false-positive defense, and remediation review.

## Assessment model

| Component | Weight | Pass rule |
| --- | ---: | --- |
| Language prediction and code reading | 15% | 80% |
| Micro-exercises | 10% | 85% sampled; never based on raw completion count |
| Exploit labs | 20% | 80%; all critical labs attempted |
| Platform mini-audits | 20% | 75%; no seeded critical missed twice |
| Capstones | 25% | 80%; each at least 70% |
| Reports and oral defense | 10% | 80% |

Overall pass: 80% plus every mandatory gate. Scores do not override a missed critical gate.

## Finding rubric (100 points)

| Dimension | Points | Full-credit evidence |
| --- | ---: | --- |
| Correctness | 25 | Root cause is exact; no false assumptions |
| Reachability | 15 | Public path and attacker controls are proven |
| Impact | 15 | Concrete broken invariant and affected assets/users |
| Reproduction | 15 | Minimal deterministic PoC or exact trace |
| Recommendation | 10 | Fixes the root cause without new failure mode |
| Severity | 10 | Likelihood and impact justified separately |
| Communication | 10 | Clear title, locations, steps, units, no noise |

## Study tracks

### Foundation track

Use if Rust is new. Do all lessons and 40 micro-exercises per study day. Expected time: 24–32 weeks.

### Experienced programmer track

Use if comfortable with C++, Go, Solidity or systems programming. Take the diagnostic; compress only modules scoring at least 90%. Expected time: 16–24 weeks.

### Experienced security auditor track

For auditors who already know threat modeling and reporting. Keep the Rust prediction gates and all platform mini-audits; skip only general security material you can demonstrate. Expected time: 12–18 weeks.

## Non-negotiable habits

1. Predict before running.
2. Write the invariant before the test.
3. Reproduce before reporting.
4. Read the code at the pinned commit.
5. Treat every macro, dependency, account, callback and privileged key as a trust boundary until proven otherwise.
6. Record why a candidate is invalid; this trains false-positive control.
7. Re-audit fixes. A closed ticket is not evidence of a correct fix.

