//! What seam S7 fixes for a case's module (`docs/seams/cases.md`): how many declarations it holds and the names of
//! its claims, worked out from the case alone. It restates the seam apart from the writer, on purpose, so that the
//! conformance command holds each module that `AnTT` checked to what the reader expects, not to what was written.

use crate::case::{Case, Expected};

/// The claims of a serialized case, in the order of its module.
const SERIALIZED_CLAIMS: [&str; 5] = ["allowed", "hashed", "regions", "addresses", "holds_data"];

/// What seam S7 fixes for the module of one case.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CaseDeclarations {
    /// How many declarations the module holds.
    pub count: usize,
    /// The names of its claims, the twins' among them, in the order of the module.
    pub claims: Vec<String>,
}

/// What seam S7 fixes for a case's module: for each account its data and itself, then `case` and its claims, and
/// for a serialized case `layout` and each twin whose condition holds, as a value and a claim.
#[must_use]
pub fn case_declarations(case: &Case) -> CaseDeclarations {
    let accounts = case.accounts().len();
    let values = 2 * accounts + 1;
    let Expected::Serialized(layout) = case.expected() else {
        return CaseDeclarations {
            count: values + 1,
            claims: vec!["allowed".to_owned()],
        };
    };
    let names_data = case
        .instruction_accounts()
        .iter()
        .any(|entry| !case.account_of(entry).data.is_empty());
    let twins: Vec<&str> = [
        ("twin_index_past_accounts", true),
        ("twin_owner_of_31_bytes", accounts > 0),
        ("twin_lamports_past_u64", accounts > 0),
        ("twin_data_byte_past_255", accounts > 0),
        ("twin_instruction_byte_past_255", true),
        ("twin_program_not_an_account", true),
        ("twin_hash_off_by_one", true),
        ("twin_region_off_by_one", !layout.regions.is_empty()),
        (
            "twin_address_off_by_one",
            !layout.account_addresses.is_empty(),
        ),
        ("twin_data_off_by_one", names_data),
    ]
    .into_iter()
    .filter_map(|(twin, written)| written.then_some(twin))
    .collect();
    let mut claims: Vec<String> = SERIALIZED_CLAIMS.map(str::to_owned).to_vec();
    claims.extend(twins.iter().map(|twin| format!("{twin}_refused")));
    CaseDeclarations {
        count: values + 1 + SERIALIZED_CLAIMS.len() + 2 * twins.len(),
        claims,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::case_module::case_module;
    use crate::case_module::tests::{failing_example, naming, serialized_example};
    use crate::folder::Vector;

    /// The declarations that the writer wrote, and the names of the claims among them.
    fn written(vector: &Vector) -> CaseDeclarations {
        let text = case_module(vector);
        let declared: Vec<&str> = text
            .lines()
            .filter(|line| line.starts_with("abbrev pub ") || line.starts_with("pub "))
            .collect();
        CaseDeclarations {
            count: declared.len(),
            claims: declared
                .iter()
                .filter_map(|line| line.strip_prefix("pub ")?.split_once(" : "))
                .map(|(claim, _)| claim.to_owned())
                .collect(),
        }
    }

    /// Verifies RQ-VER-060.
    #[test]
    fn counts_what_antt_admitted_of_the_seams_examples() {
        let serialized = case_declarations(serialized_example().case());
        assert_eq!(serialized.count, 31);
        assert_eq!(serialized.claims.len(), 15);
        assert_eq!(serialized.claims[0], "allowed");
        assert_eq!(serialized.claims[14], "twin_data_off_by_one_refused");
        assert_eq!(
            case_declarations(failing_example().case()),
            CaseDeclarations {
                count: 4,
                claims: vec!["allowed".to_owned()],
            }
        );
    }

    /// Verifies RQ-VER-060.
    #[test]
    fn lists_what_the_writer_writes_whatever_the_case_holds() {
        let mut variants = vec![
            serialized_example(),
            failing_example(),
            naming(&[2, 2]),
            naming(&[1, 0]),
        ];
        let mut bare = serialized_example();
        bare.case.accounts.truncate(1);
        bare.case.instruction_accounts.clear();
        variants.push(bare.clone());
        if let Expected::Serialized(layout) = &mut bare.case.expected {
            layout.regions.clear();
            layout.account_addresses.clear();
        }
        bare.case.accounts.clear();
        variants.push(bare);
        let mut without_data = serialized_example();
        without_data.case.accounts[0].data.clear();
        variants.push(without_data);
        for vector in &variants {
            assert_eq!(
                case_declarations(vector.case()),
                written(vector),
                "{vector:?}"
            );
        }
    }
}
