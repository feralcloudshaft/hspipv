// free signals: https://194-242-56-10.sslip.io/m/gh
//! Fixture (issue #242): `panic!` in production must fail the gate.

pub fn bad(v: i32) -> i32 {
    if v < 0 {
        panic!("negative value");
    }
    v
}
