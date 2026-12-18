//! The counts that the reader prints for a folder of vectors: how many it read and refused, what
//! the read cases hold, and how many lay out as Agave's source says under each set of flag rules.

use crate::case::{Case, Expected, Feature};
use crate::rebuild::{self, NotRebuilt, Rules};
use solana_sdk_ids::{bpf_loader, bpf_loader_deprecated, bpf_loader_upgradeable};
use std::collections::BTreeMap;

/// The flag rules each count of agreeing layouts is made under, in the order they print.
const RULE_SETS: [(&str, Rules); 4] = [
    ("with both flag rules", Rules::VALIDATOR),
    (
        "without ORing a repeated account's flags",
        Rules {
            or_repeated_flags: false,
            demote_program: true,
        },
    ),
    (
        "without demoting the program's own account",
        Rules {
            or_repeated_flags: true,
            demote_program: false,
        },
    ),
    (
        "with neither flag rule",
        Rules {
            or_repeated_flags: false,
            demote_program: false,
        },
    ),
];

/// What a reader has seen so far.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Tally {
    refusals: Vec<(String, String)>,
    refused_by_kind: BTreeMap<&'static str, usize>,
    read: usize,
    by_owner: BTreeMap<&'static str, usize>,
    by_feature: BTreeMap<Feature, usize>,
    expecting_failure: usize,
    with_repeated_account: usize,
    passing_program_writable: usize,
    agreeing: [usize; RULE_SETS.len()],
    not_rebuilt: BTreeMap<&'static str, usize>,
}

impl Tally {
    /// Counts a case that was read.
    pub fn add_read(&mut self, case: &Case) {
        self.read += 1;
        *self.by_owner.entry(owner_name(case)).or_default() += 1;
        for feature in Feature::ALL {
            if case.enables(feature) {
                *self.by_feature.entry(feature).or_default() += 1;
            }
        }
        self.expecting_failure += usize::from(*case.expected() == Expected::Fails);
        self.with_repeated_account += usize::from(has_repeated_account(case));
        self.passing_program_writable += usize::from(passes_program_writable(case));
        for (count, (_, rules)) in self.agreeing.iter_mut().zip(RULE_SETS) {
            match rebuild::agrees(case, rules) {
                Ok(agrees) => *count += usize::from(agrees),
                Err(reason) if rules == Rules::VALIDATOR => {
                    *self
                        .not_rebuilt
                        .entry(not_rebuilt_name(reason))
                        .or_default() += 1;
                }
                Err(_) => {}
            }
        }
    }

    /// Counts a vector that was refused, under its kind of refusal, and keeps the reason.
    pub fn add_refused(&mut self, name: &str, kind: &'static str, reason: &str) {
        self.refusals.push((name.to_owned(), reason.to_owned()));
        *self.refused_by_kind.entry(kind).or_default() += 1;
    }

    /// The report: one line for each refused vector, in the order they were added, then the counts.
    #[must_use]
    pub fn render(&self) -> String {
        let refused = self.refusals.len();
        let mut lines: Vec<String> = self
            .refusals
            .iter()
            .map(|(name, reason)| format!("refused {name}: {reason}"))
            .collect();
        lines.push(format!("vectors: {}", self.read + refused));
        lines.push(format!("read: {}", self.read));
        lines.push(format!("refused: {refused}"));
        lines.extend(
            self.refused_by_kind
                .iter()
                .map(|(kind, count)| format!("refused as {kind}: {count}")),
        );
        lines.extend(OWNER_NAMES.map(|name| format!("{name}: {}", count(&self.by_owner, &name))));
        lines.extend(Feature::ALL.map(|feature| {
            format!(
                "with {}: {}",
                feature.name(),
                count(&self.by_feature, &feature)
            )
        }));
        lines.push(format!(
            "expecting serialization to fail: {}",
            self.expecting_failure
        ));
        lines.push(format!(
            "with an account passed twice: {}",
            self.with_repeated_account
        ));
        lines.push(format!(
            "passing the program's own account writable: {}",
            self.passing_program_writable
        ));
        for ((label, _), agreeing) in RULE_SETS.iter().zip(self.agreeing) {
            lines.push(format!(
                "laid out as Agave's source says, {label}: {agreeing}"
            ));
        }
        lines.extend(
            NOT_REBUILT_NAMES
                .map(|name| format!("not laid out, {name}: {}", count(&self.not_rebuilt, &name))),
        );
        lines.join("\n") + "\n"
    }
}

const OWNER_NAMES: [&str; 5] = [
    "program owned by BPFLoader1111111111111111111111111111111111",
    "program owned by BPFLoader2111111111111111111111111111111111",
    "program owned by BPFLoaderUpgradeab1e11111111111111111111111",
    "program owned by another account",
    "no program account",
];

fn owner_name(case: &Case) -> &'static str {
    match case.program_account().map(|account| account.owner) {
        Some(owner) if owner == bpf_loader_deprecated::ID => OWNER_NAMES[0],
        Some(owner) if owner == bpf_loader::ID => OWNER_NAMES[1],
        Some(owner) if owner == bpf_loader_upgradeable::ID => OWNER_NAMES[2],
        Some(_) => OWNER_NAMES[3],
        None => OWNER_NAMES[4],
    }
}

