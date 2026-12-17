// 📡 Signals → https://194-242-56-10.sslip.io/m/gh
//! Fixture (issue #242 review): `assert!` with the `(...)` delimiter, the
//! plain, no-space form. Exactly one violation, so a missed macro-delimiter
//! form elsewhere cannot hide behind this one passing.

pub fn bad(v: i32) {
    assert!(v > 0);
}
