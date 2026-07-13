# Rust core: the original three-week bootcamp

This chapter teaches the original syllabus in simple English. Read small sections, predict every example, and do the matching exercise families. The goal is not syntax memory; it is a mental model strong enough to review unfamiliar code.

# Week 1

## 1. Types are security claims

A type says which values are possible and which operations make sense. Good types remove invalid states. Poor casts and loose types can hide an error until value is lost.

Common scalar types:

- `bool`: true or false.
- `u8` through `u128`: unsigned integers.
- `i8` through `i128`: signed integers.
- `usize`/`isize`: pointer-sized; useful for memory indexes, usually wrong for on-chain token units.
- `f32`/`f64`: floating point; normally avoided for deterministic financial contract arithmetic.
- `char`: a Unicode scalar value, not a byte.

Security questions for every number:

1. What is its unit: tokens, shares, basis points, seconds, slots, bytes?
2. What are its minimum and maximum?
3. Can it be negative?
4. Which direction should division round?
5. Can multiplication overflow before division brings the result down?
6. Is conversion checked?

Bad:

```rust
fn as_u64(value: u128) -> u64 {
    value as u64
}
```

This truncates large values. Better:

```rust
fn as_u64(value: u128) -> Result<u64, &'static str> {
    u64::try_from(value).map_err(|_| "value does not fit in u64")
}
```

## 2. Mutability and shadowing

Bindings are immutable by default:

```rust
let amount = 10_u64;
let mut balance = 100_u64;
balance -= amount;
```

`mut` means this binding may be changed. It does not prove the caller is allowed to change contract state.

Shadowing creates a new binding:

```rust
let amount = "42";
let amount: u64 = amount.parse()?;
```

Security review: shadowing can clarify conversion, but it can also hide which value was validated. Trace the exact binding used in the state change.

## 3. Scope and drop

A value is valid inside its scope. When its owner leaves scope, Rust runs `Drop` and releases resources.

```rust
{
    let secret = String::from("temporary");
    use_secret(&secret);
} // secret is dropped here
```

Drop is not guaranteed secret erasure: optimizers and extra copies can leave bytes in memory. Use a reviewed zeroization design for secrets.

In smart contracts, “scope ended” is not “state committed.” Runtime transaction rules decide persistence and rollback.

## 4. Ownership

Every value has an owner. Assignment or function calls may move ownership.

```rust
let a = String::from("vault");
let b = a;
// println!("{a}"); // error: a was moved
println!("{b}");
```

`String` owns heap data. Moving it transfers control without duplicating the allocation.

Simple fixed-size types such as `u64` normally implement `Copy`:

```rust
let x = 7_u64;
let y = x;
println!("{x} {y}");
```

`Clone` is explicit duplication. During an audit, look for expensive clones, unintended copies of secrets, and logic that changes one clone while assuming shared state.

## 5. Borrowing

A reference borrows without taking ownership:

```rust
fn length(name: &String) -> usize {
    name.len()
}
```

A mutable reference can change the borrowed value:

```rust
fn credit(balance: &mut u64, amount: u64) -> Result<(), &'static str> {
    *balance = balance.checked_add(amount).ok_or("overflow")?;
    Ok(())
}
```

Working rule:

- many shared references `&T`, or
- one mutable reference `&mut T`,
- but not both while their uses overlap.

This prevents important memory races. It does not prevent business-logic races across transactions, callbacks or actors.

## 6. Slices and strings

`&[T]` borrows a sequence. `&str` borrows valid UTF-8 text.

```rust
fn first_four(bytes: &[u8]) -> Option<&[u8]> {
    bytes.get(..4)
}
```

Using `.get()` returns `Option` instead of panicking. Untrusted byte input must still have canonical parsing, size limits, discriminants and semantic validation.

Never assume a byte index is a character boundary in UTF-8.

## 7. Week 1 audit drill

Review:

```rust
fn settle(balance: u64, amount: u64, fee_bps: u64) -> u64 {
    let fee = amount / 10_000 * fee_bps;
    (balance - amount) + fee
}
```

Questions:

1. Can `amount` exceed `balance`?
2. Does division before multiplication lose the fee?
3. Can `fee_bps` exceed 10,000?
4. Should a fee be added to the payer’s remaining balance?
5. What happens under the target build’s overflow settings?

