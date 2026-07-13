# Advanced Rust security

This chapter covers the Rust that commonly separates a syntax reader from an effective reviewer.

## 1. Collections and resource bounds

### Vec

`Vec<T>` owns a growable contiguous buffer. Review every attacker-controlled `push`, `extend`, `collect`, `insert`, `remove`, `sort`, and `retain`.

Questions:

- Who controls length?
- Is the maximum enforced before allocation/work?
- Does repeated removal from the front cause quadratic copying?
- Can capacity arithmetic overflow?
- Can duplicates violate accounting?
- Is iteration used inside another attacker-sized loop?

A check such as `if items.len() <= MAX` must be applied before expensive decoding or copying if the earlier work is itself the attack.

### HashMap and deterministic execution

Hash maps provide expected O(1) operations but iteration order is not a stable semantic contract. Consensus-critical code should not derive a state root, winner, payout order, or serialized form from unspecified iteration order.

Use ordered structures or explicit sorting when order is part of the result. Still bound the number of entries: deterministic O(n log n) can be an effective DoS.

### Iterator review

Iterator chains can hide cost and side effects. Expand mentally:

```rust
let total: u128 = positions
    .iter()
    .filter(|p| p.active)
    .map(|p| p.notional)
    .sum();
```

Ask whether `sum` can overflow, whether reading every position is bounded, and whether “active” can change between quote and settlement.

## 2. Lifetimes and API truth

Lifetimes prevent dangling references. They do not validate the referenced data or synchronize blockchain state.

Audit lifetime-heavy code by answering:

1. Which allocation owns the bytes?
2. Which reference is returned/stored?
3. What mutation is prohibited while the reference lives?
4. Did the code use `unsafe` or interior mutability to bypass that prohibition?
5. Is a reference to parsed input treated as validated forever even when context changes?

Be suspicious of unnecessarily broad `'static` bounds. They often cause leaks, global state, or cloning—not memory unsafety by themselves, but poor architecture can hide there.

## 3. Interior mutability

`Cell` and `RefCell` move borrow checking to runtime for single-threaded patterns. `Mutex` and `RwLock` coordinate threads.

`RefCell` failure mode:

```rust
let first = state.borrow_mut();
let second = state.borrow_mut(); // panics at runtime
```

Review whether callbacks, trait methods, logging, formatting or nested calls can re-borrow unexpectedly.

Lock review:

- fixed lock order;
- no blocking/external call while holding a guard;
- poison handling is deliberate;
- critical section is small;
- cancellation cannot leave logical state inconsistent;
- `std::sync::Mutex` is not held across `.await` in async code.

## 4. Rc, Arc, Weak and cycles

`Rc<T>` is shared ownership in one thread; `Arc<T>` is atomic shared ownership across threads. Neither makes the inner value mutable. Combine with interior mutability carefully.

Strong reference cycles leak:

```text
parent -> child -> parent
```

Use `Weak` for non-owning back references. In long-lived indexers, relayers or nodes, an attacker-triggered cycle becomes resource exhaustion.

## 5. Traits, dynamic dispatch and object safety

Generic dispatch usually resolves at compile time. Trait objects (`dyn Trait`) dispatch at runtime through a vtable.

Security review:

- Can untrusted plugin code implement the trait?
- Are error and side-effect contracts documented?
- Does a default method skip a validation expected from implementations?
- Does downcasting create type confusion?
- Are marker traits used as if they prove more than they do?

`Send` means ownership of a value may move across thread boundaries. `Sync` means `&T` may be shared across threads. Unsafe manual implementations must prove these properties for all reachable states.

## 6. Macros

Macros can generate authorization, serialization, entrypoints, storage keys and external-call wrappers. Review the expanded code or macro definition when the generated behavior is security relevant.

Checklist:

- hidden public functions or trait implementations;
- generated default branches;
- field ordering and discriminants;
- attributes that change validation;
- identifier hygiene and unexpected capture;
- proc-macro/build-script supply-chain privileges;
- different expansion under features or target architecture.

Never report “macro might be insecure.” Expand the exact invocation and show the unsafe behavior.

## 7. Serialization

Serialization is an external boundary. Memory-safe parsing can still accept malicious meaning.

Review:

- maximum input and collection lengths;
- canonical encoding: one semantic value should not have several signed/hash forms unless intended;
- unknown fields/variants;
- duplicate map keys;
- integer width and endianness;
- discriminants and version migrations;
- trailing bytes;
- schema mismatch between caller and callee;
- zero-copy alignment and lifetime assumptions;
- deserialize-then-validate order.

