//! CSL-M: groups that are only shown if their output passes a test.
//!
//! They are rendered first and removed again if they fail, because the tests
//! look at the text in front of the group and at the text within it.

use super::{BYTES_PER_STEP, FrameKind, Walker};
use crate::csl_m::{Extra, GroupTest, RequireComma};
use crate::error::Result;
use crate::format::VerticalAlign;
use crate::output::{Buffer, Look, MarkKind, Place};
use crate::person::is_east_asian;

/// The first term or fixed text of a group.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Lead {
    /// Text that stands in the style.
    Value,
    /// A term that begins with a letter.
    Word,
    /// Another term, such as "§".
    Symbol,
    /// A term that stands around each number, such as "[%s]".
    Around,
}

impl Lead {
    pub(super) fn of_term(term: &str) -> Self {
        // These scripts do not separate words with spaces.
        let is_letter = |c: char| c.is_alphabetic() && !is_east_asian(c);
        if term.contains("%s") {
            Lead::Around
        } else if term.starts_with(is_letter) {
            Lead::Word
        } else {
            Lead::Symbol
        }
    }
}

/// The result of a trial.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Verdict {
    /// The group has no test.
    Untested,
    Fails,
    Passes {
        follows_number: bool,
    },
}

/// A group whose output is on trial.
#[derive(Clone, Copy, Debug)]
pub(super) struct Trial {
    /// The first lead and the length of the text in front of it.
    lead: Option<(Lead, usize)>,
    follows_number: bool,
    /// It contains a variable that starts with a number.
    has_number: bool,
    /// The number of variables that were used up before.
    used: usize,
    wants_suffix: bool,
}