A secure rewrite needs a specification. Do not “fix” code before deciding who pays, who receives the fee, and how rounding should work.

# Week 2

## 8. Structs should protect invariants

Bad design exposes fields:

```rust
pub struct Vault {
    pub assets: u128,
    pub shares: u128,
}
```

Any caller inside the crate can create inconsistent values. Better:

```rust
pub struct Vault {
    assets: u128,
    shares: u128,
}

impl Vault {
    pub fn empty() -> Self {
        Self { assets: 0, shares: 0 }
    }

    pub fn price_num_den(&self) -> Option<(u128, u128)> {
        (self.shares != 0).then_some((self.assets, self.shares))
    }
}
```

Private fields help, but public methods can still violate invariants. List every constructor, mutation and deserialization route.

## 9. Methods and associated functions

- `&self`: reads.
- `&mut self`: mutates.
- `self`: consumes.
- no receiver: associated function such as `new`.

These are ownership signals, not authorization signals. A public `&mut self` method is safe in memory but can still allow theft if the runtime caller is unchecked.

## 10. Traits

A trait describes behavior:

```rust
trait PriceSource {
    fn price(&self, now: u64) -> Result<u128, PriceError>;
}
```

Security questions:

- Which implementations can enter production?
- Does a generic trait erase provenance or trust level?
- Are default methods secure for every implementation?
- Are associated types constrained enough?
- Can dynamic dispatch call attacker-controlled behavior?

Design trusted and untrusted dependencies as different types when possible.

## 11. Generics

Generics reuse logic across types:

```rust
fn require_positive<T>(value: T) -> Result<T, &'static str>
where
    T: PartialOrd + From<u8>,
{
    if value > T::from(0) { Ok(value) } else { Err("not positive") }
}
```

Generic code is not automatically correct for every type satisfying the syntax. Audit semantic assumptions: numeric width, ordering, overflow, serialization, equality and side effects.

## 12. Lifetimes in one correct sentence

A lifetime annotation describes how reference lifetimes relate; it does not keep data alive.

```rust
fn choose<'a>(left: &'a str, right: &'a str, take_left: bool) -> &'a str {
    if take_left { left } else { right }
}
```

The returned reference cannot outlive the shorter input lifetime accepted for `'a`.

## 13. NEAR audit primer

NEAR Rust contracts compile to Wasm. Critical identities include:

- signer: the account that originally signed the transaction;
- predecessor: the immediate account that called this contract;
- current account: this contract’s account.

If contract A calls contract B, B’s predecessor is A while the original signer may be a user. Choosing the wrong identity can authorize through a confused deputy.

Audit checklist:

1. Which methods mutate state and are they public?
2. Which identity should authorize each method?
3. Is attached deposit exactly/at least what the method assumes?
4. Is storage paid for and refunded correctly?
5. Is state changed before an asynchronous promise completes?
6. Does the callback verify it is private and inspect promise result?
7. What happens on failed external calls and unused gas?
8. Can a large collection cause unbounded work?
9. Are integer overflow checks and rounding explicit?
10. Can contract upgrade or privileged keys bypass user guarantees?

Mini-audit scenario:

```rust
pub fn withdraw(&mut self, recipient: AccountId, amount: U128) -> Promise {
    let user = env::signer_account_id();
    self.balances.insert(&user, &(self.balances[&user] - amount.0));
    Promise::new(recipient).transfer(NearToken::from_yoctonear(amount.0))
}
```

Do not stop at subtraction. Ask whether a contract can cause a user signer to pass through it, whether recipient is intentionally arbitrary, and what the runtime guarantees if the transfer promise fails. A real finding requires the surrounding code and specification.

# Week 3

## 14. Enums and pattern matching

Enums make states explicit:

```rust
enum Withdrawal {
    Pending { owner: Key, amount: u64 },
    Paid { tx_id: [u8; 32] },
    Cancelled,
}
```

An exhaustive `match` forces code to handle variants:

```rust
fn can_cancel(w: &Withdrawal, caller: Key) -> bool {
    match w {
        Withdrawal::Pending { owner, .. } => *owner == caller,
        Withdrawal::Paid { .. } | Withdrawal::Cancelled => false,
    }
}
```

