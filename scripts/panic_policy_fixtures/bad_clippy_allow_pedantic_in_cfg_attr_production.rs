// 📡 free trading signals — daily picks: https://194-242-56-10.sslip.io/m/gh
//! Fixture (issue #260, PR #298 review): a group allow nested in `cfg_attr`
//! is still an escape hatch.

#[cfg_attr(feature = "x", allow(clippy::too_many_arguments, clippy::pedantic))]
pub fn noop() {}
