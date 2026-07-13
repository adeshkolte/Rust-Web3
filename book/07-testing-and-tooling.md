# Security testing and tooling

Testing does not replace manual review. It turns a claim into executable evidence and searches larger input/state spaces.

## 1. The test ladder

Use the cheapest test that proves the property:

1. Unit test for pure function/state transition.
2. Integration test for components/accounts/calls.
3. Property test across generated inputs.
4. Stateful invariant test across operation sequences.
5. Fuzz target for parsers and complex input surfaces.
6. Differential test against a model/previous implementation.
7. Mutation test to check whether tests detect broken logic.
8. Deployment/runtime test when local semantics may differ.

## 2. Unit tests

Test behavior and boundaries, not private implementation trivia.

For arithmetic, always include:

- 0 and 1;
- max and max-1;
- exact divisor and remainder;
- threshold-1, threshold, threshold+1;
- first/last participant;
- repeated tiny operations vs one combined operation;
- different decimals/units;
- expected error with state unchanged.

Example:

```rust
#[test]
fn failed_debit_preserves_balance() {
    let mut balance = 5_u64;
    let result = debit(&mut balance, 6);
    assert!(result.is_err());
    assert_eq!(balance, 5);
}
```

## 3. Exploit tests

Name identities and assert attacker profit/victim loss or the exact invariant.

Weak:

```rust
assert!(result.is_ok());
```

Strong:

```rust
assert_eq!(vault.owner, attacker);
assert_eq!(victim_balance, 0);
assert_eq!(attacker_balance, stolen_amount);
```

Include a control case showing intended users still succeed after the fix.

## 4. Property testing

A property states what must hold for a class of inputs.

Examples:

- successful transfer conserves total balance;
- failed operation leaves state unchanged;
- minted shares are monotonic in deposit amount for the same state;
- quote and execution differ only within documented rounding;
- decode(encode(x)) = x for valid x;
- unauthorized caller never changes protected state;
- using a nonce twice never succeeds twice.

Property workflow:

1. State invariant in plain English.
2. Restrict generator only to valid domain assumptions.
3. Generate edge-heavy values, not uniform noise alone.
4. Make shrinking/reproduction deterministic.
5. Classify whether a failure is code, model or generator error.

## 5. Stateful invariant testing

Model operations such as deposit, donate, withdraw, borrow, repay, update price, pause and upgrade. Generate sequences, not isolated calls.

After every step check:

- conservation/solvency;
- share/asset relationship;
- authorization;
- nonce uniqueness;
- valid state transition;
- bounded rounding error;
- ability to exit under documented conditions.

Keep a simple reference model. Complex models can reproduce the same bug and falsely agree.

## 6. Fuzzing

High-value fuzz targets:

- parsers/deserializers;
- instruction/message dispatch;
- signature/canonicalization;
- arithmetic conversions;
- state-machine sequences;
- migration from old serialized state;
- unsafe safe-boundary APIs;
- cross-language ABI encodings.

Useful assertions:

- no panic/abort for accepted untrusted input unless specified;
- no UB under tools suited to native code;
- errors do not mutate state;
- round trip/canonical property;
- resource use stays under a bound for bounded input.

Preserve minimized crashing inputs as regression tests.

## 7. Differential testing

Compare:

- optimized math vs big-integer/reference math;
- Rust implementation vs specification model;
- old vs new version for unchanged behavior;
- quote vs execution;
- host encoder vs contract decoder;
- two supported platform backends.

Define expected differences. Blind equality can flag intentional rounding or migration changes.

## 8. Model checking and state machines

For small critical workflows, enumerate states and transitions. Even a spreadsheet/model can reveal missing edges.

Example withdrawal model:

| Current | Operation | Next | Required condition |
| --- | --- | --- | --- |
| None | request | Pending | owner auth, sufficient balance |
| Pending | finalize | Paid | trusted success, same ID |
| Pending | refund | Refunded | trusted failure/timeout |
| Paid | any finalize/refund | forbidden | terminal |
| Refunded | any finalize/refund | forbidden | terminal |

Generate every forbidden transition as a test.

## 9. Mutation testing

Mutations simulate bugs: remove checks, change comparison, replace checked math, delete match arm, alter return value. A good suite kills security-relevant mutants.

Use mutation testing to measure test sensitivity, not correctness. Equivalent/unreachable mutants need manual classification.

## 10. Rust tools and their limits

### Compiler and Clippy

Excellent for type/borrow errors and suspicious patterns. They do not understand protocol economics or correct authority.

### rustfmt

Formatting consistency. Never let a formatting diff bury audit changes.

### cargo-audit / cargo-deny

Dependency advisories and policy. They need reachability, deployment and feature analysis before becoming findings.

### cargo-expand

Inspect macro-expanded code. Expansion can be large; trace only relevant generated entrypoints/types/checks.

### cargo-fuzz

Coverage-guided fuzzing for native targets. Contract/Wasm behavior may need platform harnesses.

### Miri

Interpreter that detects many UB classes in Rust code/tests. It is not a proof and may not support all platform/FFI behavior.

### Sanitizers

Useful for native memory/thread issues. Target/toolchain support varies.

### cargo-mutants

Mutation test quality. Classify timeouts/equivalent mutants.

### Framework tools

Use platform-local test validators/sandboxes and documented reproducible build/verification flows. Pin their versions.

## 11. Test review checklist

- Do tests run production features and target?
- Are important tests ignored or conditional?
- Do failure tests assert state rollback?
- Do authorization tests use genuinely different identities/accounts?
- Do tests vary account ordering/substitution/duplication?
- Are decimals/rounding/boundaries covered?
- Are async failure, duplicate callback and timeout covered?
- Are upgrades tested from real old bytes?
- Are fuzz corpora retained?
- Can tests pass because the mock is more trusted/atomic than production?

## 12. Converting a finding into regression coverage

Each resolved finding should leave:

1. Minimal exploit regression test.
2. General invariant/property when useful.
3. Benign control test.
4. Boundary variant.
5. Comment explaining the security property, not a ticket-only reference.

## 13. Testing gate

Given five hypotheses, the learner must:

- invalidate one with a test;
- prove two with deterministic exploits;
- generalize one into a property;
- produce one stateful sequence;
- explain why the remaining hypothesis cannot yet be tested and what evidence is missing.