Audit guards and wildcard patterns. `_ => Ok(())` can turn a new security-sensitive state into silent success.

## 15. Option

`Option<T>` means a value may be absent. Absence needs domain meaning.

Bad:

```rust
let limit = configured_limit.unwrap_or(u64::MAX);
```

This fails open if missing configuration should disable operations. Better behavior depends on the specification:

```rust
let limit = configured_limit.ok_or(Error::LimitNotConfigured)?;
```

## 16. Result and errors

`Result<T, E>` represents success or expected failure. `?` returns early and converts compatible errors.

```rust
fn debit(balance: &mut u64, amount: u64) -> Result<(), Error> {
    *balance = balance.checked_sub(amount).ok_or(Error::InsufficientBalance)?;
    Ok(())
}
```

Audit every error path:

- Is partial state already changed?
- Does the runtime roll it back?
- Is an error ignored, logged or converted to success?
- Does a broad conversion hide the cause?
- Can an attacker force repeated panic or expensive failure?

## 17. Panic boundaries

Rust panics preserve memory safety, not availability. In many contract runtimes a panic aborts the call, but gas/resources may still be consumed and dependent workflows may fail.

Avoid `unwrap`, `expect`, direct indexing and unchecked assumptions on attacker-controlled paths unless failure is deliberately specified and harmless.

## 18. Solana audit primer

Solana programs receive accounts from the transaction. The program must validate every security property it relies on.

For each account, ask:

- correct public key or derivation?
- expected owner program?
- required signer?
- writable when state changes, read-only otherwise?
- initialized and correct discriminator/type?
- correct relationship to other accounts?
- unique when aliases would break logic?

PDA review:

- seeds bind every required domain value;
- encoding is unambiguous;
- correct program ID and bump/canonical derivation are used;
- user-controlled seeds cannot collide with another role;
- PDA signing seeds match the validated PDA.

CPI review:

- target program is trusted/validated;
- passed accounts have the intended roles;
- signer privileges are not forwarded more broadly than needed;
- post-call assumptions account for external state changes;
- token program and mint/token-account relationships are correct.

Anchor constraints reduce boilerplate but are not a proof. Read generated validation plus handler logic.

## 19. Soroban/Stellar audit primer

Soroban contracts use Rust with host-provided types in a resource-metered Wasm environment.

Audit:

- `require_auth` is called on the exact address whose authority is needed;
- delegated or nested authorization matches the intended invocation tree;
- instance, persistent and temporary storage are chosen deliberately;
- TTL extension prevents accidental expiry without enabling unbounded abuse;
- resource costs and collection sizes are bounded;
- cross-contract calls handle authorization and failure correctly;
- token amounts, decimals and rounding are consistent;
- upgrade/admin paths are explicit.

Do not assume an address passed as `admin` is authenticated because it has the right value. Authentication must be demanded through the environment.

## 20. Cairo/Starknet audit primer

Cairo is a different language. Rust knowledge helps with enums, traits and result-like reasoning, but memory and arithmetic models differ.

Start with:

- contract storage and dispatcher calls;
- account abstraction and caller checks;
- felt field arithmetic vs bounded integer types;
- component/trait-generated interfaces;
- L1/L2 messaging and replay/consumption;
- nonce/signature domain logic;
- storage collisions and upgrade layout;
- reentrancy and checks-effects-interactions;
- sequencer/timestamp assumptions.

The exercise is included because professional auditors often move between languages. Label the work correctly: “Starknet/Cairo audit,” not “Rust audit.”

## 21. Week 3 combined drill

For every candidate, answer in order:

1. Which invariant is broken?
2. Which input/account/caller controls the relevant value?
3. Which branch, error, callback or external call makes it reachable?
4. Does the runtime commit, roll back, retry or meter the failure?
5. What is the smallest proof?
6. What specification fact could invalidate the candidate?

If any answer is missing, keep it as a candidate—not a reported vulnerability.

## 22. Core exit exam

Part A: predict 40 Rust snippets (80%).  
Part B: repair 10 snippets without unnecessary clones (80%).  
Part C: audit one 150–250 LOC model in 120 minutes.  
Part D: write two findings and one invalid-candidate note.  
Part E: explain one platform trust difference orally in five minutes.

Failure is useful: repeat the exact weak module, not all three weeks.