impl Walker<'_> {
    /// Starts a trial if the group that begins has a test. Its frame must not
    /// be there yet.
    pub(super) fn begin_trial(&mut self, node: u32) -> Result<()> {
        if self.tests(node).next().is_none() {
            return Ok(());
        }
        self.charge(self.out.marks.len() / BYTES_PER_STEP + self.memory.frames.len())?;
        let follows_number = self.follows_number();
        self.memory.trials.push(Trial {
            lead: None,
            follows_number,
            has_number: false,
            used: self.memory.used.len(),
            wants_suffix: self.wants_suffix,
        });
        Ok(())
    }

    /// The tests of a group and the result that each must have.
    fn tests(&self, node: u32) -> impl Iterator<Item = (GroupTest, bool)> + use<'_> {
        self.setup
            .style
            .extras(node)
            .iter()
            .filter_map(|extra| match extra {
                (_, Extra::Require(test)) => Some((*test, true)),
                (_, Extra::Reject(test)) => Some((*test, false)),
                _ => None,
            })
    }

    /// Whether the output in front of the next element ends with a number.
    /// The delimiters and prefixes of groups that are still empty do not count.
    fn follows_number(&self) -> bool {
        let mut end = self.out.place();
        // Styles often put the same content into two groups with opposite
        // tests. Both must see the same text, or both could be shown.
        if let Some((text, follows_number)) = self.memory.passed
            && text == end.text
        {
            return follows_number;
        }
        for frame in self.memory.frames.iter().rev() {
            if end.text > frame.first.text {
                break;
            }
            if frame.kind == FrameKind::Group {
                end = frame.piece.start;
            }
        }
        end.text > 0 && (end.text == self.memory.number_end || ends_with_digit(self.out, end))
    }

    /// Notes what may be the first term or fixed text of the group on trial.
    pub(super) fn lead(&mut self, lead: Lead) {
        let at = self.out.text.len();
        if let Some(trial) = self.memory.trials.last_mut() {
            trial.lead.get_or_insert((lead, at));
        }
    }

    /// Notes that a number was added to the output, in any form.
    pub(super) fn note_number(&mut self, number: &str, has_affix: bool) {
        let is_digit = |c: char| c.is_ascii_digit();
        if number.ends_with(is_digit) && !has_affix {
            self.memory.number_end = self.out.text.len();
        }
        if let Some(trial) = self.memory.trials.last_mut() {
            trial.has_number |= number.starts_with(is_digit);
        }
    }

    /// Forgets what stood in a part that was removed.
    pub(super) fn forget_lead(&mut self, from: Place) {
        self.memory.number_end = 0;
        if let Some(trial) = self.memory.trials.last_mut() {
            trial.lead = trial.lead.filter(|(_, at)| *at < from.text);
        }
    }

    /// Ends the trial of a group whose output starts at `start`, with its
    /// content at `content`.
    pub(super) fn end_trial(&mut self, node: u32, start: Place, content: Place) -> Verdict {
        if self.tests(node).next().is_none() {
            return Verdict::Untested;
        }
        let Some(trial) = self.memory.trials.pop() else {
            return Verdict::Untested;
        };
        let text = self.out.text.get(content.text..).unwrap_or_default();
        let mut lead = trial.lead.map(|(lead, _)| lead);
        if lead.is_none() && trial.has_number && !text.starts_with(char::is_alphanumeric) {
            // A prefix such as "(" separates it well enough.
            lead = Some(Lead::Symbol);
        }
        let is_number = trial.has_number || text.starts_with(|c: char| c.is_ascii_digit());
        let comma = self.setup.style.csl_m_options.require_comma_on_symbol;
        let symbol_needs_comma = match comma {
            Some(RequireComma::Always) => true,
            Some(RequireComma::AfterNumber) => trial.follows_number,
            Some(RequireComma::Never) | None => false,
        };
        let is_symbol = matches!(lead, Some(Lead::Symbol | Lead::Around));
        let mut tests = self.tests(node);
        let stays = tests.all(|(test, expected)| {
            let holds = match test {
                GroupTest::CommaSafe if is_symbol => symbol_needs_comma,
                GroupTest::CommaSafe => trial.follows_number || lead == Some(Lead::Word),
                GroupTest::CommaSafeNumbersOnly if is_symbol => symbol_needs_comma,
                GroupTest::CommaSafeNumbersOnly => {
                    trial.follows_number && lead.is_none() && is_number
                }
                GroupTest::EmptyLabel => lead.is_none(),
                GroupTest::EmptyLabelNoDecor => matches!(lead, None | Some(Lead::Around)),
            };
            holds == expected
        });
        drop(tests);
        if stays {
            // It is a part of the group around it as well.
            if let Some(outer) = self.memory.trials.last_mut() {
                outer.lead = outer.lead.or(trial.lead);
                outer.has_number |= trial.has_number;
            }
        } else {
            self.out.cut(start);
            self.memory.used.truncate(trial.used);
            self.wants_suffix = trial.wants_suffix;
            self.forget_lead(start);
            return Verdict::Fails;
        }
        Verdict::Passes {
            follows_number: trial.follows_number,
        }
    }
}

/// Whether the text up to `end` has a digit of its own as the last character,
/// which is neither an affix nor raised or lowered.
fn ends_with_digit(out: &Buffer, end: Place) -> bool {
    let text = out.text.get(..end.text).unwrap_or_default();
    if !text.ends_with(|c: char| c.is_ascii_digit()) {
        return false;
    }
    // Looks that end behind the digit, and others that end before it.
    let (mut around, mut before) = (0_usize, 0_usize);
    let mut is_own = None;
    for mark in out.marks.iter().take(end.marks).rev() {
        let is_behind = mark.at as usize == end.text;
        match mark.kind {
            MarkKind::Seam { affix } if !is_behind => _ = is_own.get_or_insert(!affix),
            MarkKind::Seam { .. } | MarkKind::Quote(..) | MarkKind::CloseQuote => {}
            MarkKind::Close | MarkKind::CloseMarkup if is_behind => around += 1,
            MarkKind::Close | MarkKind::CloseMarkup => before += 1,
            _ if before > 0 => before -= 1,
            MarkKind::Open(Look::Align(align)) | MarkKind::Toggle(Look::Align(align))
                if around > 0 && align != VerticalAlign::Baseline =>
            {
                return false;
            }
            _ => around = around.saturating_sub(1),
        }
        if around == 0 && is_own.is_some() {
            break;
        }
    }
    is_own.unwrap_or(false)
}
