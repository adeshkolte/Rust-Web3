# Rust Web3 Security Bootcamp study schedule

Use the 24-week track unless you already know Rust well. Plan for 15–20 hours per week. The goal is to write code, exploit bugs and produce reports—not merely read every chapter.

## 1. Choose your track

Take the 20-question diagnostic in [`book/01-setup-and-study-system.md`](book/01-setup-and-study-system.md) without notes.

| Diagnostic score | Recommended route |
| ---: | --- |
| 0–8 | Foundation, 24–32 weeks |
| 9–14 | Standard, 24 weeks |
| 15–18 | Experienced programmer, 16–24 weeks |
| 19–20 | Accelerated, 12–18 weeks |

Compress a module only when you can pass its gate. Familiar reading is not evidence of mastery.

## 2. Set up the course

From the repository root, install and verify the pinned toolchain:

```bash
rustup toolchain install 1.97.0 --component clippy,rustfmt
rustup override set 1.97.0

rustc --version
cargo --version
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all -- --check
```

Create an `error-log.md` for incorrect predictions, missed bugs and false positives. Review each mistake after 1, 3, 7, 14 and 30 days.

## 3. Daily study routine

A normal session takes 150 minutes:

| Time | Activity |
| ---: | --- |
| 10 minutes | Recall yesterday's ideas without notes |
| 25 minutes | Read one small lesson |
| 25 minutes | Predict code outcomes before compiling |
| 45 minutes | Implement or exploit one lab |
| 25 minutes | Review code with a security checklist |
| 15 minutes | Write one finding or invalidate one candidate |
| 5 minutes | Add mistakes to the error log |

Study five or six days per week. Reserve one day for review and the weekly gate.

For a full-time schedule, do two 150-minute blocks and one 90-minute mini-audit, with real breaks between blocks.

## 4. The learning loop

Use this loop for every exercise or vulnerability:

1. Predict whether the code compiles, panics or violates an invariant.
2. Write down the exact reason.
3. Run the code and compare the result with the prediction.
4. If there is a vulnerability, write the smallest exploit test.
5. Apply the smallest root-cause fix.
6. Confirm the exploit fails against the fix.
7. Add a benign regression test to preserve valid behavior.
8. Write a concise professional finding.

Do not open the answer key before making a real attempt. Spend at least 45 minutes on an exploit lab before reading a hint.

## 5. First-week plan

### Day 1 — Setup and diagnostic

- Install the toolchain and run the workspace tests.
- Complete the diagnostic without notes.
- Create the error log and record weak areas.
- Read [`book/00-course-map.md`](book/00-course-map.md).

### Day 2 — Types and integer security

- Begin [`book/02-rust-core.md`](book/02-rust-core.md).
- Study integer boundaries, casts, truncation, checked arithmetic, units and rounding order.
- Generate ten beginner exercises:

```bash
node tools/study.mjs primitive-bounds 1 10
```

### Day 3 — Ownership and moves

For every snippet, record:

| Line | Current owner | Live references | Change |
| --- | --- | --- | --- |
| 1 | `a` | none | value created |
| 2 | `b` | none | value moved from `a` |
| 3 | `b` | `r -> b` | shared borrow |

Identify the exact ownership rule. Do not stop at “Rust does not allow it.”

### Day 4 — Borrowing and mutation

Practice shared references, mutable references, non-lexical lifetimes, dangling-reference prevention and unnecessary cloning. Predict every result before compiling.

### Day 5 — Arithmetic audit lab

