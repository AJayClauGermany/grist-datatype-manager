//! The choices of a column, in the JSON where Grist keeps them next to other options.

use std::str::FromStr;

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

const CHOICES: &str = "choices";
const STYLES: &str = "choiceOptions";
const FILL: &str = "fillColor";
const TEXT: &str = "textColor";

/// The colours of a choice. Without one, Grist uses its standard colour.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[cfg_attr(feature = "wasm", derive(tsify::Tsify))]
pub struct Colors {
    /// The background.
    pub fill: Option<Color>,
    /// The text on it.
    pub text: Option<Color>,
}

/// A colour such as "#16B378". Parsing is the only way to get one.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[cfg_attr(feature = "wasm", derive(tsify::Tsify))]
#[serde(try_from = "String", into = "String")]
pub struct Color(String);

/// Something else than "#" and six hexadecimal digits.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("a colour is written as #16B378")]
pub struct NotAColor;

impl FromStr for Color {
    type Err = NotAColor;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        match text.strip_prefix('#') {
            Some(digits) if digits.len() == 6 && digits.bytes().all(|b| b.is_ascii_hexdigit()) => {
                // Grist writes them like this.
                Ok(Self(text.to_ascii_uppercase()))
            }
            _ => Err(NotAColor),
        }
    }
}

impl TryFrom<String> for Color {
    type Error = NotAColor;

    fn try_from(text: String) -> Result<Self, Self::Error> {
        text.parse()
    }
}

impl From<Color> for String {
    fn from(Color(text): Color) -> Self {
        text
    }
}

/// The options of a column or page.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Options(Map<String, Value>);

/// The options are not what Grist writes, so changing them could lose something.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Unreadable;

impl FromStr for Options {
    type Err = Unreadable;

    fn from_str(json: &str) -> Result<Self, Self::Err> {
        if json.trim().is_empty() {
            return Ok(Self(Map::new()));
        }
        let Ok(options) = serde_json::from_str::<Map<_, _>>(json) else {
            return Err(Unreadable);
        };
        let are_choices = match options.get(CHOICES) {
            None | Some(Value::Null) => true,
            Some(Value::Array(choices)) => choices.iter().all(Value::is_string),
            Some(_) => false,
        };
        let are_styles = match options.get(STYLES) {
            None | Some(Value::Null) => true,
            Some(Value::Object(styles)) => styles.values().all(|s| s.is_object() || s.is_null()),
            Some(_) => false,
        };
        if are_choices && are_styles {
            Ok(Self(options))
        } else {
            Err(Unreadable)
        }
    }
}

impl Options {
    /// The choices, in their order.
    pub(crate) fn choices(&self) -> impl Iterator<Item = &str> {
        self.0
            .get(CHOICES)
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
    }

    pub(crate) fn offers(&self, choice: &str) -> bool {
        self.choices().any(|other| other == choice)
    }

    pub(crate) fn colors(&self, choice: &str) -> Colors {
        let color = |key| {
            let style = self.0.get(STYLES)?.get(choice)?;
            style.get(key)?.as_str()?.parse().ok()
        };
        Colors {
            fill: color(FILL),
            text: color(TEXT),
        }
    }

    /// Adds a choice at the end, unless it is there.
    pub(crate) fn add(&mut self, choice: &str, colors: &Colors) {
        if self.offers(choice) {
            return;
        }
        let choices = self.0.entry(CHOICES).or_insert(Value::Null);
        if choices.is_null() {
            *choices = Value::Array(Vec::new());
        }
        if let Value::Array(choices) = choices {
            choices.push(choice.into());
        }
        // Colours that a choice of this name had before are not what was approved.
        self.forget(choice);
        self.paint(choice, colors);
    }

    /// Removes a choice and its colours.
    pub(crate) fn remove(&mut self, choice: &str) {
        if let Some(Value::Array(choices)) = self.0.get_mut(CHOICES) {
            choices.retain(|other| other != choice);
        }
        self.forget(choice);
    }

    /// Changes the colours of a choice, and nothing else about it, such as bold text.
    pub(crate) fn paint(&mut self, choice: &str, colors: &Colors) {
        if self.colors(choice) == *colors {
            return;
        }
        let styles = self.0.entry(STYLES).or_insert(Value::Null);
        if styles.is_null() {
            *styles = Value::Object(Map::new());
        }
        let Value::Object(styles) = styles else {
            return;
        };
        let style = styles.entry(choice).or_insert(Value::Null);
        if style.is_null() {
            *style = Value::Object(Map::new());
        }
        if let Value::Object(style) = style {
            for (key, color) in [(FILL, &colors.fill), (TEXT, &colors.text)] {
                match color {
                    Some(Color(color)) => {
                        style.insert(key.to_owned(), color.as_str().into());
                    }
                    None => {
                        style.shift_remove(key);
                    }
                }
            }
        }
    }

    fn forget(&mut self, choice: &str) {
        if let Some(Value::Object(styles)) = self.0.get_mut(STYLES) {
            styles.shift_remove(choice);
        }
    }

    pub(crate) fn to_json(&self) -> String {
        Value::Object(self.0.clone()).to_string()
    }
}
