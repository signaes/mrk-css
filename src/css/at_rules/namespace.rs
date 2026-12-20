//! `@namespace` at-rule rendering.

use std::fmt;

/// Render an `@namespace [prefix] url;` statement.
pub fn render(f: &mut fmt::Formatter<'_>, prefix: Option<&str>, url: &str) -> fmt::Result {
    f.write_str("@namespace")?;
    if let Some(p) = prefix {
        write!(f, " {}", p)?;
    }
    write!(f, " \"{}\";", url)
}
