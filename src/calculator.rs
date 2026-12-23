use crate::display::{self, PRECISION};
use crate::operation::{Arithmetic, Expression, bounded, mask, priority, word};
use crate::science::{self, Num};
use bigdecimal::Zero;

pub const DIGITS: [&str; 16] = [
    "0", "1", "2", "3", "4", "5", "6", "7", "8", "9", "A", "B", "C", "D", "E", "F",
];

pub struct Calculator {
    value: Num,
    entry: Option<String>,
    waiting: bool,
    expression: Expression,
    error: Option<&'static str>,
    memory: Num,
    pub scientific: bool,
    pub grouping: bool,
    pub inverse: bool,
    pub hyperbolic: bool,
    pub angle: &'static str,
    pub base: u32,
    pub bits: u32,
    exponential: bool,
    pub stats: Option<Vec<Num>>,
}

impl Default for Calculator {
    fn default() -> Self {
        Self {
            value: Num::zero(),
            entry: None,
            waiting: false,
            expression: Expression::default(),
            error: None,
            memory: Num::zero(),
            scientific: false,
            grouping: false,
            inverse: false,
            hyperbolic: false,
            angle: "Degrees",
            base: 10,
            bits: 64,
            exponential: false,
            stats: None,
        }
    }
}

impl Calculator {
    pub fn display(&self) -> String {
        if let Some(message) = self.error {
            return message.into();
        }
        let text = if let Some(entry) = &self.entry {
            entry.clone()
        } else if self.base == 10 {
            display::format_number(&self.value, self.exponential)
        } else {
            let n = word(&self.value, self.bits);
            match self.base {
                16 => format!("{n:X}"),
                8 => format!("{n:o}"),
                _ => format!("{n:b}"),
            }
        };
        if self.grouping {
            display::group(&text, self.base)
        } else {
            text
        }
    }

    pub fn load_sample(&mut self, index: usize) {
        if let Some(sample) = self.stats.as_ref().and_then(|v| v.get(index)) {
            self.value = if self.base == 10 {
                sample.clone()
            } else {
                word(sample, self.bits).into()
            };
            self.entry = None;
            self.waiting = false;
            self.expression.fresh_entry();
        }
    }

    pub fn has_memory(&self) -> bool {
        !self.memory.is_zero()
    }
    pub fn depth(&self) -> usize {
        self.expression.depth()
    }

    pub fn switch(&mut self, scientific: bool) {
        if self.scientific != scientific {
            *self = Self {
                scientific,
                memory: self.memory.clone(),
                grouping: self.grouping,
                ..Self::default()
            };
        }
    }

    pub fn enabled(&self, key: &str) -> bool {
        if let Some(digit) = DIGITS.iter().position(|&s| s == key) {
            return digit < self.base as usize;
        }
        match key {
            "Ave" | "Sum" | "s" | "Dat" => self.stats.is_some(),
            "." | "F-E" | "Exp" | "dms" | "sin" | "cos" | "tan" | "ln" | "log" | "pi" | "Hyp"
            | "x^y" | "x^2" | "x^3" | "1/x" | "n!" | "Int" => self.base == 10,
            _ => true,
        }
    }

