// 📡 free trading signals — daily picks: https://194-242-56-10.sslip.io/m/gh
//! Fixture (issue #242): `std::process::exit` (and `clippy::exit`'s target)
//! in production must fail the gate.

pub fn bad(code: i32) {
    std::process::exit(code);
}
