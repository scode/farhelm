//! The resource bounds in the crate's CONTRACT.md against the constants the
//! code uses.
//!
//! The bounds are part of the permanent contract (R-44FSA, R-D5JYH): a
//! client has to know what every host it may meet accepts, and a running
//! host keeps the bounds it was built with for as long as its agent lives.
//! So the table in CONTRACT.md is the specification, and the constants in
//! `protocol` must say the same thing. Reading the table out of CONTRACT.md
//! itself, rather than restating the values here, means neither can change
//! without the other.
//!
//! Only the frozen bounds are checked. The tunables in `src/tunables.rs`
//! are not contract (R-WK4CM); their own compile-time assertions hold them
//! to the guarantees the contract states.
//!
//! Mirrors `crates/terminal-host/tests/spec_bounds.rs`, whose parser it
//! repeats rather than shares: the two crates depend on nothing of each
//! other outside the shared-frame tests (R-TTX9Q), and this table holds
//! only byte counts.

use agent_host::protocol;

/// The CONTRACT.md this crate ships with: the text both tests read.
const CONTRACT: &str = include_str!("../CONTRACT.md");

/// Parse a table value into a byte count: a sum of terms such as `16 MiB`,
/// `64 KiB` or `1 GiB`, joined by ` + `.
///
/// Panics, naming the value, on anything else. The table holds only byte
/// counts today, so a row in another form (a count, a time) is a change to
/// the contract this test has to learn about rather than skip.
fn parse_bytes(value: &str) -> u64 {
    value
        .split(" + ")
        .map(|term| {
            let (number, unit) = term
                .split_once(' ')
                .unwrap_or_else(|| panic!("no unit in {value:?}"));
            let number: u64 = number
                .parse()
                .unwrap_or_else(|_| panic!("no number in {value:?}"));
            number
                * match unit {
                    "bytes" => 1,
                    "KiB" => 1024,
                    "MiB" => 1024 * 1024,
                    "GiB" => 1024 * 1024 * 1024,
                    _ => panic!("unknown unit in {value:?}"),
                }
        })
        .sum()
}

/// The table under CONTRACT.md's "R-44FSA: Resource bounds" heading, as
/// (constant name, value) rows in the order the table lists them.
///
/// The section runs from that heading to the next rule's heading; only
/// lines that start a row with a backquoted constant name count, which
/// leaves out the header and separator rows and the prose below the table.
fn contract_table() -> Vec<(String, String)> {
    let section = CONTRACT
        .split("\n### R-44FSA: Resource bounds\n")
        .nth(1)
        .expect("CONTRACT.md has an R-44FSA: Resource bounds section");
    let section = section.split("\n### ").next().unwrap_or(section);
    section
        .lines()
        .filter(|line| line.starts_with("| `"))
        .map(|line| {
            let cells: Vec<&str> = line.split('|').map(str::trim).collect();
            (cells[1].trim_matches('`').to_owned(), cells[2].to_owned())
        })
        .collect()
}

/// Every bound in CONTRACT.md's resource table has exactly the value the
/// code uses, and every frozen bound the code exports is in the table, in
/// the same order.
///
/// Why: these limits are what a client may rely on from every version-1
/// host, and a host built with a different value stays running for as long
/// as its agent does; a change to either side alone is the silent drift the
/// crate's change policy exists to stop. Spec: CONTRACT.md, R-44FSA and
/// R-D5JYH.
#[test]
fn the_resource_bounds_in_contract_md_are_the_ones_the_code_uses() {
    let code = [
        ("MAX_FRAME", protocol::MAX_FRAME as u64),
        ("MAX_SPEC", protocol::MAX_SPEC as u64),
        ("MAX_CHECKPOINT", protocol::MAX_CHECKPOINT as u64),
        ("MAX_TAG", protocol::MAX_TAG as u64),
        ("MIN_JOURNAL_CAP", protocol::MIN_JOURNAL_CAP),
        ("MAX_JOURNAL_CAP", protocol::MAX_JOURNAL_CAP),
        ("MAX_INPUT", protocol::MAX_INPUT as u64),
        ("MAX_OUTPUT_CHUNK", protocol::MAX_OUTPUT_CHUNK as u64),
    ];
    let table = contract_table();
    assert_eq!(
        table
            .iter()
            .map(|(name, _)| name.as_str())
            .collect::<Vec<_>>(),
        code.iter().map(|(name, _)| *name).collect::<Vec<_>>(),
        "CONTRACT.md's table and this test list the same bounds, in the same order"
    );
    for ((name, value), (_, expected)) in table.iter().zip(&code) {
        assert_eq!(
            parse_bytes(value),
            *expected,
            "{name}: CONTRACT.md says {value}"
        );
    }
}

/// The bound stated with a message definition rather than in the table: an
/// `Error` message's length.
///
/// Why: as for the table, a client relies on it from every host, and the
/// `Error` layout is frozen across every version (R-6Z86Z). Spec:
/// CONTRACT.md's `Error` row ("at most 1024 bytes of UTF-8 text") and
/// R-BEYC2.
#[test]
fn the_error_message_bound_in_contract_md_is_the_one_the_code_uses() {
    let stated = format!(
        "`message` bytes (at most {} bytes of UTF-8 text)",
        protocol::MAX_ERROR_MESSAGE
    );
    assert!(
        CONTRACT.contains(&stated),
        "CONTRACT.md's Error row states {stated:?}"
    );
}

/// The parser reads every unit and sum the table uses, and refuses a value
/// it cannot read rather than skipping it.
///
/// Why: the table test is only as good as its parser; one that misread
/// `16 MiB + 64 KiB` as `16 MiB`, or that turned an unknown form into zero,
/// would let a real mismatch pass.
#[test]
fn the_parser_reads_the_tables_forms_and_refuses_others() {
    assert_eq!(parse_bytes("64 bytes"), 64);
    assert_eq!(parse_bytes("4 KiB"), 4 * 1024);
    assert_eq!(parse_bytes("1 GiB"), 1024 * 1024 * 1024);
    assert_eq!(parse_bytes("16 MiB + 64 KiB"), 16 * 1024 * 1024 + 64 * 1024);
    for refused in ["5 seconds", "8", "1 TiB"] {
        assert!(
            std::panic::catch_unwind(|| parse_bytes(refused)).is_err(),
            "{refused:?} is refused"
        );
    }
}
