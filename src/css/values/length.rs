//! `Length` — a CSS length value with a unit.
//!
//! The value, unit set, parsing and formatting come from `tokens-length`;
//! this module adds mrk-css's convenience constructors and keeps the
//! `Length::pct` / `Length::inches` names while mapping them to
//! `tokens_length::Unit::Percent` and `Unit::In`.

use std::fmt;
use std::str::FromStr;

use tokens_length::Unit;

use super::numeric::FloatConvert;

pub use tokens_length::ParseError as LengthParseError;
pub use tokens_length::Unit as LengthUnit;

/// A CSS length value backed by `tokens-length`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Length(tokens_length::Length);

macro_rules! length_constructors {
    ($($doc:literal $name:ident => $unit:ident),+ $(,)?) => {
        $(
            #[doc = $doc]
            pub fn $name(value: f32) -> Result<Self, LengthParseError> {
                Self::new(value, LengthUnit::$unit)
            }
        )+
    };
}

impl Length {
    /// Construct a length, rejecting NaN and infinite values.
    pub fn new(value: f32, unit: LengthUnit) -> Result<Self, LengthParseError> {
        tokens_length::Length::new(value, unit).map(Length)
    }

    /// Parse a CSS length token such as `8px`, `1.5rem`, `50%` or `2fr`.
    pub fn parse(input: &str) -> Result<Self, LengthParseError> {
        tokens_length::Length::parse(input).map(Length)
    }

    /// Return the magnitude.
    pub fn value(self) -> f32 {
        self.0.value()
    }

    /// Return the unit.
    pub fn unit(self) -> LengthUnit {
        self.0.unit()
    }

    /// Whether the magnitude is zero.
    pub fn is_zero(self) -> bool {
        self.0.is_zero()
    }

    length_constructors! {
        "Construct from pixels (`px`)." px => Px,
        "Construct from ems (`em`)." em => Em,
        "Construct from rems (`rem`)." rem => Rem,
        "Construct from ex (`ex`)." ex => Ex,
        "Construct from ch (`ch`)." ch => Ch,
        "Construct from cap (`cap`)." cap => Cap,
        "Construct from rcap (`rcap`)." rcap => Rcap,
        "Construct from lh (`lh`)." lh => Lh,
        "Construct from rlh (`rlh`)." rlh => Rlh,
        "Construct from vw (`vw`)." vw => Vw,
        "Construct from vh (`vh`)." vh => Vh,
        "Construct from vmin (`vmin`)." vmin => Vmin,
        "Construct from vmax (`vmax`)." vmax => Vmax,
        "Construct from vi (`vi`)." vi => Vi,
        "Construct from vb (`vb`)." vb => Vb,
        "Construct from svw (`svw`)." svw => Svw,
        "Construct from svh (`svh`)." svh => Svh,
        "Construct from svmin (`svmin`)." svmin => Svmin,
        "Construct from svmax (`svmax`)." svmax => Svmax,
        "Construct from svi (`svi`)." svi => Svi,
        "Construct from svb (`svb`)." svb => Svb,
        "Construct from lvw (`lvw`)." lvw => Lvw,
        "Construct from lvh (`lvh`)." lvh => Lvh,
        "Construct from lvmin (`lvmin`)." lvmin => Lvmin,
        "Construct from lvmax (`lvmax`)." lvmax => Lvmax,
        "Construct from lvi (`lvi`)." lvi => Lvi,
        "Construct from lvb (`lvb`)." lvb => Lvb,
        "Construct from dvw (`dvw`)." dvw => Dvw,
        "Construct from dvh (`dvh`)." dvh => Dvh,
        "Construct from dvmin (`dvmin`)." dvmin => Dvmin,
        "Construct from dvmax (`dvmax`)." dvmax => Dvmax,
        "Construct from dvi (`dvi`)." dvi => Dvi,
        "Construct from dvb (`dvb`)." dvb => Dvb,
        "Construct from cqw (`cqw`)." cqw => Cqw,
        "Construct from cqh (`cqh`)." cqh => Cqh,
        "Construct from cqi (`cqi`)." cqi => Cqi,
        "Construct from cqb (`cqb`)." cqb => Cqb,
        "Construct from cqmin (`cqmin`)." cqmin => Cqmin,
        "Construct from cqmax (`cqmax`)." cqmax => Cqmax,
        "Construct from percent (`%`)." pct => Percent,
        "Construct from centimeters (`cm`)." cm => Cm,
        "Construct from millimeters (`mm`)." mm => Mm,
        "Construct from inches (`in`)." inches => In,
        "Construct from points (`pt`)." pt => Pt,
        "Construct from picas (`pc`)." pc => Pc,
        "Construct from quarter-millimeters (`q`)." q => Q,
        "Construct from grid fractional units (`fr`)." fr => Fr,
    }
}

