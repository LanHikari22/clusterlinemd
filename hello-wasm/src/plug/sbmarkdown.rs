//! For working with silverbullet variant markdown items

use crate::util::{basic_types::{Either, Then}, scan::*};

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

    mod note_url_token_tree_tests {
        use super::*;

        #[test]
        fn test() {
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