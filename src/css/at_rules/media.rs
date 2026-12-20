//! `@media` at-rule rendering.

use std::fmt;

use super::{RuleOrAtRule, write_children};

/// Render a `@media (query) { ... }` block.
pub fn render(f: &mut fmt::Formatter<'_>, query: &str, rules: &[RuleOrAtRule]) -> fmt::Result {
    write!(f, "@media {} {{", query)?;
    write_children(f, rules)?;
    f.write_str("}")
}
