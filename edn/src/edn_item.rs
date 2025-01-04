use crate::*;

fn number (digits: &str) -> usize {
    let mut value = 0;
    for c in digits.chars() {
        value = 10 * value + digit(c);
    }
    value
}

const fn digit (c: char) -> usize {
    match c { '0' => 0, '1' => 1, '2' => 2, '3' => 3, '4' => 4,
              '5' => 5, '6' => 6, '7' => 7, '8' => 8, '9' => 9, _ => unreachable!() }
}

#[derive(Debug)]
pub enum ParseError {
    Empty,
    Incomplete,
    Unexpected(char),
}
impl std::fmt::Display for ParseError {
    fn fmt (&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self {
            Self::Empty => write!(f, "empty"),
            Self::Incomplete => write!(f, "incomplete"),
            Self::Unexpected(c) => write!(f, "unexpected '{c}'"),
        }
    }
}
impl std::error::Error for ParseError {}

#[derive(Debug, Clone, Default, PartialEq)]
pub enum Item<T: std::fmt::Debug + Clone + Default + PartialEq> {
    #[default] Nil,
    Num(usize),
    Sym(T),
    Key(T),
    Exp(Vec<Item<T>>),
}

impl Item<String> {
}

impl<'a> Item<&'a str> {
}

impl<'a, T: std::fmt::Debug + Clone + Default + PartialEq + From<&'a str>> Item<T> {
    pub fn read_all (mut source: &'a str) -> Result<Vec<Self>, ParseError> {
        let mut items = vec![];
        loop {
            if source.len() == 0 {
                break
            }
            let (remaining, token) = Token::chomp(source)?;
            match Item::read(token)? { Item::Nil => {}, item => items.push(item) };
            source = remaining
        }
        Ok(items)
    }
    pub fn read (token: Token<'a>) -> Result<Self, ParseError> {
        use Token::*;
        Ok(match token {
            Nil => Item::Nil,
            Num(chars, index, length) =>
                Self::Num(number(&chars[index..index+length])),
            Sym(chars, index, length) =>
                Self::Sym(T::from(&chars[index..index+length])),
            Key(chars, index, length) =>
                Self::Key(T::from(&chars[index..index+length])),
            Exp(chars, index, length, 0) =>
                Self::Exp(Self::read_all(&chars[index+1..(index+length).saturating_sub(1)])?),
            _ => panic!("unclosed delimiter")
        })
    }
    //pub fn to_str <'a> (&'a self) -> Item<&'a str> {
        //use Item::*;
        //match self {
            //Nil    => Nil,
            //Num(n) => Num(*n),
            //Sym(t) => Sym(t.as_str()),
            //Key(t) => Key(t.as_str()),
            //Exp(t) => Exp(t.iter().map(|x|x.to_str()).collect())
        //}
    //}
}
