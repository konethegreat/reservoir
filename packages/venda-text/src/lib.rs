//! Tshivenda text normalization, folding, lexicon lookup and diacritic restoration.

pub mod fold;
pub mod lexicon;
pub mod normalize;
pub mod restore;
pub mod tokenize;

pub use fold::{fold, has_venda_letters, is_venda_letter};
pub use lexicon::{Lexicon, LexiconError};
pub use normalize::normalize;
pub use restore::{Restoration, restore};
pub use tokenize::{token_spans, tokens};