impl Default for Length {
    fn default() -> Self {
        match tokens_length::Length::new(0.0, Unit::Px) {
            Ok(length) => Length(length),
            Err(_) => unreachable!("0.0 is finite"),
        }
    }
}

impl fmt::Display for Length {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(&self.0, f)
    }
}

impl FromStr for Length {
    type Err = LengthParseError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::parse(s)
    }
}

impl From<tokens_length::Length> for Length {
    fn from(length: tokens_length::Length) -> Self {
        Length(length)
    }
}

impl From<Length> for tokens_length::Length {
    fn from(length: Length) -> Self {
        length.0
    }
}

impl FloatConvert for Length {
    fn to_f64(self) -> f64 {
        f64::from(self.value())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ALL_UNITS: [(&str, LengthUnit); 48] = [
        ("px", LengthUnit::Px),
        ("cm", LengthUnit::Cm),
        ("mm", LengthUnit::Mm),
        ("in", LengthUnit::In),
        ("pt", LengthUnit::Pt),
        ("pc", LengthUnit::Pc),
        ("q", LengthUnit::Q),
        ("em", LengthUnit::Em),
        ("rem", LengthUnit::Rem),
        ("ex", LengthUnit::Ex),
        ("ch", LengthUnit::Ch),
        ("cap", LengthUnit::Cap),
        ("rcap", LengthUnit::Rcap),
        ("lh", LengthUnit::Lh),
        ("rlh", LengthUnit::Rlh),
        ("vw", LengthUnit::Vw),
        ("vh", LengthUnit::Vh),
        ("vmin", LengthUnit::Vmin),
        ("vmax", LengthUnit::Vmax),
        ("vi", LengthUnit::Vi),
        ("vb", LengthUnit::Vb),
        ("svw", LengthUnit::Svw),
        ("svh", LengthUnit::Svh),
        ("svmin", LengthUnit::Svmin),
        ("svmax", LengthUnit::Svmax),
        ("svi", LengthUnit::Svi),
        ("svb", LengthUnit::Svb),
        ("lvw", LengthUnit::Lvw),
        ("lvh", LengthUnit::Lvh),
        ("lvmin", LengthUnit::Lvmin),
        ("lvmax", LengthUnit::Lvmax),
        ("lvi", LengthUnit::Lvi),
        ("lvb", LengthUnit::Lvb),
        ("dvw", LengthUnit::Dvw),
        ("dvh", LengthUnit::Dvh),
        ("dvmin", LengthUnit::Dvmin),
        ("dvmax", LengthUnit::Dvmax),
        ("dvi", LengthUnit::Dvi),
        ("dvb", LengthUnit::Dvb),
        ("cqw", LengthUnit::Cqw),
        ("cqh", LengthUnit::Cqh),
        ("cqi", LengthUnit::Cqi),
        ("cqb", LengthUnit::Cqb),
        ("cqmin", LengthUnit::Cqmin),
        ("cqmax", LengthUnit::Cqmax),
        ("fr", LengthUnit::Fr),
        ("%", LengthUnit::Percent),
        ("", LengthUnit::Number),
    ];

    #[test]
    fn all_units_parse_format_and_construct() {
        for (suffix, unit) in ALL_UNITS {
            let input = format!("1.5{suffix}");
            let parsed = Length::parse(&input).unwrap();
            assert_eq!(parsed.unit(), unit, "unit for {input:?}");
            assert_eq!(parsed.to_string(), input, "display for {input:?}");
            assert_eq!(Length::new(1.5, unit).unwrap(), parsed);
            assert_eq!(LengthUnit::from_suffix(suffix), Some(unit));
        }
    }

    #[test]
    fn legacy_constructor_names_map_to_tokens_length_units() {
        assert_eq!(Length::px(4.0).unwrap().unit(), LengthUnit::Px);
        assert_eq!(Length::pct(50.0).unwrap().unit(), LengthUnit::Percent);
        assert_eq!(Length::pct(50.0).unwrap().to_string(), "50%");
        assert_eq!(Length::inches(1.0).unwrap().unit(), LengthUnit::In);
        assert_eq!(Length::inches(1.0).unwrap().to_string(), "1in");
        assert_eq!(Length::fr(2.0).unwrap().unit(), LengthUnit::Fr);
        assert_eq!(Length::fr(2.0).unwrap().to_string(), "2fr");
    }

    #[test]
    fn all_constructors_accept_finite_and_reject_non_finite() {
        type Ctor = fn(f32) -> Result<Length, LengthParseError>;
        let cases: [(Ctor, LengthUnit); 47] = [
            (Length::px, LengthUnit::Px),
            (Length::cm, LengthUnit::Cm),
            (Length::mm, LengthUnit::Mm),
            (Length::inches, LengthUnit::In),
            (Length::pt, LengthUnit::Pt),
            (Length::pc, LengthUnit::Pc),
            (Length::q, LengthUnit::Q),
            (Length::em, LengthUnit::Em),
            (Length::rem, LengthUnit::Rem),
            (Length::ex, LengthUnit::Ex),
            (Length::ch, LengthUnit::Ch),
            (Length::cap, LengthUnit::Cap),
            (Length::rcap, LengthUnit::Rcap),
            (Length::lh, LengthUnit::Lh),
            (Length::rlh, LengthUnit::Rlh),
            (Length::vw, LengthUnit::Vw),
            (Length::vh, LengthUnit::Vh),
            (Length::vmin, LengthUnit::Vmin),
            (Length::vmax, LengthUnit::Vmax),
            (Length::vi, LengthUnit::Vi),
            (Length::vb, LengthUnit::Vb),
            (Length::svw, LengthUnit::Svw),
            (Length::svh, LengthUnit::Svh),
            (Length::svmin, LengthUnit::Svmin),
            (Length::svmax, LengthUnit::Svmax),
            (Length::svi, LengthUnit::Svi),
            (Length::svb, LengthUnit::Svb),
            (Length::lvw, LengthUnit::Lvw),
            (Length::lvh, LengthUnit::Lvh),
            (Length::lvmin, LengthUnit::Lvmin),
            (Length::lvmax, LengthUnit::Lvmax),
            (Length::lvi, LengthUnit::Lvi),
            (Length::lvb, LengthUnit::Lvb),
            (Length::dvw, LengthUnit::Dvw),
            (Length::dvh, LengthUnit::Dvh),
            (Length::dvmin, LengthUnit::Dvmin),
            (Length::dvmax, LengthUnit::Dvmax),
            (Length::dvi, LengthUnit::Dvi),
            (Length::dvb, LengthUnit::Dvb),
            (Length::cqw, LengthUnit::Cqw),
            (Length::cqh, LengthUnit::Cqh),
            (Length::cqi, LengthUnit::Cqi),
            (Length::cqb, LengthUnit::Cqb),
            (Length::cqmin, LengthUnit::Cqmin),
            (Length::cqmax, LengthUnit::Cqmax),
            (Length::fr, LengthUnit::Fr),
            (Length::pct, LengthUnit::Percent),
        ];
        for (ctor, unit) in cases {
            let length = ctor(1.5).unwrap();
            assert_eq!(length.unit(), unit);
            assert_eq!(length.to_string(), format!("1.5{}", unit.suffix()));
            assert!(ctor(f32::NAN).is_err());
            assert!(ctor(f32::INFINITY).is_err());
            assert!(ctor(f32::NEG_INFINITY).is_err());
        }
    }

    #[test]
    fn rejects_non_finite_and_unknown_input() {
        assert!(Length::px(f32::NAN).is_err());
        assert!(Length::px(f32::INFINITY).is_err());
        assert!(Length::new(f32::NEG_INFINITY, LengthUnit::Px).is_err());
        assert!(Length::parse("").is_err());
        assert!(Length::parse("12xyz").is_err());
        assert!(Length::parse("1.5").is_ok());
    }

    #[test]
    fn display_default_and_from_str() {
        assert_eq!(Length::px(4.0).unwrap().to_string(), "4px");
        assert_eq!(Length::default(), Length::px(0.0).unwrap());
        let parsed: Length = "2rem".parse().unwrap();
        assert_eq!(parsed, Length::rem(2.0).unwrap());
        assert_eq!(parsed.value(), 2.0);
        assert!(parsed.unit() == LengthUnit::Rem);
        assert!(Length::px(0.0).unwrap().is_zero());
    }

    #[test]
    fn conversions_and_float_convert() {
        let inner: tokens_length::Length = Length::px(4.0).unwrap().into();
        assert_eq!(Length::from(inner), Length::px(4.0).unwrap());
        assert_eq!(Length::px(4.0).unwrap().to_f64(), 4.0);
        assert_eq!(Length::em(1.5).unwrap().to_f64(), 1.5);
    }
}
