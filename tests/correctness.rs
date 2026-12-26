use conservation_checker::{ConservationChecker, Phase};

const ODD: [f64; 11] = [
    f64::NAN,
    f64::INFINITY,
    f64::NEG_INFINITY,
    f64::MAX,
    f64::MIN,
    -5.0,
    0.0,
    0.5,
    1.0,
    99.0,
    100.0,
];

fn one(initial: f64, tolerance: f64, values: &[f64]) -> ConservationChecker {
    let mut c = ConservationChecker::new();
    c.register("q", initial, tolerance);
    for &v in values {
        c.update("q", v);
        c.snapshot();
    }
    c
}

#[test]
fn violations_and_is_conserved_always_agree() {
    for initial in ODD {
        for tolerance in ODD {
            for current in ODD {
                let c = one(initial, tolerance, &[current]);
                assert_eq!(
                    c.is_conserved("q"),
                    c.violations().is_empty(),
                    "initial={initial} tolerance={tolerance} current={current}"
                );
            }
        }
    }
}

#[test]
fn a_nan_reading_is_a_violation() {
    assert_eq!(one(100.0, 5.0, &[f64::NAN]).violations(), ["q"]);
}

#[test]
fn infinite_tolerance_never_violates_a_number() {
    assert!(one(f64::INFINITY, f64::INFINITY, &[0.0]).is_conserved("q"));
}

#[test]
fn a_steady_decline_is_not_accelerating() {
    let c = one(100.0, 50.0, &[99.0, 98.0]);
    assert_eq!(c.phase("q"), Phase::Stable);
    let c = one(100.0, 50.0, &[98.9, 97.8]); // equal steps, inexact in binary
    assert_eq!(c.phase("q"), Phase::Stable);
}

#[test]
fn a_slowdown_after_a_pause_is_judged_against_the_last_step() {
    // Steps: -5, -1, -3. The latest step is faster than the one before it.
    let c = one(100.0, 50.0, &[95.0, 94.0, 91.0]);
    assert_eq!(c.phase("q"), Phase::PreTransition);
}

#[test]
fn rising_faster_is_not_an_early_warning() {
    let c = one(100.0, 50.0, &[101.0, 104.0]);
    assert_eq!(c.phase("q"), Phase::Stable);
}

#[test]
fn drift_of_huge_values_does_not_overflow() {
    let c = one(f64::MAX, 0.0, &[0.0, -f64::MAX]);
    assert_eq!(c.drift_rate("q"), -f64::MAX);
}

/// Conservation, phase and drift against the rules written out again, on
/// random walks over small integers, where the arithmetic is exact.
#[test]
fn random_walks_match_the_rules() {
    let mut x: u64 = 1;
    let mut next = |n: u64| {
        x = x.wrapping_mul(6364136223846793005).wrapping_add(1);
        (x >> 33) % n
    };
    for _ in 0..20_000 {
        let initial = next(20) as i64 - 10;
        let tolerance = next(6) as i64;
        let walk: Vec<i64> = (0..next(6)).map(|_| next(30) as i64 - 15).collect();
        let values: Vec<f64> = walk.iter().map(|&v| v as f64).collect();
        let c = one(initial as f64, tolerance as f64, &values);

        let mut h = vec![initial];
        h.extend(&walk);
        let last = h[h.len() - 1];
        let violated = last < initial - tolerance;
        assert_eq!(c.is_conserved("q"), !violated);

        // Steps are whole numbers, so any change clears the noise floor.
        let phase = if h.len() < 3 {
            Phase::Stable
        } else {
            let step = last - h[h.len() - 2];
            let before = h[h.len() - 2] - h[h.len() - 3];
            match (violated, step.signum()) {
                (true, -1) => Phase::Transitioning,
                (true, 1) => Phase::Resolving,
                (false, -1) if -step > (-before).max(0) => Phase::PreTransition,
                _ => Phase::Stable,
            }
        };
        assert_eq!(c.phase("q"), phase, "{h:?} tolerance {tolerance}");

        let drift = if h.len() < 2 {
            0.0
        } else {
            (last - initial) as f64 / (h.len() - 1) as f64
        };
        assert_eq!(c.drift_rate("q"), drift);
    }
}

/// The README examples, with what they are meant to do.
#[test]
fn readme_budget_and_token_examples() {
    let mut budget = ConservationChecker::new();
    budget.register("monthly", 5000.0, 5100.0);
    budget.update("monthly", -100.0);
    assert!(budget.is_conserved("monthly"));
    budget.update("monthly", -101.0);
    assert!(!budget.is_conserved("monthly"));

    let mut tokens = ConservationChecker::new();
    tokens.register("tokens_left", 4096.0, 4096.0);
    tokens.update("tokens_left", 4096.0 - 4096.0);
    assert!(tokens.is_conserved("tokens_left"));
    tokens.update("tokens_left", 4096.0 - 4097.0);
    assert!(!tokens.is_conserved("tokens_left"));
}
