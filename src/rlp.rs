//! RLP encoding for byte strings and nested lists.

use std::error::Error;
use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RlpError {
    BadHex(String),
    Unexpected(char),
    MissingBracket,
    TrailingInput,
    EmptyInput,
}

impl fmt::Display for RlpError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            RlpError::BadHex(value) => write!(f, "invalid hex: {value}"),
            RlpError::Unexpected(ch) => write!(f, "unexpected character: {ch}"),
            RlpError::MissingBracket => write!(f, "missing closing bracket"),
            RlpError::TrailingInput => write!(f, "trailing input"),
            RlpError::EmptyInput => write!(f, "empty input"),
        }
    }
}

impl Error for RlpError {}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Item {
    Bytes(Vec<u8>),
    List(Vec<Item>),
}

pub fn encode(item: &Item) -> Vec<u8> {
    match item {
        Item::Bytes(bytes) => encode_bytes(bytes),
        Item::List(items) => {
            let mut payload = Vec::new();
            for child in items {
                payload.extend_from_slice(&encode(child));
            }
            encode_payload(payload, 0xc0)
        }
    }
}

fn encode_bytes(bytes: &[u8]) -> Vec<u8> {
    if bytes.len() == 1 && bytes[0] < 0x80 {
        return vec![bytes[0]];
    }
    encode_payload(bytes.to_vec(), 0x80)
}

fn encode_payload(payload: Vec<u8>, offset: u8) -> Vec<u8> {
    let len = payload.len();
    let mut out = Vec::new();
    if len <= 55 {
        out.push(offset + len as u8);
    } else {
        out.push(offset + 55);
        let len_bytes = len.to_be_bytes();
        let first = len_bytes
            .iter()
            .position(|byte| *byte != 0)
            .unwrap_or(len_bytes.len() - 1);
        out.extend_from_slice(&len_bytes[first..]);
    }
    out.extend_from_slice(&payload);
    out
}

pub fn to_hex(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(2 + bytes.len() * 2);
    out.push_str("0x");
    for byte in bytes {
        out.push_str(&format!("{byte:02x}"));
    }
    out
}

pub fn parse_expression(input: &str) -> Result<Item, RlpError> {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return Err(RlpError::EmptyInput);
    }
    let mut parser = Parser::new(trimmed);
    let items = parser.parse_sequence(None)?;
    parser.skip_ws();
    if !parser.eof() {
        return Err(RlpError::TrailingInput);
    }
    Ok(Item::List(items))
}

struct Parser {
    chars: Vec<char>,
    pos: usize,
}

impl Parser {
    fn new(input: &str) -> Self {
        Self {
            chars: input.chars().collect(),
            pos: 0,
        }
    }

    fn eof(&self) -> bool {
        self.pos >= self.chars.len()
    }

    fn peek(&self) -> Option<char> {
        self.chars.get(self.pos).copied()
    }

    fn bump(&mut self) -> Option<char> {
        let ch = self.peek();
        if ch.is_some() {
            self.pos += 1;
        }
        ch
    }

    fn skip_ws(&mut self) {
        while matches!(self.peek(), Some(ch) if ch.is_whitespace()) {
            self.pos += 1;
        }
    }

    fn parse_sequence(&mut self, stop: Option<char>) -> Result<Vec<Item>, RlpError> {
        let mut items = Vec::new();
        loop {
            self.skip_ws();
            match self.peek() {
                None => {
                    if stop.is_some() {
                        return Err(RlpError::MissingBracket);
                    }
                    break;
                }
                Some(ch) if Some(ch) == stop => {
                    self.bump();
                    break;
                }
                Some(',') => return Err(RlpError::Unexpected(',')),
                _ => {}
            }
            items.push(self.parse_item()?);
            self.skip_ws();
            match self.peek() {
                Some(',') => {
                    self.bump();
                }
                Some(ch) if Some(ch) == stop => {
                    self.bump();
                    break;
                }
                None => {
                    if stop.is_some() {
                        return Err(RlpError::MissingBracket);
                    }
                    break;
                }
                Some(ch) => return Err(RlpError::Unexpected(ch)),
            }
        }
        Ok(items)
    }

    fn parse_item(&mut self) -> Result<Item, RlpError> {
        self.skip_ws();
        match self.peek() {
            Some('[') => {
                self.bump();
                let items = self.parse_sequence(Some(']'))?;
                Ok(Item::List(items))
            }
            Some(_) => {
                let token = self.take_token();
                let bytes = parse_hex(&token)?;
                Ok(Item::Bytes(bytes))
            }
            None => Err(RlpError::EmptyInput),
        }
    }

    fn take_token(&mut self) -> String {
        let mut token = String::new();
        while let Some(ch) = self.peek() {
            if ch == ',' || ch == ']' || ch == '[' || ch.is_whitespace() {
                break;
            }
            token.push(ch);
            self.pos += 1;
        }
        token
    }
}

pub fn parse_hex(input: &str) -> Result<Vec<u8>, RlpError> {
    let value = input.trim();
    let digits = value
        .strip_prefix("0x")
        .or_else(|| value.strip_prefix("0X"))
        .unwrap_or(value);
    if digits.is_empty() {
        return Ok(Vec::new());
    }
    let normalized = if digits.len() % 2 == 0 {
        None
    } else {
        Some(format!("0{digits}"))
    };
    let digits = normalized.as_deref().unwrap_or(digits);
    let mut out = Vec::with_capacity(digits.len() / 2);
    for pair in digits.as_bytes().chunks_exact(2) {
        let hi = hex_nibble(pair[0])?;
        let lo = hex_nibble(pair[1])?;
        out.push((hi << 4) | lo);
    }
    Ok(out)
}

fn hex_nibble(byte: u8) -> Result<u8, RlpError> {
    match byte {
        b'0'..=b'9' => Ok(byte - b'0'),
        b'a'..=b'f' => Ok(byte - b'a' + 10),
        b'A'..=b'F' => Ok(byte - b'A' + 10),
        _ => Err(RlpError::BadHex((byte as char).to_string())),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encodes_single_byte_below_offset() {
        let encoded = encode(&Item::Bytes(vec![0x01]));
        assert_eq!(to_hex(&encoded), "0x01");
    }

    #[test]
    fn encodes_short_string() {
        let encoded = encode(&Item::Bytes(b"dog".to_vec()));
        assert_eq!(to_hex(&encoded), "0x83646f67");
    }

    #[test]
    fn encodes_flat_list() {
        let item = parse_expression("0x01,0x02,0x03").unwrap();
        assert_eq!(to_hex(&encode(&item)), "0xc3010203");
    }

    #[test]
    fn encodes_nested_list() {
        let item = parse_expression("0x01,[0x02,0x03]").unwrap();
        assert_eq!(to_hex(&encode(&item)), "0xc401c20203");
    }

    #[test]
    fn accepts_odd_hex_digits() {
        assert_eq!(parse_hex("0x1").unwrap(), vec![0x01]);
    }

    #[test]
    fn rejects_bad_hex() {
        assert!(matches!(parse_hex("0xzz"), Err(RlpError::BadHex(_))));
    }
}
