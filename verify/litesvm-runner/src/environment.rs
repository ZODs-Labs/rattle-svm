//! The record of the environment that this runner fixes, kept beside every recorded trace and
//! outside it (`docs/seams/trace.md`, what a run is).

use litesvm::LiteSVM;
use runner::json::{self, Member, Value};
use solana_address::Address;
use std::fmt;

/// Written here as well as in `verify/Cargo.lock`, which a build cannot read; a test checks that the
/// two agree.
const LITESVM_VERSION: &str = "0.18.4";

/// What fixes the environment of every run of [`crate::LiteSvmRunner`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Environment {
    /// The version of `LiteSVM`.
    pub litesvm: &'static str,
    /// The SHA-256 of the active features: each one's key, then its activation slot in 8
    /// little-endian bytes, in the order of the keys.
    pub feature_list_sha256: [u8; 32],
}

/// The environment of every run of [`crate::LiteSvmRunner`].
#[must_use]
pub fn environment() -> Environment {
    let features = LiteSVM::mainnet_feature_set();
    let mut active: Vec<(&Address, &u64)> = features.active().iter().collect();
    active.sort_unstable();
    let listed: Vec<u8> = active
        .iter()
        .flat_map(|(key, slot)| key.to_bytes().into_iter().chain(slot.to_le_bytes()))
        .collect();
    Environment {
        litesvm: LITESVM_VERSION,
        feature_list_sha256: solana_sha256_hasher::hash(&listed).to_bytes(),
    }
}

impl fmt::Display for Environment {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let member = |name: &str, text: String| Member {
            name: name.to_owned(),
            value: Value::Text(text),
        };
        let record = Value::Object(vec![
            member("runner", "litesvm-runner".to_owned()),
            member("litesvm", self.litesvm.to_owned()),
            member(
                "feature_list_sha256",
                runner::bytes_text(&self.feature_list_sha256),
            ),
        ]);
        formatter.write_str(&json::render(&record))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Verifies RQ-VER-021.
    #[test]
    fn names_the_litesvm_that_the_lock_file_pins() {
        let lock = include_str!("../../Cargo.lock");
        assert!(lock.contains(&format!(
            "name = \"litesvm\"\nversion = \"{LITESVM_VERSION}\"\n"
        )));
    }

    /// Verifies RQ-VER-021.
    #[test]
    fn records_the_environment_on_one_line_in_one_written_form() {
        let record = environment().to_string();
        assert!(record.starts_with(
            r#"{"runner":"litesvm-runner","litesvm":"0.18.4","feature_list_sha256":""#
        ));
        assert_eq!(
            record.len(),
            r#"{"runner":"litesvm-runner","litesvm":"0.18.4","feature_list_sha256":""}"#.len() + 64
        );
        assert_eq!(environment(), environment());
    }
}
