//! `@import` at-rule rendering.

use std::fmt;

/// Render an `@import url [supports] [media];` statement.
pub fn render(
    f: &mut fmt::Formatter<'_>,
    url: &str,
    supports: Option<&str>,
    media: Option<&str>,
) -> fmt::Result {
    write!(f, "@import \"{}\"", url)?;
    if let Some(sup) = supports {
        write!(f, " supports({})", sup)?;
    }
    if let Some(m) = media {
        write!(f, " {}", m)?;
    }
    f.write_str(";")
}
