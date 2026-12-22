use bigdecimal::{ToPrimitive, Zero};

pub type Num = bigdecimal::BigDecimal;
pub type Answer = Result<Num, &'static str>;

const INVALID: &str = "Invalid input for function";
const DIV_ZERO: &str = "Cannot divide by zero";
const OVERFLOW: &str = "Overflow";

// Bound both coefficient size and scale before aligning decimal places.
fn check(x: &Num) -> Result<(), &'static str> {
    if x.fractional_digit_count().unsigned_abs() > 10_000 || x.digits() > 10_000 {
        return Err(OVERFLOW);
    }
    Ok(())
}

fn checked(x: Num) -> Answer {
    check(&x)?;
    Ok(x)
}

fn float(x: &Num) -> Result<f64, &'static str> {
    x.to_f64()
        .filter(|v| v.is_finite() && (*v != 0.0 || x.is_zero()))
        .ok_or(OVERFLOW)
}

fn decimal(v: f64) -> Answer {
    if v.is_nan() {
        return Err(INVALID);
    }
    if !v.is_finite() {
        return Err(OVERFLOW);
    }
    // Avoid displaying binary rounding noise from transcendental functions.
    format!("{v:.14e}")
        .parse::<Num>()
        .map(|n| n.normalized())
        .map_err(|_| OVERFLOW)
}

fn pi() -> Num {
    "3.14159265358979323846264338327950288419716939937510"
        .parse()
        .unwrap()
}

fn trig(key: &str, x: &Num, angle: &str, inv: bool, hyp: bool) -> Answer {
    if hyp {
        if inv && key == "cos" && x < &Num::from(1) {
            return Err(INVALID);
        }
        let v = float(x)?;
        return decimal(match (key, inv) {
            ("sin", false) => v.sinh(),
            ("cos", false) => v.cosh(),
            ("tan", false) => v.tanh(),
            ("sin", true) => v.asinh(),
            ("cos", true) => v.acosh(),
            ("tan", true) if v.abs() < 1.0 => v.atanh(),
            _ => return Err(INVALID),
        });
    }
    let quarter = match angle {
        "Degrees" => Num::from(90),
        "Grads" => Num::from(100),
        "Radians" => pi() / Num::from(2),
        _ => return Err(INVALID),
    };
    let right = std::f64::consts::FRAC_PI_2;
    if inv {
        if key != "tan" && x.abs() > Num::from(1) {
            return Err(INVALID);
        }
        let v = float(x)?;
        let radians = match key {
            "sin" => v.asin(),
            "cos" => v.acos(),
            _ => v.atan(),
        };
        if angle == "Radians" {
            return checked(decimal(radians / right)? * quarter);
        }
        return decimal(radians / right * float(&quarter)?);
    }
    // Reduce in decimal so exact right angles don't acquire a spurious cosine.
    let reduced = x % (&quarter * 4);
    if (&reduced % &quarter).is_zero() {
        let q = (reduced / quarter).to_i32().ok_or(OVERFLOW)?.rem_euclid(4) as usize;
        return match key {
            "sin" => Ok([0, 1, 0, -1][q].into()),
            "cos" => Ok([1, 0, -1, 0][q].into()),
            _ if q % 2 == 1 => Err(INVALID),
            _ => Ok(Num::zero()),
        };
    }
    let v = float(&reduced)? / float(&quarter)? * right;
    decimal(match key {
        "sin" => v.sin(),
        "cos" => v.cos(),
        _ => v.tan(),
    })
}

fn dms(x: &Num, inv: bool) -> Answer {
    let magnitude = x.abs();
    let degrees = magnitude.with_scale(0);
    let (from, to) = if inv { (100, 60) } else { (60, 100) };
    let minutes = (magnitude - &degrees) * Num::from(from);
    let whole = minutes.with_scale(0);
    let seconds = (minutes - &whole) * Num::from(from);
    if whole >= Num::from(60) || seconds >= Num::from(60) {
        return Err(INVALID);
    }
    let result = degrees + (whole + seconds / Num::from(to)) / Num::from(to);
    checked(if x < &Num::zero() { -result } else { result })
}

