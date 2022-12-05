//! Miscellaneous utilities
pub mod bnfparser;
pub mod bnfgenerator;

pub fn tokenizer(input: String, separator: char) -> Vec<String> {
    let mut char_indices = input.char_indices().peekable();
    let mut tokens: Vec<String> = Vec::new();

    while let Some((_pos, ch)) = char_indices.next() {
        let token = {
            let mut last_matched: char = '\0';
            let s: String = char_indices
                .by_ref()
                .take_while(|(_pos, c)| {
                    last_matched = *c;
                    *c != separator && *c != '\0'
                })
                .map(|(_pos, c)| c)
                .collect();

            ch.to_string() + &s
        };
        tokens.push(token);
    }

    tokens
}
