/// The string literals of a Rust source file, comments left out: plain,
/// raw and byte strings, each with its escapes turned into spaces so a
/// `\n` never glues itself to the word after it.
pub(crate) struct RustStringLiterals {
    characters: Vec<char>,
    position: usize,
}

impl RustStringLiterals {
    pub(crate) fn of(source: &str) -> Vec<String> {
        let mut scanner = Self {
            characters: source.chars().collect(),
            position: 0,
        };
        let mut literals = Vec::new();
        while let Some(character) = scanner.peek(0) {
            match character {
                '/' if scanner.peek(1) == Some('/') => scanner.skip_line(),
                '/' if scanner.peek(1) == Some('*') => scanner.skip_block_comment(),
                '"' => literals.push(scanner.plain_string()),
                'r' | 'b' if scanner.starts_raw_or_byte_string() => {
                    literals.push(scanner.prefixed_string());
                }
                '\'' => scanner.skip_character_or_lifetime(),
                _ if Self::is_identifier(character) => scanner.skip_identifier(),
                _ => scanner.position += 1,
            }
        }
        literals
    }

    fn peek(&self, offset: usize) -> Option<char> {
        self.characters.get(self.position + offset).copied()
    }

    fn is_identifier(character: char) -> bool {
        character.is_alphanumeric() || character == '_'
    }

    fn skip_line(&mut self) {
        while let Some(character) = self.peek(0) {
            self.position += 1;
            if character == '\n' {
                break;
            }
        }
    }

    /// Block comments nest in Rust.
    fn skip_block_comment(&mut self) {
        let mut depth = 0;
        while let Some(character) = self.peek(0) {
            if character == '/' && self.peek(1) == Some('*') {
                depth += 1;
                self.position += 2;
            } else if character == '*' && self.peek(1) == Some('/') {
                depth -= 1;
                self.position += 2;
                if depth == 0 {
                    break;
                }
            } else {
                self.position += 1;
            }
        }
    }

    fn skip_identifier(&mut self) {
        while self.peek(0).is_some_and(Self::is_identifier) {
            self.position += 1;
        }
    }

    /// `'a'`, `'\''` and `'\u{e9}'` are characters; `'a` alone is a lifetime.
    fn skip_character_or_lifetime(&mut self) {
        if self.peek(1) == Some('\\') {
            self.position += 2;
            while self.peek(0).is_some_and(|character| character != '\'') {
                self.position += 1;
            }
            self.position += 1;
        } else if self.peek(2) == Some('\'') {
            self.position += 3;
        } else {
            self.position += 1;
        }
    }

    /// `r"…"`, `r#"…"#`, `b"…"` or `br#"…"#`, not an identifier such as `bar`.
    fn starts_raw_or_byte_string(&self) -> bool {
        let mut offset = usize::from(self.peek(0) == Some('b'));
        if self.peek(offset) == Some('r') {
            offset += 1;
            while self.peek(offset) == Some('#') {
                offset += 1;
            }
        }
        offset > 0 && self.peek(offset) == Some('"')
    }

    fn prefixed_string(&mut self) -> String {
        if self.peek(0) == Some('b') {
            self.position += 1;
        }
        if self.peek(0) != Some('r') {
            return self.plain_string();
        }
        self.position += 1;
        let mut hashes = 0;
        while self.peek(0) == Some('#') {
            hashes += 1;
            self.position += 1;
        }
        self.position += 1;
        let mut literal = String::new();
        while let Some(character) = self.peek(0) {
            if character == '"' && (1..=hashes).all(|offset| self.peek(offset) == Some('#')) {
                self.position += 1 + hashes;
                break;
            }
            literal.push(character);
            self.position += 1;
        }
        literal
    }

    fn plain_string(&mut self) -> String {
        self.position += 1;
        let mut literal = String::new();
        while let Some(character) = self.peek(0) {
            self.position += 1;
            match character {
                '"' => break,
                '\\' => {
                    self.position += 1;
                    literal.push(' ');
                }
                _ => literal.push(character),
            }
        }
        literal
    }
}
