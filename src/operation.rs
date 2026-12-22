use crate::science::{self, Answer, Num};
use bigdecimal::{ToPrimitive, Zero};

pub fn priority(op: &str) -> u8 {
    match op {
        "Or" | "Xor" => 1,
        "And" => 2,
        "Lsh" | "Rsh" => 3,
        "+" | "-" => 4,
        "*" | "/" | "Mod" => 5,
        "x^y" | "root" => 6,
        _ => 0,
    }
}

pub fn mask(bits: u32) -> u64 {
    u64::MAX >> (64 - bits)
}

pub fn word(n: &Num, bits: u32) -> u64 {
    let modulus = Num::from(1u128 << bits);
    let remainder = n.with_scale(0) % modulus;
    remainder.to_i128().unwrap() as u64 & mask(bits)
}

pub fn calculate(a: &Num, op: &str, b: &Num, bits: u32, integer: bool) -> Answer {
    let n = match op {
        "+" => a + b,
        "-" => a - b,
        "*" => a * b,
        "/" if a.is_zero() && b.is_zero() => return Err("Result of function is undefined"),
        "/" | "Mod" if b.is_zero() => return Err("Cannot divide by zero"),
        "/" => a / b,
        "Mod" => a % b,
        "x^y" | "root" => science::power(a, b, op == "root")?,
        _ => {
            let (left, right) = (word(a, bits), word(b, bits));
            Num::from(
                match op {
                    "And" => left & right,
                    "Or" => left | right,
                    "Xor" => left ^ right,
                    "Lsh" | "Rsh" if right >= bits as u64 => 0,
                    "Lsh" => left << right,
                    "Rsh" => left >> right,
                    _ => return Err("Invalid input for function"),
                } & mask(bits),
            )
        }
    };
    bounded(n, bits, integer)
}

pub fn bounded(n: Num, bits: u32, integer: bool) -> Answer {
    let exponent = n.digits() as i64 - n.fractional_digit_count() - 1;
    if n.is_zero() {
        Ok(Num::zero())
    } else if exponent.unsigned_abs() > 9999 {
        Err("Overflow")
    } else if integer {
        Ok(word(&n, bits).into())
    } else {
        Ok(n.with_prec(64).normalized())
    }
}

/// Each open parenthesis starts a fresh precedence stack.
#[derive(Default)]
pub struct Expression {
    pending: Vec<(Num, &'static str)>,
    groups: Vec<Vec<(Num, &'static str)>>,
    repeat: Option<(&'static str, Num)>,
}

impl Expression {
    pub fn depth(&self) -> usize {
        self.groups.len()
    }

    pub fn left(&self) -> Option<&Num> {
        self.pending.last().map(|(n, _)| n)
    }

    pub fn fresh_entry(&mut self) {
        self.repeat = None;
    }

    pub fn open(&mut self) {
        self.groups.push(std::mem::take(&mut self.pending));
        self.repeat = None;
    }

    pub fn push(
        &mut self,
        value: Num,
        op: &'static str,
        replace: bool,
        mode: Arithmetic,
    ) -> Answer {
        self.repeat = None;
        let value = if replace {
            self.pending.pop().map_or(value, |(left, _)| left)
        } else {
            value
        };
        let threshold = if mode.scientific { priority(op) } else { 1 };
        let result = self.reduce(value, threshold, mode)?;
        self.pending.push((result.clone(), op));
        Ok(result)
    }

    fn reduce(&mut self, mut value: Num, threshold: u8, mode: Arithmetic) -> Answer {
        while self
            .pending
            .last()
            .is_some_and(|(_, op)| priority(op) >= threshold)
        {
            let (left, op) = self.pending.pop().unwrap();
            if threshold == 0 {
                self.repeat = Some((op, value.clone()));
            }
            value = calculate(&left, op, &value, mode.bits, mode.integer)?;
        }
        Ok(value)
    }

    pub fn finish(&mut self, mut value: Num, close: bool, mode: Arithmetic) -> Answer {
        if close && self.groups.is_empty() {
            return Ok(value);
        }
        if self.pending.is_empty()
            && self.groups.is_empty()
            && let Some((op, rhs)) = &self.repeat
        {
            return calculate(&value, op, rhs, mode.bits, mode.integer);
        }
        loop {
            value = self.reduce(value, 0, mode)?;
            let Some(outer) = self.groups.pop() else {
                break;
            };
            self.pending = outer;
            if close {
                self.repeat = None;
                break;
            }
        }
        Ok(value)
    }
}

#[derive(Clone, Copy)]
pub struct Arithmetic {
    pub scientific: bool,
    pub integer: bool,
    pub bits: u32,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn standard_is_immediate_but_scientific_uses_precedence() {
        for (scientific, expected) in [(false, 20), (true, 14)] {
            let mut expr = Expression::default();
            let mode = Arithmetic {
                scientific,
                bits: 64,
                integer: false,
            };
            expr.push(2.into(), "+", false, mode).unwrap();
            expr.push(3.into(), "*", false, mode).unwrap();
            assert_eq!(expr.finish(4.into(), false, mode), Ok(expected.into()));
        }
    }

    #[test]
    fn integer_results_wrap_at_the_selected_width() {
        assert_eq!(word(&(-1).into(), 64), u64::MAX);
        assert_eq!(
            calculate(&65535.into(), "*", &2.into(), 16, true),
            Ok(65534.into())
        );
        assert_eq!(
            calculate(&1.into(), "Lsh", &65.into(), 64, true),
            Ok(0.into())
        );
        assert_eq!(
            calculate(&15.into(), "Xor", &3.into(), 8, true),
            Ok(12.into())
        );
    }
}