pub fn unary(key: &str, x: &Num, angle: &str, inv: bool, hyp: bool) -> Answer {
    check(x)?;
    match key {
        "sin" | "cos" | "tan" => trig(key, x, angle, inv, hyp),
        "pi" => Ok(if inv { pi() * 2 } else { pi() }),
        "log" if inv => power(&10.into(), x, false),
        "ln" if inv => nonzero_result(float(x)?.exp()),
        "log" | "ln" if x <= &Num::zero() => Err(INVALID),
        "log" => decimal(float(x)?.log10()),
        "ln" => decimal(float(x)?.ln()),
        "dms" => dms(x, inv),
        "Int" if inv => Ok(x - x.with_scale(0)),
        "Int" => Ok(x.with_scale(0)),
        "x^2" if inv => x.sqrt().ok_or(INVALID),
        "x^3" if inv => Ok(x.cbrt()),
        "x^2" => checked(x * x),
        "x^3" => checked(x * x * x),
        "sqrt" => x.sqrt().ok_or(INVALID),
        "1/x" if x.is_zero() => Err(DIV_ZERO),
        "1/x" => checked(Num::from(1) / x),
        "n!" if x < &Num::zero() || !x.is_integer() => Err(INVALID),
        "n!" => {
            let n = x.to_u32().filter(|&n| n <= 3249).ok_or(OVERFLOW)?;
            Ok((2..=n).fold(Num::from(1), |p, i| p * i))
        }
        _ => Err(INVALID),
    }
}

// Nonzero bases and exponentials cannot produce zero except by underflow.
fn nonzero_result(v: f64) -> Answer {
    if v == 0.0 { Err(OVERFLOW) } else { decimal(v) }
}

pub fn power(x: &Num, y: &Num, root: bool) -> Answer {
    check(x)?;
    check(y)?;
    if y.is_zero() {
        return if root { Err(DIV_ZERO) } else { Ok(1.into()) };
    }
    if x.is_zero() {
        return if y < &Num::zero() {
            Err(DIV_ZERO)
        } else {
            Ok(Num::zero())
        };
    }
    if !root && y.is_integer() {
        let exponent = y
            .to_i64()
            .filter(|v| v.unsigned_abs() <= 100_000)
            .ok_or(OVERFLOW)?;
        return checked(x.powi(exponent));
    }
    if root && y == &Num::from(2) {
        return x.sqrt().ok_or(INVALID);
    }
    if root && y == &Num::from(3) {
        return Ok(x.cbrt());
    }
    let negative = x < &Num::zero();
    if negative && !(root && y.is_integer() && !(y % Num::from(2)).is_zero()) {
        return Err(INVALID);
    }
    let v = float(y)?;
    let result = float(x)?.abs().powf(if root { v.recip() } else { v });
    nonzero_result(if negative { -result } else { result })
}

