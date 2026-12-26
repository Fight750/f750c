use regex::Regex;

pub const F750_NEO_FILE_EXT: &str = "f2";

pub const IDENT_REGEX: &str = r"^[a-zA-Z_][a-zA-Z0-9_]*$";

pub fn ident_regex() -> Regex {
    Regex::new(IDENT_REGEX).unwrap()
}