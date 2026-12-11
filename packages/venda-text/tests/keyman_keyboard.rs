use std::path::PathBuf;

use serde::Deserialize;

#[derive(Deserialize)]
struct KeyMap {
    letters: Vec<Letter>,
}

#[derive(Deserialize)]
struct Letter {
    lower: String,
    upper: String,
    base: String,
    mark_name: String,
}

struct Rule {
    left: String,
    output: char,
}

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
}

fn only_char(value: &str) -> char {
    let mut chars = value.chars();
    let ch = chars.next().expect("value should hold one character");
    assert!(
        chars.next().is_none(),
        "value should hold exactly one character: {value}"
    );
    ch
}

fn load_contract() -> KeyMap {
    let raw = std::fs::read_to_string(
        repo_root()
            .join("data")
            .join("keymap")
            .join("tshivenda.json"),
    )
    .expect("key map should be readable");
    serde_json::from_str(&raw).expect("key map should be valid JSON")
}

fn load_source() -> String {
    std::fs::read_to_string(
        repo_root()
            .join("keyboards")
            .join("keyman")
            .join("source")
            .join("tshivenda.kmn"),
    )
    .expect("keyboard source should be readable")
}

fn load_visual_keyboard() -> String {
    std::fs::read_to_string(
        repo_root()
            .join("keyboards")
            .join("keyman")
            .join("source")
            .join("tshivenda.kvks"),
    )
    .expect("visual keyboard should be readable")
}

fn layer_keys(visual_keyboard: &str, shift: &str) -> Vec<(String, String)> {
    let mut layer = String::new();
    let mut keys = Vec::new();
    for line in visual_keyboard.lines() {
        let line = line.trim();
        if let Some(rest) = line.strip_prefix("<layer shift=\"") {
            layer = rest.split('"').next().unwrap_or_default().to_string();
        } else if line.starts_with("</layer>") {
            layer.clear();
        } else if let Some(rest) = line.strip_prefix("<key vkey=\"") {
            if layer != shift {
                continue;
            }
            let vkey = rest.split('"').next().unwrap_or_default().to_string();
            let value = line
                .split_once('>')
                .and_then(|(_, tail)| tail.split_once('<'))
                .map(|(value, _)| value.to_string())
                .expect("key element should wrap its character");
            keys.push((vkey, value));
        }
    }
    keys
}

fn quoted_output(right: &str) -> Option<char> {
    let inner = right.strip_prefix('\'')?.strip_suffix('\'')?;
    let mut chars = inner.chars();
    let ch = chars.next()?;
    if chars.next().is_none() {
        Some(ch)
    } else {
        None
    }
}

fn load_rules() -> Vec<Rule> {
    load_source()
        .lines()
        .filter_map(|line| {
            let line = line.trim();
            if line.is_empty() || line.starts_with('c') {
                return None;
            }
            let (left, right) = line.split_once('>')?;
            let output = quoted_output(right.trim())?;
            Some(Rule {
                left: left.trim().to_string(),
                output,
            })
        })
        .collect()
}

fn rule_for(rules: &[Rule], ch: char) -> &Rule {
    let mut matches = rules.iter().filter(|rule| rule.output == ch);
    let rule = matches
        .next()
        .unwrap_or_else(|| panic!("keyboard should output {ch}"));
    assert!(
        matches.next().is_none(),
        "keyboard should output {ch} from exactly one rule"
    );
    rule
}

fn is_dot_above(letter: &Letter) -> bool {
    letter.mark_name == "COMBINING DOT ABOVE"
}

#[test]
fn keyman_outputs_every_contract_character_once() {
    let contract = load_contract();
    let rules = load_rules();
    assert_eq!(rules.len(), contract.letters.len() * 2);

    for letter in &contract.letters {
        for value in [&letter.lower, &letter.upper] {
            let ch = only_char(value);
            assert_eq!(
                rules.iter().filter(|rule| rule.output == ch).count(),
                1,
                "{} should have exactly one rule",
                value
            );
        }
    }
}

#[test]
fn keyman_uses_altgr_for_the_circumflex_letters() {
    let contract = load_contract();
    let rules = load_rules();

    for letter in contract
        .letters
        .iter()
        .filter(|letter| !is_dot_above(letter))
    {
        let base = letter.base.to_uppercase();
        let lower = only_char(&letter.lower);
        let upper = only_char(&letter.upper);

        assert_eq!(
            rule_for(&rules, lower).left,
            format!("+ [RALT K_{base}]"),
            "{} should sit on Right Alt plus {base}",
            letter.lower
        );
        assert_eq!(
            rule_for(&rules, upper).left,
            format!("+ [RALT SHIFT K_{base}]"),
            "{} should sit on Right Alt plus Shift plus {base}",
            letter.upper
        );
    }
}

#[test]
fn keyman_puts_the_dot_above_behind_a_deadkey() {
    let contract = load_contract();
    let rules = load_rules();
    let letter = contract
        .letters
        .iter()
        .find(|letter| is_dot_above(letter))
        .expect("contract should include the dot above letter");

    assert_eq!(
        rule_for(&rules, only_char(&letter.lower)).left,
        "dk(dotabove) + [K_N]"
    );
    assert_eq!(
        rule_for(&rules, only_char(&letter.upper)).left,
        "dk(dotabove) + [SHIFT K_N]"
    );
    assert!(
        load_source().contains("+ [RALT K_QUOTE] > dk(dotabove)"),
        "the deadkey should be reachable from Right Alt plus apostrophe"
    );
}

#[test]
fn keyman_never_captures_plain_keys() {
    for rule in load_rules() {
        if rule.left.starts_with("+ [") {
            assert!(
                rule.left.contains("RALT"),
                "rule {} should require Right Alt",
                rule.left
            );
        }
    }
}

#[test]
fn keyman_visual_keyboard_shows_every_letter() {
    let contract = load_contract();
    let visual_keyboard = load_visual_keyboard();
    let right_alt = layer_keys(&visual_keyboard, "RA");
    let right_alt_shift = layer_keys(&visual_keyboard, "SRA");

    assert_eq!(right_alt.len(), 5);
    assert_eq!(right_alt_shift.len(), 4);

    for letter in contract
        .letters
        .iter()
        .filter(|letter| !is_dot_above(letter))
    {
        let base = letter.base.to_uppercase();
        assert!(
            right_alt
                .iter()
                .any(|(key, value)| key == &format!("K_{base}") && value == &letter.lower),
            "visual keyboard should show {} on Right Alt plus {base}",
            letter.lower
        );
        assert!(
            right_alt_shift
                .iter()
                .any(|(key, value)| key == &format!("K_{base}") && value == &letter.upper),
            "visual keyboard should show {} on Right Alt plus Shift plus {base}",
            letter.upper
        );
    }

    let placeholder = "\u{25CC}\u{0307}";
    assert!(
        right_alt
            .iter()
            .any(|(key, value)| key == "K_QUOTE" && value == placeholder),
        "visual keyboard should mark the deadkey on Right Alt plus apostrophe"
    );
    for (_, value) in right_alt.iter().chain(right_alt_shift.iter()) {
        assert!(
            value == placeholder
                || contract
                    .letters
                    .iter()
                    .any(|letter| &letter.lower == value || &letter.upper == value),
            "visual keyboard should only show contract letters or the deadkey mark, found {value}"
        );
    }
}
