use crate::normalize;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum G2pError {
    Empty,
    MultipleWords,
    UnknownLetter(char),
    NoVowel,
}

impl std::fmt::Display for G2pError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            G2pError::Empty => write!(formatter, "expected a word"),
            G2pError::MultipleWords => write!(formatter, "expected one word, got more than one"),
            G2pError::UnknownLetter(ch) => write!(formatter, "no pronunciation rule for `{ch}`"),
            G2pError::NoVowel => write!(formatter, "word has no vowel"),
        }
    }
}

impl std::error::Error for G2pError {}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Class {
    Vowel,
    Consonant,
}

const fn vowel(text: &'static str, phonemes: &'static [&'static str]) -> Grapheme {
    Grapheme {
        text,
        phonemes,
        class: Class::Vowel,
    }
}

const fn consonant(text: &'static str, phonemes: &'static [&'static str]) -> Grapheme {
    Grapheme {
        text,
        phonemes,
        class: Class::Consonant,
    }
}

pub struct Grapheme {
    pub text: &'static str,
    pub phonemes: &'static [&'static str],
    pub class: Class,
}

const VOWELS: &[Grapheme] = &[
    vowel("a", &["a"]),
    vowel("e", &["ɛ"]),
    vowel("i", &["i"]),
    vowel("o", &["ɔ"]),
    vowel("u", &["u"]),
];

const CONSONANTS: &[Grapheme] = &[
    consonant("thsh", &["tʃʰ"]),
    consonant("dzh", &["dʒ"]),
    consonant("khw", &["kʷʰ"]),
    consonant("pfh", &["p̪fʰ"]),
    consonant("ths", &["tsʰ"]),
    consonant("tsh", &["tʃʼ"]),
    consonant("tsw", &["tsʷ"]),
    consonant("dzw", &["dzʷ"]),
    consonant("ṱh", &["t̪ʰ"]),
    consonant("bv", &["b̪v"]),
    consonant("bw", &["bɣʷ"]),
    consonant("dz", &["dz"]),
    consonant("fh", &["ɸ"]),
    consonant("hw", &["hʷ"]),
    consonant("kh", &["kʰ"]),
    consonant("ng", &["ŋ", "ɡ"]),
    consonant("ny", &["ɲ"]),
    consonant("nz", &["n", "dz"]),
    consonant("ṅw", &["ŋʷ"]),
    consonant("pf", &["p̪f"]),
    consonant("ph", &["pʰ"]),
    consonant("sh", &["ʃ"]),
    consonant("sw", &["ʂ"]),
    consonant("th", &["tʰ"]),
    consonant("ts", &["tsʼ"]),
    consonant("ty", &["c"]),
    consonant("vh", &["β"]),
    consonant("xw", &["xʷ"]),
    consonant("zh", &["ʒ"]),
    consonant("zw", &["ʐ"]),
    consonant("b", &["b"]),
    consonant("d", &["d"]),
    consonant("f", &["f"]),
    consonant("g", &["ɡ"]),
    consonant("h", &["ɦ"]),
    consonant("j", &["j"]),
    consonant("k", &["kʼ"]),
    consonant("l", &["l"]),
    consonant("m", &["m"]),
    consonant("n", &["n"]),
    consonant("p", &["pʼ"]),
    consonant("r", &["ɾ"]),
    consonant("s", &["s"]),
    consonant("t", &["tʼ"]),
    consonant("v", &["v"]),
    consonant("w", &["w"]),
    consonant("x", &["x"]),
    consonant("y", &["j"]),
    consonant("z", &["z"]),
    consonant("ḓ", &["d̪"]),
    consonant("ḽ", &["l̪"]),
    consonant("ṋ", &["n̪"]),
    consonant("ṅ", &["ŋ"]),
    consonant("ṱ", &["t̪ʼ"]),
];

pub fn inventory() -> impl Iterator<Item = &'static Grapheme> {
    VOWELS.iter().chain(CONSONANTS)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pronunciation {
    pub phonemes: Vec<&'static str>,
    pub syllables: Vec<String>,
}

struct Syllable {
    onset: Vec<&'static str>,
    vowel: Option<&'static str>,
    coda: Vec<&'static str>,
}

impl Syllable {
    fn text(&self) -> String {
        let mut text = String::new();
        for token in self
            .onset
            .iter()
            .chain(self.vowel.iter())
            .chain(self.coda.iter())
        {
            text.push_str(token);
        }
        text
    }
}

fn is_plain_nasal(text: &str) -> bool {
    text == "m" || text == "n"
}

fn syllabic_mark(text: &str) -> &'static str {
    match text {
        "m" => "m̩",
        "n" => "n̩",
        _ => "",
    }
}

