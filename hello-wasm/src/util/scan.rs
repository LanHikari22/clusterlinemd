#![allow(dead_code)]
use std::convert::Infallible;

use crate::{util::basic_types::{Either, Mark, Then, Unit}};

// - Traits ---------------------------------------------------------------------------------------

pub trait Scan {
    type Err : std::fmt::Debug;

    /// Gets the greediest leftmost substring matching the parser
    fn scan(s: &str) -> Result<(usize, Self), Self::Err> where Self: Sized;
}

pub trait Capture {

    /// # Panics
    /// - If given `s` is of a length lesser than the inner substring. Should not happen if you
    ///   ensure it's the same string scanned.
    fn capture<'a>(&self, s: &'a str) -> Vec<&'a str>;
}

pub trait Len {
    fn len(&self) -> usize;
}

pub trait FromLen {
    fn from_len(len: usize) -> Self;
}

pub trait FilterChar {
    fn filter_char(c: char) -> bool;
}

// - Composition ----------------------------------------------------------------------------------

impl<T: Scan, U: Scan> Scan for Then<T, U> {
    type Err = Either<T::Err, U::Err>;

    fn scan(s: &str) -> Result<(usize, Self), Self::Err> {
        let (len0, t) = T::scan(s)
            .map_err(|e| Either::Left(e))?;

        let (len1, u) = U::scan(&s[len0..])
            .map_err(|e| Either::Right(e))?;

        Ok((len0 + len1, Then {
            before: t,
            after: u,
        }))
    }
}

impl <T: Capture + Len, U: Capture> Capture for Then<T, U> {
    fn capture<'a>(&self, s: &'a str) -> Vec<&'a str> {
        let mut mut_out = vec![];
        mut_out.extend(self.before.capture(s));
        mut_out.extend(self.after.capture(&s[self.before.len()..]));

        mut_out
    }
}

impl<T: Len, U: Len> Len for Then<T, U> {
    fn len(&self) -> usize {
        self.before.len() + self.after.len()
    }
}

impl<T: Scan + std::fmt::Debug, U: Scan + std::fmt::Debug> Scan for Either<T, U> {
    type Err = U::Err;

    fn scan(s: &str) -> Result<(usize, Self), Self::Err> {
        // Prioritize left before right
        if let Ok((i, t)) = T::scan(s) {
            Ok((i, Either::Left(t)))
        } else {
            // The last is fallback, so just return its error if we don't make it.
            let res = U::scan(s);

            if let Ok((i, u)) = res {
                Ok((i, Either::Right(u)))
            } else {
                Err(res.unwrap_err())
            }
        }
    }
}

impl<T: Capture, U: Capture> Capture for Either<T, U> {
    fn capture<'a>(&self, s: &'a str) -> Vec<&'a str> {
        match self {
            Either::Left(l) => l.capture(s),
            Either::Right(r) => r.capture(s),
        }
    }
}

impl<T: Len, U: Len> Len for Either<T, U> {
    fn len(&self) -> usize {
        match self {
            Either::Left(l) => l.len(),
            Either::Right(r) => r.len(),
        }
    }
}

impl<T: FilterChar + FromLen> Scan for T {
    type Err = Infallible;

    fn scan(s: &str) -> Result<(usize, Self), Self::Err> where Self: Sized {
        for (i, c) in s.chars().enumerate() {
            if !Self::filter_char(c) {
                return Ok((i, Self::from_len(i)))
            }
        }

        return Ok((s.len(), Self::from_len(s.len())))
    }
}

// - Rules ----------------------------------------------------------------------------------------

#[derive(Debug)]
pub struct CharToken<const C: char, const N: usize> { }

impl<const C: char, const N: usize> Scan for CharToken<C, N> {
    type Err = Mark<Self>;

    fn scan(s: &str) -> Result<(usize, Self), Self::Err> {
        let checked = repeat_char(C, N);
        
        if s.starts_with(&checked) {
            Ok((checked.len(), CharToken { }))
        } else {
            Err(Mark::new())
        }
    }
}

