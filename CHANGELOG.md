# Changelog

## 0.2.1

Fixed
- A NaN reading made `is_conserved` false while `violations()` listed nothing. Both now use one rule, and NaN is a violation.
- An infinite initial value with infinite tolerance counted as violated.
- `phase` reported `PreTransition` for a steady decline and for a quantity rising faster, and compared the last step with the wrong earlier one.
- `drift_rate` returned infinity when the difference of two finite values overflowed.
- README and `budget_tracking` examples: the token example was inverted, and the budget and rate-limit floors were wrong.
