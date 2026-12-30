//! Turns the text of a formula into a syntax tree, like Grist does.

use ruff_python_ast::{
    Stmt,
    visitor::{Visitor, walk_stmt},
};
use ruff_text_size::{Ranged, TextRange, TextSize};

use super::Fault;

/// Grist replaces `$Name` with this and the name, before Python reads it.
pub(super) const DOLLAR: &str = "DOLLAR";
/// Longer formulas are not read, in bytes. Grist would not get far with them either.
const LONGEST: usize = 50_000;
/// Enough for the longest formula, if every sign in it is another level.
#[cfg(not(target_family = "wasm"))]
pub(super) const ROOM: usize = 256 * 1024 * 1024;

/// A formula that Python can read.
pub(super) struct Source {
    text: String,
    pub(super) body: Vec<Stmt>,
}

impl Source {
    pub(super) fn parse(code: &str) -> Result<Self, Fault> {
        if code.len() > LONGEST {
            return Err(Fault::TooLong);
        }
        let text = replace_dollars(&dedent(code));
        let source = match ruff_python_parser::parse_module(&text) {
            Ok(module) => Self {
                body: module.into_syntax().body.into_iter().collect(),
                text,
            },
            Err(error) => {
                return Err(Fault::Syntax {
                    line: line(&text, error.location.start()),
                    message: error.error.to_string().replace(DOLLAR, "$"),
                });
            }
        };
        source.check_result()?;
        Ok(source)
    }

    /// Where something starts, counting from 1.
    pub(super) fn line(&self, part: &impl Ranged) -> u32 {
        line(&self.text, part.start())
    }

    /// What someone wrote there.
    pub(super) fn text(&self, range: TextRange) -> String {
        self.text
            .get(range.to_std_range())
            .unwrap_or_default()
            .replace(DOLLAR, "$")
    }

    /// Grist returns the last line if it is a value. Otherwise something has to say `return`.
    fn check_result(&self) -> Result<(), Fault> {
        struct Returns(bool);
        impl<'a> Visitor<'a> for Returns {
            fn visit_stmt(&mut self, statement: &'a Stmt) {
                self.0 |= statement.is_return_stmt();
                walk_stmt(self, statement);
            }
        }
        match self.body.last() {
            Some(last) if !last.is_expr_stmt() => {
                let mut returns = Returns(false);
                returns.visit_body(&self.body);
                if returns.0 {
                    Ok(())
                } else {
                    Err(Fault::NoResult {
                        line: self.line(last),
                    })
                }
            }
            Some(_) | None => Ok(()),
        }
    }
}

fn line(text: &str, offset: TextSize) -> u32 {
    let before = text.bytes().take(offset.to_usize());
    let breaks = before.filter(|byte| *byte == b'\n').count();
    u32::try_from(breaks).unwrap_or(u32::MAX).saturating_add(1)
}

/// Removes the spaces that all lines start with.
fn dedent(code: &str) -> String {
    let shared = code
        .lines()
        .filter(|line| !line.trim().is_empty())
        .map(|line| line.split_once(|c| c != ' ' && c != '\t'))
        .map(|split| split.map_or("", |(indent, _)| indent))
        .reduce(|one, other| if one.len() < other.len() { one } else { other })
        .unwrap_or_default();
    code.lines()
        .map(|line| {
            line.strip_prefix(shared)
                .unwrap_or_else(|| line.trim_start())
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// Turns `$Name` into a name that Python allows. Text and comments may contain it too, which has no
/// effect, because only names are looked at afterwards.
fn replace_dollars(code: &str) -> String {
    let mut parts = code.split('$');
    let mut text = parts.next().unwrap_or_default().to_owned();
    for part in parts {
        let is_name = part.starts_with(|c: char| c.is_ascii_alphabetic() || c == '_');
        text.push_str(if is_name { DOLLAR } else { "$" });
        text.push_str(part);
    }
    text
}