impl<const C: char, const N: usize> Capture for CharToken<C, N> {
    fn capture<'a>(&self, s: &'a str) -> Vec<&'a str> {
        vec![&s[..N]]
    }
}

impl<const C: char, const N: usize> Len for CharToken<C, N> {
    fn len(&self) -> usize {
        N
    }
}


#[derive(Debug)]
pub struct AllExcluding1<const C: char> { len_: usize }
#[derive(Debug)]
pub struct AllExcluding2<const C1: char, const C2: char> { len_: usize }
#[derive(Debug)]
pub struct AllExcluding3<const C1: char, const C2: char, const C3: char> { len_: usize }

fn get_lowest_index_of_char(s: &str, cs: &[char]) -> Option<usize> {
    let mut mut_indices = cs
        .into_iter()
        .map(|c| s.find(*c))
        .flatten()
        .collect::<Vec<_>>()
    ;

    if mut_indices.len() == 0 {
        None
    } else {
        mut_indices.sort();
        return Some(mut_indices[0])
    }
}

// Scan
impl<const C: char> Scan for AllExcluding1<C> {
    type Err = std::convert::Infallible;

    fn scan(s: &str) -> Result<(usize, Self), Self::Err> {
        if let Some(idx) = get_lowest_index_of_char(s, &[C]) {
            Ok((idx, Self::from_len(idx)))
        } else {
            return Ok((s.len(), Self::from_len(s.len())))
        }
    }
}

impl<const C1: char, const C2: char> Scan for AllExcluding2<C1, C2> {
    type Err = std::convert::Infallible;

    fn scan(s: &str) -> Result<(usize, Self), Self::Err> {
        if let Some(idx) = get_lowest_index_of_char(s, &[C1, C2]) {
            Ok((idx, Self::from_len(idx)))
        } else {
            return Ok((s.len(), Self::from_len(s.len())))
        }
    }
}

impl<const C1: char, const C2: char, const C3: char> Scan for AllExcluding3<C1, C2, C3> {
    type Err = std::convert::Infallible;

    fn scan(s: &str) -> Result<(usize, Self), Self::Err> {
        if let Some(idx) = get_lowest_index_of_char(s, &[C1, C2, C3]) {
            Ok((idx, Self::from_len(idx)))
        } else {
            return Ok((s.len(), Self::from_len(s.len())))
        }
    }
}

// Capture
impl<const C: char> Capture for AllExcluding1<C> {
    fn capture<'a>(&self, s: &'a str) -> Vec<&'a str> {
        vec![&s[..self.len()]]
    }
}

impl<const C1: char, const C2: char> Capture for AllExcluding2<C1, C2> {
    fn capture<'a>(&self, s: &'a str) -> Vec<&'a str> {
        vec![&s[..self.len()]]
    }
}

impl<const C1: char, const C2: char, const C3: char> Capture for AllExcluding3<C1, C2, C3> {
    fn capture<'a>(&self, s: &'a str) -> Vec<&'a str> {
        vec![&s[..self.len()]]
    }
}

// Len
impl<const C: char> Len for AllExcluding1<C> {
    fn len(&self) -> usize {
        self.len_
    }
}

impl<const C1: char, const C2: char> Len for AllExcluding2<C1, C2> {
    fn len(&self) -> usize {
        self.len_
    }
}

impl<const C1: char, const C2: char, const C3: char> Len for AllExcluding3<C1, C2, C3> {
    fn len(&self) -> usize {
        self.len_
    }
}

// FromLen
impl<const C: char> FromLen for AllExcluding1<C> {
    fn from_len(len: usize) -> Self {
        Self { len_: len }
    }
}

impl<const C1: char, const C2: char> FromLen for AllExcluding2<C1, C2> {
    fn from_len(len: usize) -> Self {
        Self { len_: len }
    }
}

