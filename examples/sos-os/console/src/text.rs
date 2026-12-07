//! The text the console gives back: plain lines, no colour, no cursor control, and none
//! longer than [`WIDTH`] characters, as the console's README says it looks.
//!
//! Every line goes through [`Text::line`], which breaks a long line at a space and goes on
//! below it, indented. So no caller has to count, and no line can come out too long.

/// The most characters a line may have.
pub const WIDTH: usize = 100;

/// What a line broken for its length goes on with, below.
pub const INDENT: &str = "    ";

/// Text being made, line by line.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Text {
    lines: Vec<String>,
}

impl Text {
    /// No lines yet.
    pub const fn new() -> Text {
        Text { lines: Vec::new() }
    }

    /// Adds `line`, broken where it is longer than [`WIDTH`]: at the last space that fits,
    /// or, in a word longer than a line, at the width itself. What goes on below is
    /// indented by [`INDENT`].
    pub fn line(&mut self, line: impl Into<String>) {
        let line: String = line.into();
        let mut rest: Vec<char> = line.chars().collect();
        let mut indent = "";
        let mut room = WIDTH;
        loop {
            if rest.len() <= room {
                self.lines
                    .push(format!("{indent}{}", String::from_iter(&rest)));
                return;
            }
            let space = rest
                .iter()
                .take(room.saturating_add(1))
                .rposition(|c| *c == ' ')
                .filter(|at| *at > 0);
            let cut = space.unwrap_or(room);
            let Some((head, tail)) = rest.split_at_checked(cut) else {
                return;
            };
            let head = String::from_iter(head);
            self.lines.push(format!("{indent}{}", head.trim_end()));
            rest = tail.iter().copied().skip_while(|c| *c == ' ').collect();
            indent = INDENT;
            room = WIDTH.saturating_sub(INDENT.len());
        }
    }

    /// The lines, joined by line ends, with none after the last.
    pub fn done(self) -> String {
        self.lines.join("\n")
    }
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]
mod tests {
    use super::*;

    fn words(text: &str) -> Vec<&str> {
        text.split_whitespace().collect()
    }

    #[test]
    fn no_line_is_longer_than_the_width_and_no_word_is_lost() {
        let long = "word ".repeat(70) + "end";
        let unbroken = "x".repeat(250);
        let two = ["y".repeat(60), "z".repeat(60)].join("\n");
        for given in [String::new(), "short".to_string(), long, unbroken, two] {
            let mut text = Text::new();
            text.line(given.clone());
            let done = text.done();
            for line in done.lines() {
                assert!(line.chars().count() <= WIDTH, "{line:?}");
            }
            assert_eq!(words(&done).concat(), words(&given).concat());
        }
    }
}