pub fn statistic(key: &str, values: &[Num], inv: bool) -> Answer {
    if values.is_empty() || (key == "s" && !inv && values.len() < 2) {
        return Err(INVALID);
    }
    if values.len() > 100_000 {
        return Err(OVERFLOW);
    }
    let n = Num::from(values.len() as u64);
    let mut sum = Num::zero();
    let mut squares = Num::zero();
    for value in values {
        check(value)?;
        sum += value;
        if inv || key == "s" {
            squares += value * value;
        }
    }
    match key {
        "Sum" => checked(if inv { squares } else { sum }),
        "Ave" => checked((if inv { squares } else { sum }) / n),
        "s" => {
            // Keep the numerator exact; Inv selects population rather than sample.
            let numerator = &n * squares - &sum * &sum;
            let denominator = if inv { &n * &n } else { &n * (&n - 1) };
            checked((numerator / denominator).sqrt().ok_or(INVALID)?)
        }
        _ => Err(INVALID),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn num(s: &str) -> Num {
        s.parse().unwrap()
    }
    fn op(key: &str, x: &str, inv: bool) -> Answer {
        unary(key, &num(x), "Degrees", inv, false)
    }

    #[test]
    fn angles_and_poles() {
        assert_eq!(op("sin", "30", false), Ok(num("0.5")));
        assert_eq!(op("cos", "0.5", true), Ok(60.into()));
        assert_eq!(op("tan", "-450", false), Err(INVALID));
        assert_eq!(
            unary("sin", &100.into(), "Grads", false, false),
            Ok(1.into())
        );
        assert_eq!(
            unary("cos", &pi(), "Radians", false, false),
            Ok((-1).into())
        );
        let right = unary("sin", &1.into(), "Radians", true, false).unwrap();
        assert_eq!(unary("tan", &right, "Radians", false, false), Err(INVALID));
        assert_eq!(op("pi", "0", true), Ok(pi() * 2));
        assert_eq!(op("sin", "2", true), Err(INVALID));
    }

    #[test]
    fn hyperbolic_ignores_angle_unit() {
        for key in ["sin", "cos", "tan"] {
            let y = unary(key, &1.into(), "Degrees", false, true).unwrap();
            let x = unary(key, &y, "Grads", true, true).unwrap();
            assert!((x - Num::from(1)).abs() < num("1e-13"));
        }
        assert_eq!(unary("tan", &1.into(), "Radians", true, true), Err(INVALID));
    }

    #[test]
    fn signed_parts_and_sexagesimal() {
        assert_eq!(op("Int", "-1.25", false), Ok((-1).into()));
        assert_eq!(op("Int", "-1.25", true), Ok(num("-0.25")));
        assert_eq!(op("dms", "-12.345", false), Ok(num("-12.2042")));
        assert_eq!(op("dms", "-12.2042", true), Ok(num("-12.345")));
        assert_eq!(op("dms", "0.596", true), Err(INVALID));
    }

    #[test]
    fn logs_powers_and_roots() {
        assert_eq!(op("log", "100", false), Ok(2.into()));
        assert_eq!(op("log", "-2", true), Ok(num("0.01")));
        assert_eq!(op("ln", "0", false), Err(INVALID));
        assert_eq!(op("ln", "0", true), Ok(1.into()));
        assert_eq!(op("sqrt", "-1", false), Err(INVALID));
        assert_eq!(op("x^2", "1.1", false), Ok(num("1.21")));
        assert_eq!(op("x^3", "-8", true), Ok((-2).into()));
        assert_eq!(power(&(-2).into(), &3.into(), false), Ok((-8).into()));
        assert_eq!(power(&(-32).into(), &5.into(), true), Ok((-2).into()));
        assert_eq!(power(&(-2).into(), &4.into(), true), Err(INVALID));
        assert_eq!(power(&9.into(), &num("0.5"), false), Ok(3.into()));
        assert_eq!(power(&9.into(), &0.into(), true), Err(DIV_ZERO));
        assert_eq!(power(&0.into(), &(-1).into(), false), Err(DIV_ZERO));
    }

    #[test]
    fn limits_and_factorials() {
        assert_eq!(op("1/x", "0", false), Err(DIV_ZERO));
        assert_eq!(op("n!", "0", false), Ok(1.into()));
        assert_eq!(op("n!", "5", false), Ok(120.into()));
        assert_eq!(op("n!", "2.5", false), Err(INVALID));
        assert_eq!(op("n!", "3250", false), Err(OVERFLOW));
        assert_eq!(op("Int", "1e999999999", false), Err(OVERFLOW));
        assert_eq!(power(&2.into(), &100001.into(), false), Err(OVERFLOW));
    }

    #[test]
    fn sample_population_and_moments() {
        let data = [1.into(), 2.into(), 3.into()];
        assert_eq!(statistic("Sum", &data, false), Ok(6.into()));
        assert_eq!(statistic("Sum", &data, true), Ok(14.into()));
        assert_eq!(statistic("Ave", &data, false), Ok(2.into()));
        assert_eq!(
            statistic("Ave", &data, true),
            Ok(Num::from(14) / Num::from(3))
        );
        assert_eq!(statistic("s", &data, false), Ok(1.into()));
        assert_eq!(statistic("s", &[1.into(), 3.into()], true), Ok(1.into()));
        assert_eq!(statistic("s", &data[..1], false), Err(INVALID));
        assert_eq!(statistic("Ave", &[], true), Err(INVALID));
    }
}