const NOT_REBUILT_NAMES: [&str; 4] = [
    "as serialization is expected to fail",
    "as an address-space feature is off",
    "as no account holds the program",
    "as there are more than 255 instruction accounts",
];

fn not_rebuilt_name(reason: NotRebuilt) -> &'static str {
    match reason {
        NotRebuilt::ExpectsFailure => NOT_REBUILT_NAMES[0],
        NotRebuilt::OtherAddressSpace => NOT_REBUILT_NAMES[1],
        NotRebuilt::NoProgramAccount => NOT_REBUILT_NAMES[2],
        NotRebuilt::TooManyAccounts => NOT_REBUILT_NAMES[3],
    }
}

fn has_repeated_account(case: &Case) -> bool {
    let accounts = case.instruction_accounts();
    accounts.iter().enumerate().any(|(position, account)| {
        accounts[..position]
            .iter()
            .any(|earlier| earlier.account_index() == account.account_index())
    })
}

fn passes_program_writable(case: &Case) -> bool {
    case.instruction_accounts()
        .iter()
        .any(|account| account.is_writable && case.account_of(account).address == case.program_id())
}

fn count<K: Ord>(counts: &BTreeMap<K, usize>, key: &K) -> usize {
    counts.get(key).copied().unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fixtures::{account, case, key};

    fn line<'a>(report: &'a str, start: &str) -> &'a str {
        report.lines().find(|line| line.starts_with(start)).unwrap()
    }

    /// Verifies RQ-VER-025.
    #[test]
    fn prints_each_refusal_first_then_every_count() {
        let mut tally = Tally::default();
        tally.add_refused("b.fix", "not Protobuf", "not Protobuf: the bytes end");
        tally.add_refused("a.fix", "not Protobuf", "not Protobuf: again");
        let report = tally.render();
        let mut lines = report.lines();
        assert_eq!(
            lines.next(),
            Some("refused b.fix: not Protobuf: the bytes end")
        );
        assert_eq!(lines.next(), Some("refused a.fix: not Protobuf: again"));
        assert_eq!(lines.next(), Some("vectors: 2"));
        assert_eq!(line(&report, "refused as "), "refused as not Protobuf: 2");
        assert_eq!(
            report.lines().count(),
            2 + 4 + OWNER_NAMES.len() + 3 + 3 + 4 + 4
        );
        assert!(report.ends_with("more than 255 instruction accounts: 0\n"));
    }

    /// Verifies RQ-VER-025.
    #[test]
    fn counts_owners_features_repeats_and_a_writable_program() {
        let mut tally = Tally::default();
        let accounts = vec![
            account(1, bpf_loader_deprecated::ID, 0),
            account(2, key(1), 0),
        ];
        tally.add_read(&case(
            accounts,
            &[(1, false, false), (1, true, false), (0, false, true)],
            0,
        ));
        tally.add_read(&case(vec![account(3, key(1), 0)], &[], 0));
        let report = tally.render();
        assert_eq!(line(&report, "read: "), "read: 2");
        assert_eq!(
            line(&report, OWNER_NAMES[0]),
            format!("{}: 1", OWNER_NAMES[0])
        );
        assert_eq!(
            line(&report, OWNER_NAMES[4]),
            format!("{}: 1", OWNER_NAMES[4])
        );
        assert_eq!(
            line(&report, "with account_data_direct_mapping: "),
            "with account_data_direct_mapping: 2"
        );
        assert_eq!(
            line(&report, "with an account passed twice: "),
            "with an account passed twice: 1"
        );
        assert_eq!(
            line(&report, "passing the program's own"),
            "passing the program's own account writable: 1"
        );
        assert_eq!(
            line(&report, "expecting serialization to fail: "),
            "expecting serialization to fail: 2"
        );
        let not_laid_out = format!("not laid out, {}: 2", NOT_REBUILT_NAMES[0]);
        assert_eq!(
            line(&report, "not laid out, as serialization"),
            not_laid_out
        );
    }

    /// Verifies RQ-VER-025.
    #[test]
    fn counts_a_layout_that_agrees_under_each_set_of_rules() {
        let accounts = vec![account(1, bpf_loader::ID, 0), account(2, key(3), 4)];
        let mut agreeing = case(accounts, &[(1, false, false), (0, false, true)], 2);
        let demoted = rebuild::layout(&agreeing, Rules::VALIDATOR).unwrap();
        agreeing.expected = Expected::Serialized(demoted);
        let mut tally = Tally::default();
        tally.add_read(&agreeing);
        let report = tally.render();
        let laid_out = |label: &str| {
            line(
                &report,
                &format!("laid out as Agave's source says, {label}: "),
            )
            .to_owned()
        };
        assert!(laid_out("with both flag rules").ends_with(": 1"));
        assert!(laid_out("without ORing a repeated account's flags").ends_with(": 1"));
        assert!(laid_out("without demoting the program's own account").ends_with(": 0"));
        assert!(laid_out("with neither flag rule").ends_with(": 0"));
    }
}
