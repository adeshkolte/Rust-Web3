# Rust Web3 Security Bootcamp

An industry-oriented, security-first course that takes a programmer from basic Rust to independent Rust smart-contract audits.

**Web course:** <https://adeshkolte.github.io/Rust-Web3/>

Version: 1.0  
Reference toolchain: Rust 1.97.0, edition 2024  
Time commitment: 24 weeks at 15–20 hours/week, or a 12-week intensive at 30–40 hours/week

## What this course is—and is not

This is a complete learning path, lab pack, exercise bank, and audit workflow. It teaches the Rust knowledge and platform reasoning used in real audits. It does not promise that reading alone makes someone an auditor. You earn readiness by passing the gates, exploiting the labs, and producing reviewable audit reports.

The original three-week syllabus is preserved as Phase 1:

- Week 1: types, mutability, scope, ownership, and borrowing.
- Week 2: structs, traits, generics, and a NEAR audit.
- Week 3: pattern matching, errors, `Option`, a Solana audit, a Stellar/Soroban audit, and a Cairo/Starknet audit.

That is enough for an accelerated introduction, not professional independence. Phases 2–5 add advanced Rust, testing, unsafe code, blockchain execution models, platform playbooks, economic bugs, and capstone audits.

## Accuracy boundaries

- Solana programs can be written in native Rust or with Anchor.
- NEAR production contracts are commonly written with `near-sdk-rs` and compiled to Wasm.
- Stellar smart contracts use Soroban; contracts are written in a restricted Rust environment and compiled to Wasm.
- CosmWasm contracts are Rust programs compiled to Wasm for Cosmos chains.
- Substrate/Polkadot runtime logic and FRAME pallets are Rust. Polkadot smart-contract options have changed over time; audit the exact runtime and VM in scope.
- Arbitrum Stylus supports Rust compiled to Wasm, with EVM interoperability.
- MultiversX smart contracts use a Rust framework and compile to Wasm.
- Starknet contracts are written in Cairo, not Rust. The Cairo module is cross-language audit training.
- Halo2 is a Rust zero-knowledge proving library used by Zcash and other systems. It is not a general smart-contract language.

## Start here

1. Follow the practical [study schedule](STUDY-SCHEDULE.md).
2. Read [book/00-course-map.md](book/00-course-map.md).
3. Install the toolchain in [book/01-setup-and-study-system.md](book/01-setup-and-study-system.md).
4. Take the diagnostic without notes.
5. Follow the weekly gates. Do not skip a gate because the reading felt easy.
6. Run `cargo test --workspace` after installing Rust.
7. Use the generated exercise bank in `generated/` and the runnable examples in `crates/audit-labs`.
8. Complete every report in `portfolio/` before claiming audit readiness.

## Course contents

| File | Purpose |
| --- | --- |
| `STUDY-SCHEDULE.md` | Practical daily routine, first-week plan and 24-week checklist |
| `book/00-course-map.md` | Outcomes, 24-week sequence, gates, grading |
| `book/01-setup-and-study-system.md` | Environment, daily routine, study hacks |
| `book/02-rust-core.md` | Weeks 1–3 lessons in simple English |
| `book/03-advanced-rust-security.md` | Layout, unsafe, macros, concurrency, dependencies |
| `book/04-audit-method.md` | End-to-end professional audit workflow |
| `book/05-platform-playbooks.md` | NEAR, Solana, Soroban, Cairo, Substrate, CosmWasm, Stylus, MultiversX, Halo2 |
| `book/06-vulnerability-field-guide.md` | Bug classes, tests, fixes, false-positive checks |
| `book/07-testing-and-tooling.md` | Unit, integration, property, fuzz, model, differential testing |
| `book/08-capstones-and-readiness.md` | Capstones, rubrics, job-readiness standard |
| `book/09-reference-and-answer-guide.md` | References, answer method, hints policy |
| `crates/audit-labs` | Runnable vulnerable/fixed Rust models and exploit tests |
| `crates/exercise-generator` | Deterministic 12,288-exercise generator |
| `generated/exercises.tsv` | Student prompts without answers |
| `generated/answer-key.tsv` | Answers and assessor notes |
| `templates/` | Threat model, audit notes, finding, checklist, report |
| `portfolio/` | Required deliverables and evidence log |

## The 10,000+ exercise promise

The pack contains exactly 12,288 deterministic micro-exercises: 64 security and Rust families × 192 parameterized variants. They are not presented as 12,288 hand-written long-form labs. Their purpose is deliberate practice and recall. The higher-value work is separate: 64 family projects, 32 exploit labs, 12 mini-audits, and 4 capstones.

The generator produces both the student bank and a separate answer key. The validator rejects duplicate IDs, missing answers, broken difficulty ranges, counts below 10,000, and accidental answers in the student file.

Regenerate and validate:

```bash
cargo run -p exercise-generator -- --out generated
node tools/validate-course.mjs
```

## Completion standard

You are ready to apply for junior Rust/Web3 audit work when you can do all of the following without a walkthrough:

- Explain ownership and borrowing by tracing values, not by repeating definitions.
- Read unfamiliar Rust with generics, traits, macros, `Result`, interior mutability, and controlled `unsafe`.
- Build the platform-specific trust model before searching for bugs.
- Turn an attack idea into a minimal reproducible test.
- Separate a real issue from an intentional design choice or unreachable state.
- State impact, preconditions, likelihood, affected code, and a precise fix.
- Complete two timed audits with at least 80% rubric score and no missed critical seeded bug.
- Produce three clean reports that another auditor can reproduce.

Senior independence needs production experience, peer review, incident study, and repeated audits beyond this pack.

## Official source baseline

The course was checked against official documentation available on 13 July 2026. Framework APIs move faster than language concepts. Before a real audit, record the exact commit, lockfile, compiler, SDK, runtime, deployment address, and documentation version in scope.

- Rust Book: <https://doc.rust-lang.org/book/>
- Rust release history: <https://blog.rust-lang.org/releases/>
- Rustonomicon: <https://doc.rust-lang.org/nomicon/>
- Cargo Book: <https://doc.rust-lang.org/cargo/>
- Solana programs: <https://solana.com/docs/programs>
- NEAR contracts: <https://docs.near.org/smart-contracts/what-is>
- Stellar contracts: <https://developers.stellar.org/docs/build/smart-contracts/overview>
- CosmWasm: <https://cosmwasm.cosmos.network/>
- Polkadot SDK: <https://docs.polkadot.com/develop/parachains/intro-polkadot-sdk/>
- Starknet/Cairo: <https://docs.starknet.io/>
- Arbitrum Stylus: <https://docs.arbitrum.io/stylus/stylus-gentle-introduction>
- MultiversX smart contracts: <https://docs.multiversx.com/developers/smart-contracts/>
- Halo2: <https://zcash.github.io/halo2/>