fn homorganic_nasal(following: &str) -> &'static str {
    match following {
        "b" | "p" | "ph" | "bv" | "pf" | "pfh" | "m" => "m",
        "ḓ" | "ṱ" | "ṱh" | "ṋ" | "ḽ" => "n̪",
        "k" | "kh" | "g" | "x" | "ṅ" => "ŋ",
        "ny" | "y" | "j" | "ty" => "ɲ",
        "f" | "v" | "fh" | "vh" => "ɱ",
        _ => "n",
    }
}

fn match_grapheme(word: &str) -> Option<&'static Grapheme> {
    inventory()
        .filter(|grapheme| word.starts_with(grapheme.text))
        .max_by_key(|grapheme| grapheme.text.len())
}

struct Unit {
    text: &'static str,
    phonemes: &'static [&'static str],
    is_vowel: bool,
}

fn segment(lowered: &str) -> Result<Vec<Unit>, G2pError> {
    let mut units = Vec::new();
    let mut rest = lowered;
    while !rest.is_empty() {
        let grapheme = match_grapheme(rest)
            .ok_or_else(|| G2pError::UnknownLetter(rest.chars().next().unwrap_or('?')))?;
        units.push(Unit {
            text: grapheme.text,
            phonemes: grapheme.phonemes,
            is_vowel: grapheme.class == Class::Vowel,
        });
        rest = &rest[grapheme.text.len()..];
    }

    for index in 0..units.len() {
        if units[index].text == "h" && units.get(index + 1).is_some_and(|next| next.text == "e") {
            units[index].phonemes = &["h"];
        }
    }

    Ok(units)
}

fn onset_phonemes(units: &[Unit], indices: &[usize]) -> Vec<&'static str> {
    let mut tokens = Vec::new();
    for (position, &index) in indices.iter().enumerate() {
        if position == 0 && indices.len() >= 2 && is_plain_nasal(units[index].text) {
            tokens.push(homorganic_nasal(units[indices[1]].text));
            continue;
        }
        tokens.extend(units[index].phonemes.iter().copied());
    }
    tokens
}

fn split_cluster(
    units: &[Unit],
    cluster: &[usize],
    at_word_start: bool,
) -> (Vec<&'static str>, Vec<&'static str>) {
    if cluster.is_empty() {
        return (Vec::new(), Vec::new());
    }
    if at_word_start {
        return (Vec::new(), onset_phonemes(units, cluster));
    }
    if cluster.len() >= 2 && is_plain_nasal(units[cluster[0]].text) {
        let mut onset = vec![homorganic_nasal(units[cluster[1]].text)];
        onset.extend(units[cluster[1]].phonemes.iter().copied());
        let coda = cluster[2..]
            .iter()
            .flat_map(|&index| units[index].phonemes.iter().copied())
            .collect();
        return (coda, onset);
    }
    let coda = cluster[..cluster.len() - 1]
        .iter()
        .flat_map(|&index| units[index].phonemes.iter().copied())
        .collect();
    (coda, onset_phonemes(units, &cluster[cluster.len() - 1..]))
}

