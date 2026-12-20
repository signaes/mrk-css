//! `@supports` at-rule rendering.

use std::fmt;

use super::{RuleOrAtRule, write_children};

/// Render a `@supports (condition) { ... }` block.
pub fn render(f: &mut fmt::Formatter<'_>, condition: &str, rules: &[RuleOrAtRule]) -> fmt::Result {
    let condition = condition.trim();
    // CSS requires the condition to be wrapped in parentheses. The
    // macro path already supplies them, but the builder API may not.
    f.write_str("@supports ")?;
    if condition.starts_with('(') && condition.ends_with(')') {
        f.write_str(condition)?;
    } else {
        write!(f, "({})", condition)?;
    }
    f.write_str(" {")?;
    write_children(f, rules)?;
    f.write_str("}")
}
