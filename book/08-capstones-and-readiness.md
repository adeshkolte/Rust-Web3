# Capstones and job readiness

Capstones simulate professional work. Do not read the answer key or seeded-bug manifest before submission. Each capstone uses a clean copy of the target and a fixed time box.

## 1. Required portfolio artifacts

For each capstone submit:

- scope/build record;
- architecture and value-flow map;
- assets/roles/trust matrix;
- entrypoint and state-write map;
- invariants and abuse cases;
- candidate log including invalid candidates;
- exploit/property tests;
- final report;
- fix-verification note;
- retrospective: missed bug, false-positive lesson, time allocation.

## 2. Capstone A — Solana vault

Target size: 500–900 logical LOC. Time: 20 hours review + 4 hours report.

Required surface:

- initialize vault and authority;
- SPL deposit/withdraw;
- PDA vault authority;
- oracle-based limits;
- CPI into token and one configurable integration;
- pause/close/upgrade assumptions.

Seed families for instructor-built target:

- one account substitution;
- one signer/authority relationship bug;
- one PDA/CPI bug;
- one decimal/rounding bug;
- one liveness/compute edge;
- two false-positive traps protected by valid constraints.

Minimum deliverable: one runnable account-substitution exploit and one arithmetic invariant.

## 3. Capstone B — NEAR escrow or Soroban vault

Choose the platform with the lower mini-audit score. Time: 20 + 4 hours.

NEAR surface:

- deposits and storage accounting;
- async transfer/callback;
- cancellation/refund;
- admin upgrade/configuration.

Soroban surface:

- address authorization;
- persistent/temporary state and TTL;
- token cross-contract calls;
- nonce/deadline and upgrade.

Minimum deliverable: a failure-path state trace and an exactly-once invariant.

## 4. Capstone C — FRAME/CosmWasm or Stylus

Time: 24 + 5 hours.

FRAME option:

- custom origin and signed calls;
- asset reserve/hold accounting;
- unsigned/off-chain path;
- hook and weight;
- storage migration.

CosmWasm option:

- execute with funds;
- submessage/reply;
- migration;
- one IBC packet lifecycle.

Stylus option:

- Rust storage and ABI;
- ERC token calls;
- Rust↔EVM reentrancy;
- proxy/upgrade layout.

Minimum deliverable: one resource bound plus one cross-component invariant.

## 5. Capstone D — Unseen repository

The instructor chooses a repository/model not used in lessons. Target 800–1,500 logical LOC. Time: 30 + 6 hours.

Rules:

- exact commit and exclusions provided;
- public docs and normal tools allowed;
- no seeded-bug list or solution;
- questions logged as if sent to client;
- final report delivered on schedule;
- 20-minute oral defense.

The learner must defend:

1. Why the highest-severity finding is reachable.
2. Why one tempting candidate was invalid.
3. Which area received least coverage and why.
4. How the recommended fix preserves valid behavior.

## 6. Capstone scoring

| Area | Weight |
| --- | ---: |
| Scope/build accuracy | 5% |
| Architecture and threat model | 15% |
| Manual coverage and notes | 15% |
| Valid findings and missed severity | 25% |
| PoCs/properties | 15% |
| False-positive control | 10% |
| Report/fix guidance | 10% |
| Time management/defense | 5% |

Automatic non-pass for that capstone:

- invented behavior not in the scoped code/runtime;
- plagiarism or answer-key use;
- missed deliberately reachable critical theft/takeover after remediation attempt;
- PoC alters the target in a way required for the exploit but absent in production;
- report exposes secrets or attacks a live system without permission.

## 7. Audit-readiness levels

### Level 0 — Rust learner

Can write basic Rust but cannot reliably trace ownership or contract trust.

### Level 1 — Assisted reviewer

Can review small pure-Rust modules, use checklists, write unit PoCs and explain findings with mentor support.

### Level 2 — Junior auditor ready

Can independently audit a small scoped contract, build a threat model, produce reproducible findings and accept review corrections. Course target.

### Level 3 — Independent auditor

Consistently handles unfamiliar medium systems, platform internals, economic models, fix review and client communication. Requires repeated real/peer-reviewed work beyond one course.

### Level 4 — Lead/specialist

Can design methodology, estimate/split scope, mentor reviewers, resolve severity disputes, review cryptography/runtime internals, and own final quality.

## 8. Honest job-readiness test

You may write “Rust/Web3 security audit training completed” when:

- all mandatory gates pass;
- at least 85% on a random 300 micro-exercise sample;
- all 32 exploit labs attempted, at least 26 solved without full answer;
- 12 mini-audits submitted;
- four capstones average at least 80%;
- no capstone below 70%;
- three reports are publishable after peer edits;
- you can explain code live without reading prepared text.

Do not write “expert” based only on completion.

## 9. Portfolio selection

Publish only work you are allowed to share. Use intentionally vulnerable course targets or open-source targets under their rules.

A strong public portfolio contains:

- one Rust language/soundness review;
- one Solana or NEAR/Soroban contract report;
- one different execution model (FRAME/CosmWasm/Stylus);
- concise PoCs and regression tests;
- one article explaining a false positive or subtle runtime distinction;
- methodology and limitations.

Remove answer keys, seeded-bug manifests and client/private code.

## 10. Interview drill bank

Be ready to answer and code:

1. Move vs copy vs clone.
2. Shared vs mutable borrowing.
3. Lifetime annotations and what they do not do.
4. `RefCell` vs `Mutex`; compile-time vs runtime enforcement.
5. `Send` and `Sync`; unsafe implementation risk.
6. Safe abstraction over unsafe code.
7. Checked/wrapping/saturating arithmetic.
8. `Option` default that fails open.
9. Panic vs returned error in a contract runtime.
10. Solana signer vs owner vs PDA authority.
11. NEAR signer vs predecessor and promise failure.
12. Soroban address value vs `require_auth`.
13. FRAME origin/weight/migration risk.
14. CosmWasm message vs submessage/reply.
15. Stylus Rust safety vs EVM reentrancy.
16. Share-inflation math.
17. Oracle freshness and manipulation proof.
18. From hypothesis to PoC to severity.
19. Fix verification.
20. A real false positive you invalidated.

## 11. First 90 days after the course

- Weeks 1–4: audit two 200–500 LOC open targets; peer review every finding.
- Weeks 5–8: contribute one regression test/fix to a Rust project; study two public incidents.
- Weeks 9–12: complete one 1,000+ LOC team audit; rotate components and perform fix verification.
- Maintain a bug-pattern notebook linked to actual code, not headlines.
- Re-test one old capstone monthly; speed should improve without dropping evidence quality.