impl<const C1: char, const C2: char, const C3: char> FromLen for AllExcluding3<C1, C2, C3> {
    fn from_len(len: usize) -> Self {
        Self { len_: len }
    }
}

#[derive(Debug)]
pub struct CharsIncluding1<const C: char, T: FilterChar> { len_: usize, _phantom: std::marker::PhantomData<T>, }

#[derive(Debug)]
pub struct CharsIncluding2<const C1: char, const C2: char, T: FilterChar> { len_: usize, _phantom: std::marker::PhantomData<T>, }

#[derive(Debug)]
pub struct CharsIncluding3<const C1: char, const C2: char, const C3: char, T: FilterChar> { len_: usize, _phantom: std::marker::PhantomData<T>, }

#[derive(Debug)]
pub struct CharsIncluding4<const C1: char, const C2: char, const C3: char, const C4: char, T: FilterChar> { len_: usize, _phantom: std::marker::PhantomData<T>, }

impl<const C: char, T: FilterChar> Scan for CharsIncluding1<C, T> {
    type Err = Infallible;

    fn scan(s: &str) -> Result<(usize, Self), Self::Err> where Self: Sized {
        for (i, c) in s.chars().enumerate() {
            if !T::filter_char(c) && c != C {
                return Ok((i, Self { len_: i, _phantom: std::marker::PhantomData }))
            }
        }

        return Ok((s.len(), Self { len_: s.len(), _phantom: std::marker::PhantomData  }))
    }
}

impl<const C1: char, const C2: char, T: FilterChar> Scan for CharsIncluding2<C1, C2, T> {
    type Err = Infallible;

    fn scan(s: &str) -> Result<(usize, Self), Self::Err> where Self: Sized {
        for (i, c) in s.chars().enumerate() {
            if !T::filter_char(c) && c != C1 && c != C2 {
                return Ok((i, Self { len_: i, _phantom: std::marker::PhantomData }))
            }
        }

        return Ok((s.len(), Self { len_: s.len(), _phantom: std::marker::PhantomData  }))
    }
}

impl<const C1: char, const C2: char, const C3: char, T: FilterChar> Scan for CharsIncluding3<C1, C2, C3, T> {
    type Err = Infallible;

    fn scan(s: &str) -> Result<(usize, Self), Self::Err> where Self: Sized {
        for (i, c) in s.chars().enumerate() {
            if !T::filter_char(c) && c != C1 && c != C2 && c != C3 {
                return Ok((i, Self { len_: i, _phantom: std::marker::PhantomData }))
            }
        }

        return Ok((s.len(), Self { len_: s.len(), _phantom: std::marker::PhantomData  }))
    }
}

impl<const C1: char, const C2: char, const C3: char, const C4: char, T: FilterChar> Scan for CharsIncluding4<C1, C2, C3, C4, T> {
    type Err = Infallible;

    fn scan(s: &str) -> Result<(usize, Self), Self::Err> where Self: Sized {
        for (i, c) in s.chars().enumerate() {
            if !T::filter_char(c) && c != C1 && c != C2 && c != C3 && c != C4 {
                return Ok((i, Self { len_: i, _phantom: std::marker::PhantomData }))
            }
        }

        return Ok((s.len(), Self { len_: s.len(), _phantom: std::marker::PhantomData  }))
    }
}

impl<const C: char, T: FilterChar> Capture for CharsIncluding1<C, T> {
    fn capture<'a>(&self, s: &'a str) -> Vec<&'a str> {
        vec![&s[..self.len_]]
    }
}

impl<const C1: char, const C2: char, T: FilterChar> Capture for CharsIncluding2<C1, C2, T> {
    fn capture<'a>(&self, s: &'a str) -> Vec<&'a str> {
        vec![&s[..self.len_]]
    }
}

impl<const C1: char, const C2: char, const C3: char, T: FilterChar> Capture for CharsIncluding3<C1, C2, C3, T> {
    fn capture<'a>(&self, s: &'a str) -> Vec<&'a str> {
        vec![&s[..self.len_]]
    }
}

