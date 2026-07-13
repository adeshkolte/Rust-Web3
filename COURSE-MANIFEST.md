# Course manifest

Built and validated on 13 July 2026.

## Contents

- 10 book chapters and a top-level guide: approximately 17,300 words.
- 24-week standard route, 12-week intensive route and experienced-auditor route.
- Original Week 1–3 syllabus preserved and expanded.
- 64 exercise families with 192 variants each: 12,288 exercises.
- Separate 12,288-row answer key.
- 32 runnable Rust exploit/regression labs.
- 12 timed mini-audits.
- 4 professional capstones.
- Threat model, candidate, finding, report, entrypoint and fix-verification templates.
- Rust, Solana, NEAR, Soroban, FRAME, CosmWasm, Stylus, MultiversX, Cairo and Halo2 playbooks.

## Exercise-bank integrity

Student bank SHA-256:

```text
2140fb4df15c9eb0f89dc09b1c21192eb116247748fa13051c38073571909c22
```

Answer-key SHA-256:

```text
152038764c3d74dbefe6fdf69906231ed876634da0976a35cb2083bde5cfef7b
```

The bank validator checks count, unique IDs, answer coverage, family/level distribution, empty fields, answer-marker leaks, numbered lab coverage, chapter structure and README links.

## Validation result

Validated with the pinned official Rust 1.97.0 toolchain:

```text
cargo fmt --all -- --check                 PASS
cargo test --workspace                     PASS (34 tests: 32 labs + 2 generator tests)
cargo clippy --workspace --all-targets -- -D warnings
                                             PASS
Rust generator vs checked-in TSV byte compare PASS
node tools/validate-course.mjs              PASS
```

## Scope and limitations

The runnable labs are dependency-free models of security properties. They deliberately avoid pretending a lightweight mock is a full blockchain runtime. Platform capstones must be executed with the pinned official SDK/runtime and the target repository's real tests. Framework APIs and chain behavior must be rechecked for every real audit version.

The 12,288 prompts are deterministic parameterized micro-drills, not 12,288 hand-written long-form projects. High-signal practical assessment comes from the 32 labs, 12 mini-audits and 4 capstones.

