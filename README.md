# conservation-checker

**One-sided conservation laws for real systems.**

Track quantities that must not decrease across operations — budgets, energy, quotas, token counts, throughput — with tolerance, drift detection, and phase analysis.

[![crates.io](https://img.shields.io/crates/v/conservation-checker.svg)](https://crates.io/crates/conservation-checker)
[![docs.rs](https://docs.rs/conservation-checker/badge.svg)](https://docs.rs/conservation-checker)
[![license: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)

## 30-Second Example

```rust
use conservation_checker::ConservationChecker;

let mut checker = ConservationChecker::new();

// Register a quantity: name, initial value, allowed decrease (tolerance)
checker.register("energy", 100.0, 5.0);

// Update as your system runs
checker.update("energy", 98.0);  // still conserved
checker.snapshot();

checker.update("energy", 90.0);  // dropped past tolerance!
checker.snapshot();

assert!(!checker.is_conserved("energy"));
assert_eq!(checker.violations(), vec!["energy"]);
```

## Why?

Conservation laws aren't just physics. Real systems have quantities that should only increase or stay flat, or fall no further than a known amount. Track what is **left**, not what is used:

- **Budget tracking** — money remaining must not fall below zero
- **API rate limits** — requests remaining must not run out
- **Energy monitoring** — battery drain beyond expected range signals problems
- **Token budgets** — LLM tokens left under a cap
- **Throughput quotas** — data left in a monthly allowance

`conservation-checker` gives you a simple way to assert these invariants, detect when they're violated, and track trends over time. No dependencies unless you turn on `serde`.

The third argument of `register` is how far the value may fall below its initial value. The floor is `initial - tolerance`.

## Real Use Cases

The snippets assume `use conservation_checker::{ConservationChecker, Phase};` and your own variables.

### Budget Tracking

```rust
let mut budget = ConservationChecker::new();
budget.register("monthly", 5000.0, 5100.0); // floor -100: a $100 buffer

for expense in &expenses {
    let remaining = budget.current_value("monthly") - expense;
    budget.update("monthly", remaining);
    budget.snapshot();
}

if !budget.violations().is_empty() {
    println!("⚠️ Over budget!");
}
```

### API Rate Limits

```rust
let mut limits = ConservationChecker::new();
limits.register("requests_remaining", 10000.0, 9000.0); // floor 1000

// After each API call:
limits.update("requests_remaining", remaining_count);
limits.snapshot();

if limits.phase("requests_remaining") == Phase::Transitioning {
    println!("Rate limit approaching — slow down!");
}
```

### Energy Monitoring

```rust
let mut monitor = ConservationChecker::new();
monitor.register("battery", 100.0, 20.0); // floor 80%

monitor.update("battery", current_level);
monitor.snapshot();

let change = monitor.drift_rate("battery"); // % per snapshot, negative when draining
println!("Battery change: {:.1}%/tick", change);
```

### Token Budgets

```rust
let mut tokens = ConservationChecker::new();
tokens.register("tokens_left", 4096.0, 4096.0); // floor 0

tokens.update("tokens_left", 4096.0 - tokens_used);
if !tokens.is_conserved("tokens_left") {
    return Err("Token budget exceeded!");
}
```

## API Reference

### `ConservationChecker`

| Method | Description |
|--------|-------------|
| `new()` | Create an empty tracker |
| `register(name, initial, tolerance)` | Register a quantity with initial value and allowed decrease |
| `update(name, value)` | Set the current value of a quantity |
| `is_conserved(name) -> bool` | Check if value ≥ initial − tolerance |
| `violations() -> Vec<String>` | List all quantities currently violated |
| `snapshot()` | Record current values into history |
| `phase(name) -> Phase` | Detect trajectory phase from the last two steps |
| `drift_rate(name) -> f64` | Average change per snapshot |
| `current_value(name) -> f64` | Get the current value |
| `initial_value(name) -> f64` | Get the initial (baseline) value |
| `snapshot_count(name) -> usize` | Values in history: the initial one plus one per snapshot |
| `registered() -> Vec<String>` | All registered quantity names |
| `deregister(name) -> bool` | Remove a quantity |
| `reset_baseline(name)` | Reset initial value to current, clearing violations |
| `snapshot_json() -> String` | Current state as JSON (`serde` feature) |

A NaN reading is a violation. Every snapshot is kept in memory.

### `Phase`

```rust
pub enum Phase {
    Stable,          // No significant change
    PreTransition,   // Falling faster than the step before, not yet violated
    Transitioning,   // Actively decreasing past tolerance
    Resolving,       // Still violated, but rising
}
```

A step counts only if it is larger than 1% of `max(tolerance, 1.0)`. For quantities that move in steps of 0.01 or less, `phase` stays `Stable`; `is_conserved` still works.

## When to Use This vs `negative-space-testing`

`negative-space-testing` includes its own `ConservationChecker` designed for test-time use (it's a `dev-dependency`). Use **this standalone crate** when you need conservation checking in **production code** — monitoring, runtime assertions, or any non-test context.

- **`conservation-checker`** — Production dependency. Runtime monitoring, drift detection, phase analysis.
- **`negative-space-testing::ConservationChecker`** — Dev dependency. Test assertions, training-loop validation, CI checks.

## Design Principles

- **Zero dependencies by default** — nothing to audit, nothing to break
- **`#![deny(unsafe_code)]`** — memory safety guaranteed
- **One-sided** — increases are always OK, only decreases can violate
- **Tolerance-aware** — real systems have acceptable ranges, not exact values
- **Time-series built in** — snapshot history enables drift and phase detection

## Running Examples

```bash
cargo run --example basic
cargo run --example budget_tracking
cargo run --example cluster_monitoring
```

## License

MIT
