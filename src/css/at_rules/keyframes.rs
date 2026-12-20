//! `@keyframes` at-rule rendering.

use std::fmt;

use super::{Keyframe, write_children};

/// Render a `@keyframes name { ... }` block.
pub fn render(f: &mut fmt::Formatter<'_>, name: &str, keyframes: &[Keyframe]) -> fmt::Result {
    write!(f, "@keyframes {} {{", name)?;
    write_children(f, keyframes)?;
    f.write_str("}")
}

/// Render an individual keyframe block.
pub fn render_keyframe(f: &mut fmt::Formatter<'_>, kf: &Keyframe) -> fmt::Result {
    for (i, sel) in kf.selectors.iter().enumerate() {
        if i > 0 {
            f.write_str(", ")?;
        }
        f.write_str(sel)?;
    }
    f.write_str(" {")?;
    for d in &kf.declarations {
        write!(f, "\n    {}", d)?;
    }
    if !kf.declarations.is_empty() {
        f.write_str("\n  ")?;
    }
    f.write_str("}")
}

#[cfg(test)]
mod tests {
    use std::borrow::Cow;

    use super::*;
    use crate::css::Declaration;
    use crate::css::properties::Value;
    use crate::css::values::Number;

    #[test]
    fn render_keyframe_with_declarations() {
        let kf = Keyframe {
            selectors: vec![Cow::Borrowed("from")],
            declarations: vec![Declaration::new(
                "opacity",
                Value::Number(Number::from(0.0)),
            )],
        };
        let s = kf.to_string();
        assert!(s.contains("from"));
        assert!(s.contains("opacity"));
    }

    #[test]
    fn render_keyframe_empty_declarations() {
        let kf = Keyframe {
            selectors: vec![Cow::Borrowed("from")],
            declarations: vec![],
        };
        let s = kf.to_string();
        assert!(s.contains("from"));
        assert!(!s.contains("opacity"));
    }

    #[test]
    fn render_keyframe_with_multiple_declarations() {
        let kf = Keyframe {
            selectors: vec![Cow::Borrowed("from")],
            declarations: vec![
                Declaration::new("opacity", Value::Number(Number::from(0.0))),
                Declaration::new("transform", Value::String("translateX(0)".into())),
            ],
        };
        let s = kf.to_string();
        assert!(s.contains("from"));
        assert!(s.contains("opacity"));
    }
}