Open the [runnable audit labs](practice/labs.md#lab-collections), then review the arithmetic collection before reading its test section:

- identify the assets;
- write the arithmetic invariants;
- identify attacker-controlled values;
- record vulnerability candidates;
- attempt a minimal exploit test.

### Day 6 — Finding writing

Use [`templates/finding.md`](templates/finding.md). Every finding must include:

- exact root cause;
- attacker prerequisites and reachability;
- broken invariant and concrete impact;
- reproducible test or precise state trace;
- justified severity;
- minimal correct remediation.

### Day 7 — Week 1 gate

Pass the week only when you can:

- correctly predict at least 18 of 20 ownership and borrowing snippets;
- find all five arithmetic bugs in the Week 1 material;
- explain at least one exploit without notes;
- write one reproducible finding.

Repeat weak areas before moving forward.

## 6. The 24-week roadmap

Each week follows four actions: learn, predict, break and report. Use the detailed gates in [`book/00-course-map.md`](book/00-course-map.md).

| Week | Focus | Required outcome |
| ---: | --- | --- |
| 0 | Setup and diagnostic | Working toolchain, baseline score and audit notebook |
| 1 | Types, ownership and borrowing | Checked arithmetic, ownership predictions and first mini-lab |
| 2 | Structs, traits, generics and NEAR | Invariant table, exploit evidence and two findings |
| 3 | Enums, errors, Solana, Soroban and Cairo | Platform trust checks and seeded-bug review |
| 4 | Collections, iterators and complexity | Bound an expensive path and remove an O(n²) risk |
| 5 | Lifetimes, pointers and interior mutability | Find a leak and a runtime panic path |
| 6 | Modules, macros and serialization | Recover the real API and analyze encoding boundaries |
| 7 | Unsafe Rust, FFI and layout | Document safety contracts and test safe boundaries |
| 8 | Async, concurrency and supply chain | Threat-model cancellation and a dependency update |
| 9 | Blockchain security model | System map, roles, state machine and abuse cases |
| 10 | Solana deep dive | Timed vault review with account, seed, CPI and math bugs |
| 11 | NEAR deep dive | Async state, refund and storage-accounting findings |
| 12 | Soroban deep dive | Authorization, TTL and precision review |
| 13 | FRAME and CosmWasm | Runtime and cross-chain invariants with tests |
| 14 | Stylus, MultiversX, Cairo and Halo2 | Correctly classify execution models and trust boundaries |
| 15 | Audit intake and architecture | Produce a complete pre-audit pack |
| 16 | Manual and invariant-led review | Compare review passes and explain unique coverage |
| 17 | DeFi arithmetic and economics | Break vault and lending invariants |
| 18 | Adversarial testing | Turn hypotheses into executable properties |
| 19 | Exploitability and severity | Triage and defend real and invalid candidates |
| 20 | Reporting and fix verification | Rewrite weak findings and verify patches |
| 21 | Solana capstone | Threat model, exploit tests, report and fix review |
| 22 | NEAR or Soroban capstone | Independent platform audit without the answer guide |
| 23 | FRAME, CosmWasm or Stylus capstone | Cross-contract or cross-chain trust analysis |
| 24 | Unseen audit and portfolio defense | Timed review, finding defense and remediation review |

## 7. Exercises and labs

The 12,288 prompts are a deliberate-practice bank, not a completion checklist. On the foundation track, sample approximately 40 exercises per study day.

Generate exercises by family, level and count:

```bash
node tools/study.mjs primitive-bounds 1 10
```

Prioritize:

1. prediction accuracy;
2. exploit labs;
3. the 12 [`portfolio/MINI-AUDITS.md`](portfolio/MINI-AUDITS.md) reviews;
4. false-positive control;
5. clear reports;
6. the four capstones.

## 8. Weekly review checklist

At the end of each week, record:

- hours studied;
- exercise sample and prediction accuracy;
- labs attempted and exploits reproduced;
- valid findings and invalid candidates;
- gate score;
- the three most important mistakes;
- the next scheduled reviews for those mistakes.

Do not optimize for finding count. Progress means being able to review unfamiliar code, prove a vulnerability, reject weak claims and defend a clear report.

## 9. Completion standard

You are ready for junior Rust/Web3 audit work when you can independently:

- trace Rust ownership, borrowing, generics, macros and error handling;
- build the correct platform trust model;
- turn an attack hypothesis into a deterministic exploit test;
- distinguish findings from unreachable or intentional behavior;
- explain impact, prerequisites, likelihood and remediation;
- complete two timed audits with at least 80% and no missed critical seeded bug;
- produce three reproducible professional reports.

Reading the course is preparation. Passing the gates and producing reviewable evidence is the qualification.
