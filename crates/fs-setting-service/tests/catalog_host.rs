//! The shipped `catalog/commands.json` is one the host accepts: without `access`, `help` and `contract_version` the host
//! refuses the whole command set of the installed module.
//!
//! Pattern: Contract test. The command part is read with the reader of the contract (`fs_kernel_module::read_commands`), which the
//! host uses too. The host's REGISTRY reader (`fs_starter_host::registry::parse`) is stricter and lives in the host, which
//! depends on crates of this repository: what it demands is therefore said again here, until it moves into the contract.

use fs_kernel_module::{Access, CommandKind, ModuleCatalog, declaration};
use serde_json::Value;

const SHIPPED: &str = include_str!("../../../catalog/commands.json");
const EN: &str = include_str!("../../../texts/en.mf2");
const DE: &str = include_str!("../../../texts/de.mf2");
const FORMS: &str = include_str!("../../../catalog/forms.json");
/// The words of a field type the host reads (`fs_starter_host::sources::declared`); any other word refuses the module.
const FIELD_WORDS: [&str; 11] = [
    "text",
    "email",
    "number",
    "bool",
    "date",
    "date-time",
    "choice",
    "reference",
    "keywords",
    "link",
    "image",
];

fn text<'a>(at: &'a Value, path: &str) -> &'a str {
    let found = at.pointer(path).and_then(Value::as_str);
    found
        .filter(|t| !t.trim().is_empty())
        .unwrap_or_else(|| panic!("catalog/commands.json: no text at {path}"))
}

/// What a command may do is a statement about security: it changes only on purpose.
#[test]
fn every_command_says_what_it_does_to_the_data() {
    let commands = ModuleCatalog::parse(SHIPPED)
        .map(|catalog| catalog.declared_commands(|_| CommandKind::Record))
        .unwrap();
    declaration(&commands).unwrap();
    // The door refuses every bot and run; the declaration says the same, so no listing offers these to a bot.
    assert!(commands.iter().all(|c| c.human_only));
    let said: Vec<_> = commands
        .iter()
        .map(|c| (c.key.to_string(), c.access.clone()))
        .collect();
    assert_eq!(
        said,
        [
            (fs_settings_rpc::SET.to_owned(), Some(Access::Write)),
            (fs_settings_rpc::RESET.to_owned(), Some(Access::Delete)),
        ]
    );
}

#[test]
fn the_registry_of_the_host_finds_everything_it_demands() {
    let file: Value = serde_json::from_str(SHIPPED).unwrap();
    assert_eq!(text(&file, "/module"), "settings");
    assert_eq!(text(&file, "/contract"), "settings");
    assert_eq!(text(&file, "/scope"), "own-contract");
    // The forms of the programs need `settings@>=0.1, <0.2`.
    let contract: Vec<u64> = text(&file, "/contract_version")
        .split('.')
        .map(|part| part.parse().unwrap())
        .collect();
    assert!(matches!(contract[..], [0, 1, _]), "{contract:?}");
    for command in file["commands"].as_array().unwrap() {
        let key = text(command, "/capability");
        assert!(fs_kernel_interfaces::capabilities::is_known(key), "{key}");
        // The help is a topic and the NAME of a text; the words stand in `texts/en.mf2` and `texts/de.mf2`, one line each.
        for path in ["/help/topic", "/help/text", "/label"] {
            text(command, path);
        }
        for words in [EN, DE] {
            for path in ["/help/text", "/label"] {
                let name = text(command, path);
                assert!(
                    words
                        .lines()
                        .any(|line| line.starts_with(&format!("{name} = "))),
                    "no text {name}"
                );
            }
        }
    }
}

#[test]
fn every_field_of_a_form_has_a_type_the_host_reads() {
    let forms: Value = serde_json::from_str(FORMS).unwrap();
    for form in forms.as_array().unwrap() {
        for (name, word) in form["fields"].as_object().unwrap() {
            let word = word.as_str().unwrap();
            assert!(FIELD_WORDS.contains(&word), "{name}: {word}");
        }
    }
}
