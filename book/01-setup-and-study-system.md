# Setup and study system

## 1. Install a known toolchain

Install Rust with rustup from <https://rustup.rs/>. Then run:

```bash
rustup toolchain install 1.97.0 --component clippy,rustfmt
rustup override set 1.97.0
rustc --version
cargo --version
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all -- --check
```

The course pins 1.97.0 so examples do not change underneath you. A real audit must use the toolchain selected by that repository and its deployment process. Never upgrade an audit target just to make it build without recording the change.

Recommended editor setup:

- VS Code or another editor with rust-analyzer.
- Show inlay type hints, but turn them off during prediction drills.
- Enable format on save for your own work. Do not format the client’s whole repository during an audit.
- Keep Git diffs visible so accidental scope changes are obvious.

Optional tools, installed only when a lab asks for them:

```bash
cargo install cargo-audit
cargo install cargo-deny
cargo install cargo-expand
cargo install cargo-nextest
cargo install cargo-mutants
cargo install cargo-fuzz
```

Do not treat clean tool output as proof of security. Tools are coverage multipliers; the auditor owns the reasoning.

## 2. Use the right daily loop

A normal 150-minute session:

| Time | Work |
| ---: | --- |
| 10 min | Recall yesterday’s ideas without notes |
| 25 min | Read one small lesson |
| 25 min | Predict code outcomes before compiling |
| 45 min | Implement or exploit one lab |
| 25 min | Review code with a security checklist |
| 15 min | Write one finding or invalidate one candidate |
| 5 min | Add mistakes to the error log |

For a full-time day, do two such blocks and one 90-minute mini-audit. Take a real break between blocks.

## 3. Study hacks that actually transfer to audits

### The compiler prediction loop

Before running code, write one of:

- compiles and returns ___;
- compile error because ___ is moved/borrowed/lifetime-invalid;
- panics at ___;
- produces a security failure because invariant ___ breaks.

Then run it. If wrong, record the smallest corrected rule. This turns compiler errors into memory.

### The three-column trace

For ownership problems, draw:

| Line | Owner and live references | What changes |
| --- | --- | --- |
| `let s = String::from("x")` | `s` owns allocation | value created |
| `let t = s` | `t` owns allocation; `s` unusable | move |
| `let r = &t` | `t` owns; `r` reads | shared borrow |

Do not say “Rust does not allow it.” Say which owner/reference rule would be violated.

### The invariant card

For every contract or module, fill five lines:

1. Assets: what can be lost, frozen, forged or mispriced?
2. Actors: who is untrusted, privileged, external or automated?
3. State: what facts must always be true?
4. Transitions: which calls can change those facts?
5. Dependencies: which accounts, callbacks, oracles, tokens and runtimes are trusted?

Keep this card beside the code. Every finding should name the broken line.

### Exploit/fix twins

For each bug:

1. Write the smallest exploit test.
2. Make sure it fails for the intended reason, not setup noise.
3. Apply the smallest correct fix.
4. Run the exploit against the fix.
5. Add a benign test so the fix does not destroy valid behavior.

### The false-positive diary

Keep rejected candidates. For each, record:

- hypothesis;
- missing attacker control or unreachable state;
- specification or code evidence;
- what change would make it real.

This is one of the fastest ways to become a reliable auditor.

### Spaced repetition without busywork

Review mistakes after 1, 3, 7, 14 and 30 days. Retire a card only after two correct explanations and one correct code application. Do not make cards for facts that are easy to look up. Make cards for distinctions that cause bugs: signer vs predecessor, owner vs authority, abort vs returned error, wrapping vs checked arithmetic.

### Read in passes

Use different questions in each pass:

1. Architecture pass: what exists and how does value move?
2. Authority pass: who can reach each state change?
3. Accounting pass: where do values enter, convert, round and leave?
4. External-call pass: what can return, fail, reenter or be substituted?
5. Liveness pass: what can be blocked, exhausted or stranded?
6. Diff pass: what assumptions changed recently?

## 4. Diagnostic

Do this without notes. Give yourself 90 minutes.

### Language

1. Explain the difference between moving a `String` and copying a `u64`.
2. Why can several `&T` references coexist but normally only one `&mut T`?
3. What relationship does a lifetime annotation express? Does it extend a value’s life?
4. Give one case where `RefCell<T>` compiles but panics at runtime.
5. What must a safe wrapper around `unsafe` guarantee?
6. Why can `unwrap()` be a denial-of-service risk even though it is memory-safe?
7. When can integer arithmetic differ between debug and optimized builds?
8. Explain `Send` and `Sync` without using “thread safe” as the whole answer.

### Web3 security

9. Separate authentication from authorization with a contract example.
10. Explain a share-inflation attack.
11. Why is “the caller signed” insufficient if the wrong account is checked?
12. What makes a callback result trustworthy?
13. How can rounding direction transfer value over repeated operations?
14. Name the state transition in which a reentrancy bug usually appears.
15. What evidence is needed before assigning High severity?
16. Why can a valid finding still be a bad report?

### Practical

17. Find the bug:

```rust
fn fee(amount: u64, bps: u64) -> u64 {
    amount / 10_000 * bps
}
```

18. Find the trust error:

```rust
fn withdraw(caller: Key, supplied_admin: Key, amount: u64) {
    assert_eq!(caller, supplied_admin);
    transfer(amount);
}
```

19. Write an invariant for a vault with `total_assets` and `total_shares`.
20. Sketch a test that detects a replayable signed withdrawal.

Scoring: 0–8 Foundation; 9–14 Experienced programmer; 15–18 Advanced starter; 19–20 challenge route. A correct one-sentence answer without reasoning earns half credit.

## 5. Weekly one-on-one format

If you have a mentor, use 30 minutes:

1. Five minutes: learner names the hardest mistake.
2. Ten minutes: learner explains one concept and predicts a fresh snippet.
3. Ten minutes: learner defends one finding while mentor challenges reachability and severity.
4. Five minutes: set one measurable next gate.

If self-studying, record a screen-and-voice explanation. Watch it once and mark vague claims such as “maybe,” “some issue,” or “Rust handles it.” Replace each with a precise condition.

## 6. Peer audit format

Small classes are useful only when peers review work, not merely sit together.

- Auditor A creates a threat model.
- Auditor B reviews the same code without seeing A’s candidates.
- Exchange findings only after independent review.
- Reproduce the other person’s PoCs.
- Each person must invalidate at least one weak claim or improve one proof.
- Record independent overlap and unique findings; do not rank people by raw count.

## 7. Audit notebook structure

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

Candidate IDs should survive reclassification. Example: `C-014` can become finding `H-02` or `INVALID-C-014`, preserving the reasoning history.

## 8. Rules for using answers and AI

- Attempt a micro-exercise once before reading the hint.
- Attempt an exploit lab for 45 minutes before reading the first hint.
- Never copy an answer into a portfolio.
- AI may explain a compiler error after your prediction, suggest test cases after your first test, or challenge a finding. It must not replace the first-pass review.
- Verify every generated technical claim against the scoped code and official platform behavior.
- During the final unseen capstone, use only the tools allowed by the mock engagement.

## 9. When you are stuck

Use this ladder:

1. Reduce the code to the smallest example.
2. Read the full compiler/runtime error.
3. State owner, state, or trust boundary before guessing.
4. Search official language/framework documentation.
5. Write a one-line hypothesis and a test.
6. Ask a peer or mentor with the reduced example and what you already tried.

“I do not understand Rust” is too large to solve. “I expected this borrow to end after line 8, but the reference is used at line 12” is solvable.