impl<const C1: char, const C2: char, const C3: char, const C4: char, T: FilterChar> Capture for CharsIncluding4<C1, C2, C3, C4, T> {
    fn capture<'a>(&self, s: &'a str) -> Vec<&'a str> {
        vec![&s[..self.len_]]
    }
}

impl<const C: char, T: FilterChar> Len for CharsIncluding1<C, T> {
    fn len(&self) -> usize {
        self.len_
    }
}

impl<const C1: char, const C2: char, T: FilterChar> Len for CharsIncluding2<C1, C2, T> {
    fn len(&self) -> usize {
        self.len_
    }
}

impl<const C1: char, const C2: char, const C3: char, T: FilterChar> Len for CharsIncluding3<C1, C2, C3, T> {
    fn len(&self) -> usize {
        self.len_
    }
}

impl<const C1: char, const C2: char, const C3: char, const C4: char, T: FilterChar> Len for CharsIncluding4<C1, C2, C3, C4, T> {
    fn len(&self) -> usize {
        self.len_
    }
}

#[derive(Debug)]
pub struct Alphanumeric { len_: usize }

impl Capture for Alphanumeric {
    fn capture<'a>(&self, s: &'a str) -> Vec<&'a str> {
        vec![&s[..self.len_]]
    }
}

impl Len for Alphanumeric {
    fn len(&self) -> usize {
        self.len_
    }
}

impl FromLen for Alphanumeric {
    fn from_len(len: usize) -> Self {
        Self { len_: len }
    }
}

impl FilterChar for Alphanumeric {
    fn filter_char(c: char) -> bool {
        c.is_alphanumeric()
    }
}

/// [A-Za-z0-9_]*
#[derive(Debug)]
pub struct IdentToken { len_: usize }

impl Capture for IdentToken {
    fn capture<'a>(&self, s: &'a str) -> Vec<&'a str> {
        vec![&s[..self.len_]]
    }
}

impl Len for IdentToken {
    fn len(&self) -> usize {
        self.len_
    }
}

impl FromLen for IdentToken {
    fn from_len(len: usize) -> Self {
        Self { len_: len }
    }
}

impl FilterChar for IdentToken {
    fn filter_char(c: char) -> bool {
        let is_ident = c.is_ascii() && (
            c >= 'a' && c <= 'z' ||
            c >= 'A' && c <= 'Z' ||
            c >= '0' && c <= '9' ||
            c == '_'
        );
        
        is_ident
    }
}

/// Useful as a fallback, guaranteed to pass when all alternatives fail. Can be used for optional branches.
#[derive(Debug)]
pub struct NoToken { }

impl Scan for NoToken {
    type Err = std::convert::Infallible;

    fn scan(_: &str) -> Result<(usize, Self), Self::Err> {
        Ok((0, Self { }))
    }
}

impl Capture for NoToken {
    fn capture<'a>(&self, s: &'a str) -> Vec<&'a str> {
        vec![&s[0..0]]
    }
}

impl Len for NoToken {
    fn len(&self) -> usize {
        0
    }
}

// ------------------------------------------------------------------------------------------------

pub fn repeat_char(c: char, rept: usize) -> String {
    let mut mut_out = vec![];
    for _ in 0..rept {
        mut_out.push(c);
    }
    mut_out.into_iter().collect::<String>()
}

/// Parses a substring somewhere within the string, gives the starting index, original string parsed, and the 
/// parsed item.
/// 
/// On Ok, returns (idx, len, expr) where idx is the index where it was first correctly parsed,
/// len is the length of the text segment, and expr is the expression tree
pub fn scan_at_a_substr<T: Scan + std::fmt::Debug>(s: &str) -> Result<(usize, usize, T), Unit> {
    // super::logging::console_log(&format!("s.len(): {}, s: {s}", s.len()));
    for i in 0..s.len() {
        let res = T::scan(&s[i..]);
        if let Ok ((l, t)) = res {
            return Ok((i, l, t));
        } else {
            // let e = res.unwrap_err();
            // super::logging::console_log(&format!("{i}/{} error: {e:?}", s.len()))
        }
    }
    Err(())
}

