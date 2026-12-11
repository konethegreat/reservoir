use std::io::{self, Read};
use std::process::ExitCode;

use venda_text::{Lexicon, fold, normalize, pronounce, restore};

fn main() -> ExitCode {
    match run(std::env::args().skip(1).collect()) {
        Ok(code) => ExitCode::from(code),
        Err(message) => {
            eprintln!("error: {message}");
            ExitCode::from(2)
        }
    }
}

fn run(args: Vec<String>) -> Result<u8, String> {
    let Some(command) = args.first() else {
        print!("{}", usage());
        return Ok(0);
    };

    match command.as_str() {
        "help" | "--help" | "-h" => {
            print!("{}", usage());
            Ok(0)
        }
        "version" | "--version" | "-V" => {
            println!("{}", env!("CARGO_PKG_VERSION"));
            Ok(0)
        }
        "normalize" => {
            let text = read_text(&args[1..])?;
            println!("{}", normalize(&text));
            Ok(0)
        }
        "fold" => {
            let text = read_text(&args[1..])?;
            println!("{}", fold(&text));
            Ok(0)
        }
        "phonemes" => {
            let text = read_text(&args[1..])?;
            let result = pronounce(&text).map_err(|error| error.to_string())?;
            println!("{}", result.phonemes.join(" "));
            Ok(0)
        }
        "syllables" => {
            let text = read_text(&args[1..])?;
            let result = pronounce(&text).map_err(|error| error.to_string())?;
            println!("{}", result.syllables.join("-"));
            Ok(0)
        }
        "check" => {
            let (path, text) = split_lexicon_args(&args[1..])?;
            let lexicon = Lexicon::from_path(path).map_err(|error| error.to_string())?;
            let word = single_word(&text)?;
            if lexicon.contains(&word) {
                println!("ok");
                Ok(0)
            } else {
                println!("unknown");
                Ok(1)
            }
        }
        "suggest" => {
            let (path, text) = split_lexicon_args(&args[1..])?;
            let lexicon = Lexicon::from_path(path).map_err(|error| error.to_string())?;
            let word = single_word(&text)?;
            for (_, candidate) in lexicon.suggest(&word, 2) {
                println!("{candidate}");
            }
            Ok(0)
        }
        "restore" => {
            let (path, text) = split_lexicon_args(&args[1..])?;
            let lexicon = Lexicon::from_path(path).map_err(|error| error.to_string())?;
            let result = restore(&text, &lexicon);
            println!("{}", result.text);
            if result.replaced > 0 || !result.ambiguous.is_empty() || !result.unknown.is_empty() {
                eprintln!(
                    "replaced {}, ambiguous {}, unknown {}",
                    result.replaced,
                    result.ambiguous.len(),
                    result.unknown.len()
                );
            }
            Ok(0)
        }
        other => Err(format!("unknown command `{other}`\n\n{}", usage())),
    }
}

fn usage() -> String {
    let template = r#"venda-text {version}

Usage:
  venda-text normalize <text>
  venda-text fold <text>
  venda-text phonemes <word>
  venda-text syllables <word>
  venda-text check --lexicon <file> <word>
  venda-text suggest --lexicon <file> <word>
  venda-text restore --lexicon <file> <text>

Reads text from stdin when no text argument is given.
"#;
    template.replace("{version}", env!("CARGO_PKG_VERSION"))
}

fn read_text(args: &[String]) -> Result<String, String> {
    if args.is_empty() {
        let mut text = String::new();
        io::stdin()
            .read_to_string(&mut text)
            .map_err(|error| error.to_string())?;
        return Ok(text);
    }
    Ok(args.join(" "))
}

fn split_lexicon_args(args: &[String]) -> Result<(&str, String), String> {
    let Some(position) = args.iter().position(|arg| arg == "--lexicon") else {
        return Err("missing --lexicon <file>".to_string());
    };
    let Some(path) = args.get(position + 1) else {
        return Err("missing value after --lexicon".to_string());
    };
    let text_args: Vec<String> = args
        .iter()
        .enumerate()
        .filter_map(|(index, arg)| {
            if index != position && index != position + 1 {
                Some(arg.clone())
            } else {
                None
            }
        })
        .collect();
    let text = read_text(&text_args)?;
    Ok((path.as_str(), text))
}

fn single_word(text: &str) -> Result<String, String> {
    let normalized = normalize(text);
    if normalized.is_empty() {
        return Err("expected one word".to_string());
    }
    if normalized.chars().any(char::is_whitespace) {
        return Err("expected one word, got more than one".to_string());
    }
    Ok(normalized)
}