pub fn pronounce(input: &str) -> Result<Pronunciation, G2pError> {
    let normalized = normalize(input);
    if normalized.is_empty() {
        return Err(G2pError::Empty);
    }
    if normalized.chars().any(char::is_whitespace) {
        return Err(G2pError::MultipleWords);
    }

    let lowered: String = normalized
        .chars()
        .flat_map(|ch| ch.to_lowercase())
        .collect();
    let units = segment(&lowered)?;

    let mut syllables: Vec<Syllable> = Vec::new();
    let mut pending: Vec<usize> = Vec::new();

    for (index, unit) in units.iter().enumerate() {
        if !unit.is_vowel {
            pending.push(index);
            continue;
        }

        let mut cluster = std::mem::take(&mut pending);
        while cluster.len() >= 2
            && is_plain_nasal(units[cluster[0]].text)
            && units[cluster[0]].text == units[cluster[1]].text
        {
            let mark = syllabic_mark(units[cluster[0]].text);
            syllables.push(Syllable {
                onset: Vec::new(),
                vowel: None,
                coda: vec![mark],
            });
            cluster.remove(0);
        }

        let at_word_start = syllables.is_empty();
        let (coda, onset) = split_cluster(&units, &cluster, at_word_start);
        if !coda.is_empty() {
            if let Some(previous) = syllables.last_mut() {
                previous.coda.extend(coda);
            }
        }
        syllables.push(Syllable {
            onset,
            vowel: Some(unit.phonemes[0]),
            coda: Vec::new(),
        });
    }

    if !pending.is_empty() {
        let coda: Vec<&'static str> = pending
            .iter()
            .flat_map(|&index| units[index].phonemes.iter().copied())
            .collect();
        match syllables.last_mut() {
            Some(previous) => previous.coda.extend(coda),
            None => return Err(G2pError::NoVowel),
        }
    }

    if syllables.iter().all(|syllable| syllable.vowel.is_none()) {
        return Err(G2pError::NoVowel);
    }

    let mut phonemes = Vec::new();
    for syllable in &syllables {
        phonemes.extend(syllable.onset.iter().copied());
        phonemes.extend(syllable.vowel.iter().copied());
        phonemes.extend(syllable.coda.iter().copied());
    }

    let syllables = syllables.iter().map(Syllable::text).collect();
    Ok(Pronunciation {
        phonemes,
        syllables,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn syllables(word: &str) -> Vec<String> {
        pronounce(word).expect("word should pronounce").syllables
    }

    fn phonemes(word: &str) -> Vec<&'static str> {
        pronounce(word).expect("word should pronounce").phonemes
    }

    #[test]
    fn splits_the_language_name() {
        assert_eq!(syllables("Tshivenḓa"), vec!["tʃʼi", "vɛ", "n̪d̪a"]);
    }

    #[test]
    fn keeps_prenasalized_onsets_together() {
        assert_eq!(syllables("Vhavenda"), vec!["βa", "vɛ", "nda"]);
        assert_eq!(syllables("Makhado"), vec!["ma", "kʰa", "dɔ"]);
    }

    #[test]
    fn marks_syllabic_nasals() {
        assert_eq!(syllables("mme"), vec!["m̩", "mɛ"]);
        assert_eq!(syllables("nnḓu"), vec!["n̩", "n̪d̪u"]);
    }

    #[test]
    fn splits_vowel_hiatus() {
        assert_eq!(syllables("aa"), vec!["a", "a"]);
    }

    #[test]
    fn reads_dental_and_aspirated_letters() {
        assert_eq!(phonemes("muṱa"), vec!["m", "u", "t̪ʼ", "a"]);
        assert_eq!(phonemes("vhathu"), vec!["β", "a", "tʰ", "u"]);
    }

    #[test]
    fn h_softens_before_e() {
        assert_eq!(phonemes("he"), vec!["h", "ɛ"]);
        assert_eq!(phonemes("ha"), vec!["ɦ", "a"]);
    }

    #[test]
    fn nasals_take_the_place_of_the_next_consonant() {
        assert_eq!(phonemes("nḓa"), vec!["n̪", "d̪", "a"]);
        assert_eq!(phonemes("nka"), vec!["ŋ", "kʼ", "a"]);
        assert_eq!(phonemes("nda"), vec!["n", "d", "a"]);
    }

    #[test]
    fn ignores_case() {
        assert_eq!(pronounce("TSHIVENḒA"), pronounce("tshivenḓa"));
    }

    #[test]
    fn rejects_foreign_and_unsupported_input() {
        assert_eq!(pronounce("capa"), Err(G2pError::UnknownLetter('c')));
        assert_eq!(pronounce("  "), Err(G2pError::Empty));
        assert_eq!(pronounce("ndi a"), Err(G2pError::MultipleWords));
        assert_eq!(pronounce("b"), Err(G2pError::NoVowel));
    }
}
