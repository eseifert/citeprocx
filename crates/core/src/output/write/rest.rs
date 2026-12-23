//! reStructuredText, as a part of a paragraph.
//!
//! Its markup cannot be nested, so this format is made from runs of text, each
//! with a role for its whole look.

use super::runs::{Run, Script, Slant, Weight, runs};

/// Turns a text in the format of [`runs`] into reStructuredText.
pub fn convert(text: &str) -> String {
    let mut writer = Rest {
        out: String::with_capacity(text.len() + text.len() / 4),
        is_behind_markup: false,
    };
    let mut runs = runs(text).peekable();
    let mut whole = String::new();
    while let Some(run) = runs.next() {
        whole.clear();
        whole.push_str(run.text);
        while let Some(next) = runs.next_if(|next| continues(&run, next)) {
            whole.push_str(next.text);
        }
        // There are no line breaks within a paragraph.
        if run.starts_block && !writer.out.ends_with(' ') {
            writer.text(" ");
        }
        writer.run(&run, &whole);
    }
    writer.finish()
}

/// Whether a run looks like the one before and belongs to the same block.
fn continues(before: &Run, run: &Run) -> bool {
    let same = Run {
        text: before.text,
        starts_block: before.starts_block,
        ..*run
    };
    !run.starts_block && *before == same
}

struct Rest {
    out: String,
    /// Markup ends here. It only counts as such in front of some characters.
    is_behind_markup: bool,
}

impl Rest {
    fn run(&mut self, run: &Run, text: &str) {
        // Markup must not start or end with a space.
        let is_space = |c: char| c.is_whitespace() || c.is_control();
        let inner = text.trim_matches(is_space);
        let Some(role) = role(run).filter(|_| !inner.is_empty()) else {
            self.text(text);
            return;
        };
        let start = text.len() - text.trim_start_matches(is_space).len();
        self.text(text.get(..start).unwrap_or_default());
        let is_word = inner.starts_with(char::is_alphanumeric);
        let is_clear = match self.out.chars().next_back() {
            None | Some(' ') => true,
            Some(before) => is_word && matches!(before, '(' | '[' | '{' | '-' | '/'),
        };
        if !is_clear {
            self.out.push_str("\\ ");
        }
        self.is_behind_markup = false;
        let mark = match &*role {
            "italic" => "*",
            "bold" => "**",
            "sup" | "sub" => {
                self.out.extend([":", &role, ":"]);
                "`"
            }
            _ => {
                self.out.extend([":csl-", &role, ":"]);
                "`"
            }
        };
        self.out.push_str(mark);
        self.text(inner);
        self.out.push_str(mark);
        self.is_behind_markup = true;
        let end = start + inner.len();
        self.text(text.get(end..).unwrap_or_default());
    }

    fn text(&mut self, text: &str) {
        let mut chars = text.chars().peekable();
        while let Some(c) = chars.next() {
            let c = match c {
                '\n' | '\r' | '\t' => ' ',
                _ if c.is_control() => continue,
                _ => c,
            };
            let is_start = self.out.is_empty();
            if is_start && c.is_whitespace() {
                // It would indent the paragraph.
                continue;
            }
            if std::mem::take(&mut self.is_behind_markup)
                && !matches!(c, ' ' | '.' | ',' | ';' | '!' | '?' | ')' | ']' | '}')
            {
                self.out.push_str("\\ ");
            }
            let is_special = match c {
                '\\' | '*' | '`' | '_' | '|' => true,
                // Part of an address or a role, or the start of a block of code.
                ':' => chars.peek() != Some(&' '),
                // Lists and other blocks.
                _ => is_start && !c.is_alphanumeric(),
            };
            if is_special {
                self.out.push('\\');
            }
            self.out.push(c);
        }
    }

    fn finish(mut self) -> String {
        // "A. Doe" would be the first item of a list.
        let behind = self.out.trim_start_matches(char::is_alphanumeric);
        if behind.len() < self.out.len() && behind.starts_with(['.', ')']) {
            self.out.insert(0, '\\');
        }
        self.out
    }
}

/// The words for all parts of a look, or nothing if there is none.
fn role(run: &Run) -> Option<String> {
    let words = [
        match run.slant {
            Slant::Normal => "",
            Slant::Italic => "italic",
            Slant::Oblique => "oblique",
        },
        match run.weight {
            Weight::Normal => "",
            Weight::Bold => "bold",
            Weight::Light => "light",
        },
        if run.small_caps { "small-caps" } else { "" },
        if run.underline { "underline" } else { "" },
        match run.script {
            Script::Normal => "",
            Script::Super => "sup",
            Script::Sub => "sub",
        },
    ];
    let words: Vec<&str> = words.into_iter().filter(|word| !word.is_empty()).collect();
    (!words.is_empty()).then(|| words.join("-"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn escapes_text() {
        for (text, expected) in [
            ("a*b_c `d` |e| \\f", "a\\*b\\_c \\`d\\` \\|e\\| \\\\f"),
            ("A: b https://c.org", "A: b https\\://c.org"),
            ("A code::", "A code\\:\\:"),
            ("A. Doe", "\\A. Doe"),
            ("12) Doe", "\\12) Doe"),
            ("(1) Doe", "\\(1) Doe"),
            ("- Doe", "\\- Doe"),
            ("•  Doe", "\\•  Doe"),
            (".. include:: x", "\\.. include\\:: x"),
            ("  a\n\nb\u{0}", "a  b"),
        ] {
            assert_eq!(convert(text), expected);
        }
    }

    #[test]
    fn gives_every_look_a_role() {
        for (text, expected) in [
            ("A \x1biB c\x1b/. D", "A *B c*. D"),
            ("(\x1bbB\x1b/)", "\\(**B**)"),
            ("a\x1biB\x1b/c", "a\\ *B*\\ c"),
            ("a\x1bi B \x1b/c", "a *B* c"),
            ("a\x1bi \x1b/c", "a c"),
            ("x\x1b+2\x1b/", "x\\ :sup:`2`"),
            ("\x1biA \x1bbB\x1b/\x1b/", "*A* :csl-italic-bold:`B`"),
            ("\x1bcA\x1bu\x1b/B\x1b/", ":csl-small-caps:`AB`"),
            ("\x1biA\x1b/\x1bbB\x1b/", "*A*\\ **B**"),
            ("\x1bM[1]\x1b/\x1bRA\x1b/\x1bBB\x1b/", "\\[1] A B"),
        ] {
            assert_eq!(convert(text), expected, "{text:?}");
        }
    }
}