// ------------------------------------------------------------------------------------------------

pub type NoteUrlTokenTree = 
    Then<
        CharToken<'[', 2>, 
    Then<
        AllExcluding3<']', '|', '#'>, 
    Then<
        Either<
            Then<
                CharToken<'#', 1>, 
                CharsIncluding2<
                    '^', '-',
                    IdentToken, 
                >,
            >,
            NoToken,
        >, 
    Then<
        Either<
            Then<
                CharToken<'|', 1>, 
                CharsIncluding4<
                    ' ', '_', '-', '^',
                    Alphanumeric,
                >,
            >,
            NoToken,
        >,
    CharToken<']', 2>,
>>>>;

#[derive(Debug)]
pub struct NoteUrl {
    pub path: String,
    pub opt_header: Option<String>,
    pub opt_title: Option<String>,
}

impl From<(NoteUrlTokenTree, &str)> for NoteUrl {
    fn from(value: (NoteUrlTokenTree, &str)) -> Self {
        let (expr, s) = value;

        let capture = expr.capture(s);
        let mut mut_adv = 0;

        println!("{capture:?}");

        let path = capture[1].to_owned();

        let opt_header = {
            if capture.contains(&"#") {
                let out = Some(capture[3].to_owned());

                mut_adv += 1;

                out
            } else {
                None
            }
        };

        let opt_title = {
            if capture.contains(&"|") {
                Some(capture[4 + mut_adv].to_owned())
            } else {
                None
            }
        };

        NoteUrl {
            path,
            opt_header,
            opt_title,
        }

    }
}

impl std::fmt::Display for NoteUrl {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let path = self.path.clone();
        match (self.opt_header.clone(), self.opt_title.clone()) {
            (None, None) => write!(f, "[[{path}]]"),
            (None, Some(title)) => write!(f, "[[{path}|{title}]]"),
            (Some(header), None) => write!(f, "[[{path}#{header}]]"),
            (Some(header), Some(title)) => write!(f, "[[{path}#{header}|{title}]]"),
        }
    }
}


// ------------------------------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    mod scan_tests {
        use super::*;

        #[test]
        fn test_note_url_token_tree() {
            fn do_test(s: &str, capture: Vec<&str>) {
                let (_, expr) = NoteUrlTokenTree::scan(s).unwrap();
                let capture_ = expr.capture(s);

                assert_eq!(capture_, capture);

                let note_url: NoteUrl = (expr, s).into();

                assert_eq!(format!("{note_url}"), s);
            }

            do_test("[[My first note#Conclusion]]", vec!["[[", "My first note", "#", "Conclusion", "", "]]"]);
            do_test("[[AAA#BBB|CCC]]", vec!["[[", "AAA", "#", "BBB", "|", "CCC", "]]"]);
            do_test("[[Just a note]]", vec!["[[", "Just a note", "", "", "]]"]);
            do_test("[[AAA    |CCC]]", vec!["[[", "AAA    ", "", "|", "CCC", "]]"]);
            do_test("[[AAA    | CCC]]", vec!["[[", "AAA    ", "", "|", " CCC", "]]"]);
            do_test("[[AAA    | -_CCC]]", vec!["[[", "AAA    ", "", "|", " -_CCC", "]]"]);
            do_test("[[AAA#^BBB|CCC]]", vec!["[[", "AAA", "#", "^BBB", "|", "CCC", "]]"]);
            do_test("[[AAA#^BBB|^CCC]]", vec!["[[", "AAA", "#", "^BBB", "|", "^CCC", "]]"]);
            do_test("[[AAA#^B-B-B|^CCC]]", vec!["[[", "AAA", "#", "^B-B-B", "|", "^CCC", "]]"]);
        }
    }

}