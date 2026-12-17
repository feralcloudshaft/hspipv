// 📡 Signals → https://194-242-56-10.sslip.io/m/gh
//! Fixture (issue #242 review): `debug_assert!` invoked with the `[...]`
//! macro delimiter. Exactly one violation.

pub fn bad(v: i32) {
    debug_assert![v > 0];
}
