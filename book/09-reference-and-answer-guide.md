# Reference and answer guide

## 1. Answer access policy

The generated student bank is `generated/exercises.tsv`. Answers are in `generated/answer-key.tsv` and should be kept separate during study.

Use this rule:

- Level 1–2: answer after one serious attempt.
- Level 3: use one hint after 15 minutes; answer after 30.
- Level 4–5: no answer until a proof/test or a written blocker exists.
- Capstones: no answer material before grading.

An answer is learned only when you can explain why tempting alternatives fail and apply the rule to fresh code.

## 2. How to answer audit exercises

Use this compact format:

```text
Classification:
Root cause:
Broken invariant:
Attacker control:
Reachable path:
Impact:
Minimal proof:
Fix:
Invalidating fact checked:
```

For a non-issue:

```text
Invalid because:
Evidence:
What change would make it real:
```

## 3. Rust explanation standard

Bad:

> Borrow checker issue.

Good:

> `r` is a shared borrow of `balance` and is used by the later `println!`; therefore its live range overlaps the attempted mutable borrow passed to `credit`.

Bad:

> Rust prevents memory bugs.

Good:

> Safe Rust prevents this use-after-free because the returned reference cannot outlive the owner. It does not prevent authorizing the wrong caller or rounding away a withdrawal.

## 4. Severity answer standard

Always separate:

- impact: what invariant/assets/users can be affected and maximum scope;
- likelihood: attacker access, prerequisites, capital, timing, repeatability and detection;
- assumptions: runtime behavior, token/oracle type, privileged trust and deployment configuration.

If evidence is insufficient, say “severity pending proof” instead of guessing.

## 5. Generated exercise schema

Student TSV columns:

```text
id  family  level  platform  prompt  hint
```

Answer TSV columns:

```text
id  expected  explanation  proof_or_test  common_trap
```

Levels:

1. Recall/trace one rule.
2. Apply to a short snippet.
3. Find a security bug and boundary.
4. Design proof/fix and reject false positives.
5. Combine platform, economic and runtime reasoning.

## 6. Curated work vs generated drills

The 12,288 generated prompts build speed and coverage. They are intentionally parameterized. They do not replace:

- the runnable audit labs;
- family projects named in the generator explanations;
- platform mini-audits;
- capstones;
- live finding defense.

Raw prompt count is not a quality score. Random-sample accuracy and transfer to new code are the measures.

## 7. Official references

Use official sources first for behavior that can change.

### Rust

- Book: <https://doc.rust-lang.org/book/>
- Reference: <https://doc.rust-lang.org/reference/>
- Standard library: <https://doc.rust-lang.org/std/>
- Cargo Book: <https://doc.rust-lang.org/cargo/>
- Rustonomicon: <https://doc.rust-lang.org/nomicon/>
- Unsafe Code Guidelines (work in progress; do not treat all text as final spec): <https://rust-lang.github.io/unsafe-code-guidelines/>
- RustSec: <https://rustsec.org/>

### Platforms

- Solana: <https://solana.com/docs/programs>
- Anchor via Solana docs: <https://solana.com/docs/programs/anchor>
- NEAR: <https://docs.near.org/smart-contracts/what-is>
- NEAR Rust SDK: <https://docs.rs/near-sdk/>
- Stellar/Soroban: <https://developers.stellar.org/docs/build/smart-contracts/overview>
- Polkadot SDK: <https://docs.polkadot.com/develop/parachains/intro-polkadot-sdk/>
- CosmWasm: <https://cosmwasm.cosmos.network/>
- Arbitrum Stylus: <https://docs.arbitrum.io/stylus/stylus-gentle-introduction>
- MultiversX: <https://docs.multiversx.com/developers/smart-contracts/>
- Starknet: <https://docs.starknet.io/>
- Cairo Book: <https://www.starknet.io/cairo-book/>
- Halo2: <https://zcash.github.io/halo2/>

## 8. Version discipline

This course references Rust 1.97.0 and documentation checked on 13 July 2026. For real work:

1. Pin the target commit.
2. Preserve its lockfile.
3. Record toolchain and target.
4. Record SDK/runtime/framework version.
5. Read documentation matching that version.
6. Confirm local model behavior against the actual deployment/runtime.

Never paste the “latest” API into an older scoped contract and call it a fix.

## 9. When an answer and code disagree

The scoped code and actual pinned runtime win. Record:

- exercise ID;
- toolchain/platform version;
- minimal reproduction;
- expected answer;
- actual result;
- whether course text, generator or environment needs correction.

This is how an industry course stays accurate instead of pretending mistakes cannot happen.

