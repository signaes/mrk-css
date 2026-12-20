//! `@font-face` at-rule rendering.

use std::fmt;

use super::write_children;
use crate::css::declaration::Declaration;

/// Render a `@font-face { ... }` block.
pub fn render(f: &mut fmt::Formatter<'_>, declarations: &[Declaration]) -> fmt::Result {
    f.write_str("@font-face {")?;
    write_children(f, declarations)?;
    f.write_str("}")
}
