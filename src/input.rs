use super::*;
use rusty_calculator::DIGITS;

fn character(calc: &Calculator, ch: char) -> Option<&'static str> {
    if let Some(digit) = ch.to_digit(calc.base) {
        return Some(DIGITS[digit as usize]);
    }
    let sci = calc.scientific;
    Some(match ch.to_ascii_lowercase() {
        '+' => "+",
        '-' | '−' => "-",
        '*' | '×' => "*",
        '/' | '÷' => "/",
        '=' | '\n' => "=",
        '.' | ',' => ".",
        'r' => "1/x",
        '@' => {
            if sci {
                "x^2"
            } else {
                "sqrt"
            }
        }
        '%' => {
            if sci {
                "Mod"
            } else {
                "%"
            }
        }
        _ if !sci => return None,
        '(' => "(",
        ')' => ")",
        'i' => "Inv",
        'h' => "Hyp",
        's' => "sin",
        'o' => "cos",
        't' => "tan",
        'l' => "log",
        'n' => "ln",
        'p' => "pi",
        'x' => "Exp",
        'y' => "x^y",
        '!' => "n!",
        '#' | '$' => "x^3",
        ';' => "Int",
        ':' => "dms",
        '&' => "And",
        '|' => "Or",
        '^' => "Xor",
        '~' => "Not",
        '<' => "Lsh",
        'v' => "F-E",
        _ => return None,
    })
}

fn shortcut(calc: &Calculator, key: Key, mods: Modifiers) -> Option<&'static str> {
    if mods.ctrl || mods.command {
        return Some(match key {
            Key::L => "MC",
            Key::R => "MR",
            Key::M => "MS",
            Key::P => "M+",
            _ if !calc.scientific => return None,
            Key::S => "Sta",
            Key::A => "Ave",
            Key::T => "Sum",
            Key::D => "s",
            _ => return None,
        });
    }
    Some(match key {
        Key::Enter => "=",
        Key::Escape => "Clear",
        Key::Delete => "CE",
        Key::Backspace => "Backspace",
        Key::F9 => "+/-",
        _ if !calc.scientific => return None,
        Key::F5 => "Hex",
        Key::F6 => "Dec",
        Key::F7 => "Oct",
        Key::F8 => "Bin",
        Key::Insert => "Dat",
        Key::F12 if calc.base != 10 => "Qword",
        Key::F2 => {
            if calc.base == 10 {
                "Degrees"
            } else {
                "Dword"
            }
        }
        Key::F3 => {
            if calc.base == 10 {
                "Radians"
            } else {
                "Word"
            }
        }
        Key::F4 => {
            if calc.base == 10 {
                "Grads"
            } else {
                "Byte"
            }
        }
        _ => return None,
    })
}

impl Desktop {
    pub fn input(&mut self, ctx: &Context) {
        let popup = Popup::is_any_open(ctx);
        for event in ctx.input(|i| i.events.clone()) {
            match event {
                Event::Copy => ctx.copy_text(self.calc.display()),
                Event::Paste(text) => {
                    if !self.calc.paste_number(&text) {
                        self.type_keys(&text);
                    }
                }
                Event::Text(text) if !popup => self.type_keys(&text),
                Event::Key {
                    key,
                    pressed: true,
                    modifiers,
                    ..
                } if !popup => {
                    if modifiers.alt && matches!(key, Key::Num1 | Key::Num2) {
                        self.calc.switch(key == Key::Num2);
                        ctx.send_viewport_cmd(ViewportCommand::InnerSize(self.size()));
                    } else if let Some(action) = shortcut(&self.calc, key, modifiers) {
                        ctx.input_mut(|input| input.consume_key(modifiers, key));
                        self.calc.press(action);
                    }
                }
                _ => {}
            }
        }
    }

    fn type_keys(&mut self, text: &str) {
        for ch in text.chars().take(4096) {
            if let Some(key) = character(&self.calc, ch) {
                self.calc.press(key);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shortcuts_follow_the_visible_mode_and_base() {
        let mut app = Desktop::default();
        app.type_keys("72+5%=");
        assert_eq!(app.calc.display(), "75.6");
        app.calc.switch(true);
        app.type_keys("(2+3)*4=");
        assert_eq!(app.calc.display(), "20.");
        app.type_keys("30s");
        assert_eq!(app.calc.display(), "0.5");
        app.calc.press("Hex");
        app.type_keys("cafe");
        assert_eq!(app.calc.display(), "CAFE");
        assert_eq!(shortcut(&app.calc, Key::F3, Modifiers::NONE), Some("Word"));
    }
}
