use crate::science::Num;
use bigdecimal::Zero;

pub const PRECISION: u64 = 32;

pub fn format_number(value: &Num, scientific: bool) -> String {
    let n = value.with_prec(PRECISION).normalized();
    let exponent = n.digits() as i64 - n.fractional_digit_count() - 1;
    if scientific || !(-31..32).contains(&exponent) {
        if n.is_zero() {
            return "0e+0".into();
        }
        let notation = n.to_scientific_notation();
        let mantissa = notation.split_once('e').unwrap().0;
        format!("{mantissa}e{exponent:+}")
    } else {
        n.to_plain_string()
    }
}

pub fn group(text: &str, base: u32) -> String {
    let size = if matches!(base, 10 | 8) { 3 } else { 4 };
    let separator = if base == 10 { ',' } else { ' ' };
    let (sign, unsigned) = text.strip_prefix('-').map_or(("", text), |s| ("-", s));
    let end = unsigned.find(['.', 'e']).unwrap_or(unsigned.len());
    let mut grouped = sign.to_owned();
    for (i, c) in unsigned[..end].chars().enumerate() {
        if i > 0 && (end - i) % size == 0 {
            grouped.push(separator);
        }
        grouped.push(c);
    }
    grouped.push_str(&unsigned[end..]);
    grouped
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn display_omits_unneeded_decimal_points() {
        for (input, expected) in [
            ("42", "42"),
            ("0.00", "0"),
            ("-1.234e45", "-1.234e+45"),
            ("1e-40", "1e-40"),
        ] {
            assert_eq!(format_number(&input.parse().unwrap(), false), expected);
        }
        assert_eq!(format_number(&123.into(), true), "1.23e+2");
        assert_eq!(group("-12345.600", 10), "-12,345.600");
        assert_eq!(group("FFF00FF", 16), "FFF 00FF");
    }
}
