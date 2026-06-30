use crate::errors::TempengErrors;

#[derive(Debug, Clone, PartialEq)]
pub enum TempengToken {
    Normal(char),
    VarStart,   // {{
    VarEnd,     // }}
    BlockStart, // {%
    BlockEnd,   // %}

    WhiteSpace,
    Ident(String),
    Integer(i64),
    Float(f64),
    SString(String),
    True,
    False,

    If,
    Else,
    EndIf,
    For,
    EndFor,

    Assign(char), // =
    Plus(char),   // +
    Minus(char),  // -
    Star(char),   // *
    Slash(char),  // /
    Bang,         // !

    LParent(char), // left parenthesis (
    RParent(char), // right parenthesis )
    LBrace(char),  // left brace {
    RBrace(char),  // right brace }
    // left square brackets [
    LSBracket(char),
    // right square brackets ]
    RSBracket(char),

    Lt(String),    // less than <
    LtEQ(String),  // <=
    Gt(String),    // > greater than
    GtEQ(String),  // >=
    EQ(String),    // ==
    NotEQ(String), // !=

    EOF,
    Unkown,
}

#[derive(Debug)]
pub struct Lexer {
    pub chars: Vec<char>,
    pub start: usize,
    pub current: usize,
    pub line: usize,
    pub col: usize,
}

impl Lexer {
    pub fn new(temp: &str) -> Self {
        Self {
            chars: temp.chars().collect(),
            start: 0,
            current: 0,
            line: 0,
            col: 0,
        }
    }

    pub fn tokenize(&mut self) -> Result<Vec<TempengToken>, TempengErrors> {
        let mut tokens: Vec<TempengToken> = Vec::with_capacity(self.chars.len());
        loop {
            if self.is_end() {
                break;
            }

            self.start = self.current;
            let cur_ch = self.advance();
            match cur_ch {
                '{' => {
                    if self.is_match('{') {
                        tokens.push(TempengToken::VarStart);
                    } else if self.is_match('%') {
                        tokens.push(TempengToken::BlockStart);
                    } else {
                        tokens.push(TempengToken::Normal('{'));
                    }
                },
                '%' => {
                    if self.is_match('}') {
                        tokens.push(TempengToken::BlockEnd);
                    } else {
                        tokens.push(TempengToken::Normal('%'));
                    }
                }
                '}' => {
                    if self.is_match('}') {
                        tokens.push(TempengToken::VarEnd);
                    } else {
                        tokens.push(TempengToken::Normal('}'));
                    }
                }
                _ => {
                    tokens.push(TempengToken::Normal(cur_ch));
                }
            }
        }
        Ok(tokens)
    }

    fn is_end(&self) -> bool {
        self.current >= self.chars.len()
    }

    /// advance current, return current char
    fn advance(&mut self) -> char {
        self.current += 1;
        self.chars[self.current-1]
    }

    /// return current char
    fn peek(&self) -> Option<char> {
        if self.is_end() {
            None
        } else {
            Some(self.chars[self.current])
        }
    }

    /// is ch match with current char
    fn is_match(&mut self, ch: char) -> bool {
        if self.is_end() {
            return false;
        }

        if self.peek().unwrap() == ch {
            self.current += 1;
            return true;
        }
        false
    }
}
