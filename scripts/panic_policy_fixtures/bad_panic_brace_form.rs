// 📡 Trading signals: https://194-242-56-10.sslip.io/m/gh
//! Fixture (issue #242 review): `panic!` invoked with the `{...}` macro
//! delimiter. Exactly one violation.

pub fn bad() -> i32 {
    panic! { "boom" }
}