    /// Paste a displayed result as one operand rather than treating its sign as subtraction.
    pub fn paste_number(&mut self, text: &str) -> bool {
        if self.error.is_some() || text.len() > 4096 {
            return true;
        }
        let mut compact = text.trim().replace(' ', "").replace('−', "-");
        let n = if self.base == 10 {
            if compact.contains(',') {
                // Prefer the calculator's own thousands grouping for ambiguous input like 1,234.
                let unsigned = compact.strip_prefix(['+', '-']).unwrap_or(&compact);
                let mantissa = unsigned.split(['e', 'E']).next().unwrap();
                let ungrouped = mantissa.replace(',', "");
                if !mantissa.starts_with('0') && display::group(&ungrouped, 10) == mantissa {
                    compact.retain(|c| c != ',');
                } else {
                    compact = compact.replace(',', ".");
                }
            }
            if let Some((_, exponent)) = compact.split_once(['e', 'E']) {
                let digits = exponent.strip_prefix(['+', '-']).unwrap_or(exponent);
                if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
                    return false;
                }
                if !digits.parse::<u32>().is_ok_and(|n| n <= 9999) {
                    self.error = Some("Overflow");
                    return true;
                }
            }
            let Ok(n) = compact.parse::<Num>() else {
                return false;
            };
            n
        } else {
            compact.retain(|c| c != ',');
            let Ok(n) = u64::from_str_radix(&compact, self.base) else {
                return false;
            };
            Num::from(n)
        };
        match bounded(n, self.bits, self.base != 10) {
            Ok(value) => {
                self.value = value;
                self.entry = None;
                self.waiting = false;
                self.expression.fresh_entry();
            }
            Err(message) => self.error = Some(message),
        }
        true
    }

    fn set_entry(&mut self, text: String) {
        let value = if self.base == 10 {
            let (mantissa, exp) = text.split_once('e').unwrap_or((&text, "0"));
            if mantissa.chars().filter(char::is_ascii_digit).count() > PRECISION as usize
                || exp.len() > 5
            {
                return;
            }
            let Ok(n) = text.parse::<Num>() else { return };
            n
        } else {
            let Ok(n) = u64::from_str_radix(&text, self.base) else {
                return;
            };
            if n > mask(self.bits) {
                return;
            }
            n.into()
        };
        self.expression.fresh_entry();
        self.value = value;
        self.entry = Some(text);
        self.waiting = false;
    }

    fn digit(&mut self, key: &str) {
        let mut text = self.entry.clone().unwrap_or_default();
        if key == "." {
            if text.contains(['.', 'e']) {
                return;
            }
            if text.is_empty() {
                text.push('0');
            }
        } else if matches!(text.as_str(), "0" | "-0")
            || text.ends_with("e+0")
            || text.ends_with("e-0")
        {
            text.pop();
        }
        text.push_str(key);
        self.set_entry(text);
    }

    pub fn press(&mut self, key: &'static str) {
        if !self.enabled(key) {
            return;
        }
        if key == "Clear" || (self.error.is_some() && key == "CE") {
            self.expression = Expression::default();
            self.error = None;
            self.value = Num::zero();
            self.entry = None;
            self.waiting = false;
            self.inverse = false;
            self.hyperbolic = false;
        } else if self.error.is_none() {
            self.error = self.apply(key).err();
        }
    }

    fn apply(&mut self, key: &'static str) -> Result<(), &'static str> {
        let mode = Arithmetic {
            scientific: self.scientific,
            integer: self.base != 10,
            bits: self.bits,
        };
        match key {
            "CE" => {
                self.entry = None;
                self.value = Num::zero();
                self.waiting = false;
                self.expression.fresh_entry();
            }
            "Backspace" => {
                if let Some(mut text) = self.entry.clone() {
                    if text.ends_with("e+0") || text.ends_with("e-0") {
                        text.truncate(text.len() - 3);
                    } else {
                        text.pop();
                    }
                    if text.is_empty() || text == "-" {
                        text = "0".into();
                    } else if text.ends_with(['+', '-']) {
                        text.push('0');
                    }
                    self.set_entry(text);
                }
            }
            "Exp" => {
                let mut text = self
                    .entry
                    .clone()
                    .unwrap_or_else(|| display::format_number(&self.value, false));
                if !text.contains('e') {
                    if text.ends_with('.') {
                        text.pop();
                    }
                    text.push_str("e+0");
                    self.set_entry(text);
                }
            }
            "+/-" if self.entry.is_some() && self.base == 10 => {
                let mut text = self.entry.clone().unwrap();
                if let Some(i) = text.find('e') {
                    let sign = if text.as_bytes()[i + 1] == b'+' {
                        "-"
                    } else {
                        "+"
                    };
                    text.replace_range(i + 1..i + 2, sign);
                } else if text.starts_with('-') {
                    text.remove(0);
                } else {
                    text.insert(0, '-');
                }
                self.set_entry(text);
            }
            "." => self.digit(key),
            _ if DIGITS.contains(&key) => self.digit(key),
            "MC" => self.memory = Num::zero(),
            "MS" | "M+" => {
                self.memory = if key == "MS" {
                    self.value.clone()
                } else {
                    bounded(&self.memory + &self.value, self.bits, mode.integer)?
                };
                self.entry = None;
            }
            "(" => {
                if self.depth() < 32 {
                    self.expression.open();
                    self.value = Num::zero();
                    self.waiting = false;
                    self.entry = None;
                }
            }
            "=" | ")" => {
                self.value = self
                    .expression
                    .finish(self.value.clone(), key == ")", mode)?;
                self.entry = None;
                self.waiting = false;
            }
            _ if priority(key) > 0 => {
                let op = match (key, self.inverse) {
                    ("x^y", true) => "root",
                    ("Lsh", true) => "Rsh",
                    _ => key,
                };
                self.inverse = false;
                self.value = self
                    .expression
                    .push(self.value.clone(), op, self.waiting, mode)?;
                self.entry = None;
                self.waiting = true;
            }
            "Hex" | "Dec" | "Oct" | "Bin" => {
                let base = match key {
                    "Hex" => 16,
                    "Dec" => 10,
                    "Oct" => 8,
                    _ => 2,
                };
                if base != self.base {
                    self.value = word(&self.value, self.bits).into();
                    self.base = base;
                    self.entry = None;
                }
            }
            "Qword" | "Dword" | "Word" | "Byte" => {
                self.bits = match key {
                    "Qword" => 64,
                    "Dword" => 32,
                    "Word" => 16,
                    _ => 8,
                };
                self.value = word(&self.value, self.bits).into();
                self.entry = None;
            }
            "Degrees" | "Radians" | "Grads" => self.angle = key,
            "Inv" => self.inverse = !self.inverse,
            "Hyp" => self.hyperbolic = !self.hyperbolic,
            "F-E" => {
                self.exponential = !self.exponential;
                self.entry = None;
            }
            "Sta" => {
                self.stats.get_or_insert_with(Vec::new);
            }
            "Dat" => {
                let samples = self.stats.as_mut().unwrap();
                if self.inverse {
                    samples.pop();
                    self.inverse = false;
                } else if samples.len() < 100_000 {
                    samples.push(self.value.clone());
                }
                self.entry = None;
            }
            _ => {
                let n = match key {
                    "MR" => self.memory.clone(),
                    "+/-" => -&self.value,
                    "%" => {
                        self.expression.left().cloned().unwrap_or_default() * &self.value
                            / Num::from(100)
                    }
                    "Not" => Num::from(!word(&self.value, self.bits) & mask(self.bits)),
                    "Sum" | "Ave" | "s" => {
                        science::statistic(key, self.stats.as_ref().unwrap(), self.inverse)?
                    }
                    _ => {
                        science::unary(key, &self.value, self.angle, self.inverse, self.hyperbolic)?
                    }
                };
                self.value = bounded(n, self.bits, mode.integer)?;
                self.expression.fresh_entry();
                self.entry = None;
                self.waiting = false;
                self.inverse = false;
                self.hyperbolic = false;
            }
        }
        Ok(())
    }
}