Do not sign a human-readable or ambiguous encoding when the verifier interprets a different binary form.

## 8. Unsafe Rust

Unsafe allows five categories of operations: dereference raw pointers, call unsafe functions, access mutable statics, implement unsafe traits, and access union fields. It removes compiler checks locally; the programmer must maintain the same invariants manually.

### Audit method for every unsafe block

1. List the operation that needs unsafe.
2. Write required preconditions: non-null, aligned, initialized, in bounds, correct provenance, valid value, aliasing/lifetime rules.
3. Trace who proves each precondition.
4. Ask whether a safe caller can violate it.
5. Check success, error, panic and drop paths.
6. Minimize the block and test the safe boundary.

Example safety contract:

```rust
/// # Safety
/// `ptr` must point to `len` initialized bytes in one live allocation.
/// The allocation must remain valid for the returned slice lifetime.
/// No mutable access may alias the slice during that lifetime.
unsafe fn bytes<'a>(ptr: *const u8, len: usize) -> &'a [u8] {
    // implementation
}
```

The unconstrained `'a` is dangerous: the caller can choose a lifetime unrelated to the allocation. A safer API ties the result to an owner/reference or keeps the raw operation private.

### Layout

Rust layout is not stable unless represented deliberately. Audit FFI/on-chain layouts for:

- `#[repr(C)]`, `#[repr(transparent)]`, or explicit encoding;
- padding bytes and uninitialized data;
- enum discriminants;
- alignment;
- architecture-dependent `usize`;
- version compatibility.

### Undefined behavior is not “just a crash”

Once UB is reachable, the optimizer may produce behavior that does not match a step-by-step machine story. Demonstrate the invalid safety contract; do not promise one specific exploit outcome unless reproduced for the target build.

## 9. Async Rust

Calling an `async fn` creates a future. Work proceeds when it is polled. A future may be dropped before completion.

Cancellation review:

```rust
async fn process(job: Job) -> Result<()> {
    mark_started(&job)?;
    external_call(&job).await?;
    mark_complete(&job)?;
    Ok(())
}
```

If the future is cancelled after the first write, logical state may stay “started.” Databases may need a transaction or compensating state machine. On-chain async models such as NEAR promises have their own persistence rules; do not project Tokio behavior onto them.

Review:

- state before each `.await`;
- cancellation and timeout;
- duplicated/retried messages;
- idempotency keys;
- task ownership and detached tasks;
- unbounded channels/tasks;
- lock guards/references across await;
- blocking CPU or I/O inside the executor;
- select bias and starvation.

## 10. Errors and transactional boundaries

The `?` operator returns early from the Rust function. Whether state rolls back depends on the surrounding system.

Map boundaries:

- pure in-memory mutation;
- database transaction;
- one blockchain transaction;
- cross-contract synchronous call;
- asynchronous promise/callback;
- external service call;
- emitted message consumed later.

For each boundary, state what commits on success, returned error, panic, timeout and retry.

## 11. Cryptography in Rust code

Memory-safe crypto can still be wrong.

Review:

- domain separation includes protocol, chain, contract, action and version;
- nonce/replay state;
- canonical serialization;
- key and signature validation;
- constant-time operations where local timing matters;
- randomness source and bias;
- hash-to-curve/field rules;
- subgroup/cofactor validation;
- secret zeroization and debug logging;
- dependency features/backends;
- batch verification assumptions.

Do not invent crypto. Prefer reviewed libraries and verify correct API use.

## 12. Dependencies and builds

The attack surface includes:

- direct and transitive dependencies;
- optional features and platform-specific code;
- build scripts and procedural macros, which execute during build;
- Git/path dependencies;
- lockfile policy;
- compiler and linker;
- deployment/build image;
- generated code;
- source-to-binary verification.

Audit steps:

1. Preserve the original lockfile.
2. Record `rustc -Vv`, target and feature set.
3. Inspect `cargo tree -e features`.
4. Review unusual/new/unmaintained/high-privilege crates.
5. Run advisory/license/source policy tools.
6. Reproduce the artifact using the documented build.
7. Compare deployed artifact when the platform supports verified builds.

An advisory is a candidate, not automatically an exploitable finding. Prove the vulnerable code path and deployed version.

## 13. Advanced exit gate

Given a new crate, the learner must:

- expand one security-sensitive macro;
- map serialization and feature boundaries;
- write a safety contract for every unsafe block;
- identify one resource bound;
- test one cancellation/error path;
- review dependency/build risk;
- deliver two valid candidates and two correctly invalidated candidates.

