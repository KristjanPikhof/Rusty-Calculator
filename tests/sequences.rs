use rusty_calculator::Calculator;

fn run(scientific: bool, keys: &'static str) -> String {
    let mut calc = Calculator::default();
    calc.switch(scientific);
    for key in keys.split_whitespace() {
        calc.press(key);
    }
    calc.display()
}

#[test]
fn only_show_a_trailing_point_during_decimal_entry() {
    for scientific in [false, true] {
        assert_eq!(run(scientific, ""), "0");
        assert_eq!(run(scientific, "4 2"), "42");
        assert_eq!(run(scientific, "4 2 ."), "42.");
        assert_eq!(run(scientific, "4 2 . 5"), "42.5");
        assert_eq!(run(scientific, "4 2 . 0 ="), "42");
        assert_eq!(run(scientific, "4 2 . Clear"), "0");
    }
}

#[test]
fn xp_percent_replaces_the_second_operand() {
    // Microsoft KB 132984 and Raymond Chen's 2008-01-10 explanation.
    for (keys, result) in [
        ("5 0 0 * 5 %", "25"),
        ("5 0 0 * 5 % =", "12500"),
        ("7 2 + 5 %", "3.6"),
        ("7 2 + 5 % =", "75.6"),
        ("7 2 - 2 0 % + 5 % =", "60.48"),
    ] {
        assert_eq!(run(false, keys), result, "{keys}");
    }
}

#[test]
fn editing_memory_and_repeated_operations() {
    for (keys, result) in [
        ("1 2 + 3 4 CE 5 =", "17"),
        ("1 2 3 Backspace", "12"),
        ("1 2 + 3 Clear 4", "4"),
        ("2 + 3 = = =", "11"),
        ("2 + 3 * 4 =", "20"),
        ("2 + * 5 =", "10"),
        ("5 * =", "25"),
        ("0 . 1 + . 2 =", "0.3"),
        (". 0 5 0", "0.050"),
        ("4 MS 3 M+ Clear MR", "7"),
        ("9 sqrt + 4 1/x =", "3.25"),
    ] {
        assert_eq!(run(false, keys), result, "{keys}");
    }
    let mut calc = Calculator::default();
    for key in ["4", "2", "MS"] {
        calc.press(key);
    }
    calc.switch(true);
    assert_eq!(calc.display(), "0");
    calc.press("MR");
    assert_eq!(calc.display(), "42");
}

#[test]
fn pasting_a_signed_operand_preserves_the_pending_operation() {
    let mut calc = Calculator::default();
    calc.press("3");
    calc.press("*");
    assert!(calc.paste_number("-1,200.5"));
    calc.press("=");
    assert_eq!(calc.display(), "-3601.5");
    assert!(!calc.paste_number("2+3="));
}

#[test]
fn unicode_minus_in_pasted_numbers_is_a_sign_not_subtraction() {
    for (input, expected) in [("−2", "-6"), ("−1,5e−1", "-0.45")] {
        let mut calc = Calculator::default();
        calc.press("3");
        calc.press("*");
        assert!(calc.paste_number(input));
        calc.press("=");
        assert_eq!(calc.display(), expected);
        assert!(!calc.paste_number("3−2="));
    }
}

#[test]
fn pasting_distinguishes_decimal_commas_from_display_grouping() {
    let mut calc = Calculator::default();
    for (input, expected) in [
        ("1,5", "1.5"),
        ("0,125", "0.125"),
        ("-1,25E+2", "-125"),
        ("1,234", "1234"),
        ("1,234,567.8", "1234567.8"),
    ] {
        assert!(calc.paste_number(input), "{input}");
        assert_eq!(calc.display(), expected, "{input}");
    }
}

#[test]
fn oversized_pasted_exponents_are_not_replayed_as_keystrokes() {
    let mut calc = Calculator::default();
    for input in ["1e10000", "1E-10000", "1e+9223372036854775808"] {
        assert!(calc.paste_number(input), "{input}");
        assert_eq!(calc.display(), "Overflow");
        calc.press("CE");
    }
    assert!(calc.paste_number("1e9999"));
    assert_eq!(calc.display(), "1e+9999");
}

#[test]
fn errors_latch_until_cleared() {
    for scientific in [false, true] {
        assert_eq!(run(scientific, "1 / 0 = 5"), "Cannot divide by zero");
        assert_eq!(
            run(scientific, "0 / 0 ="),
            "Result of function is undefined"
        );
        assert_eq!(run(scientific, "1 / 0 = CE 2 + 3 ="), "5");
    }
    assert_eq!(run(false, "1 +/- sqrt"), "Invalid input for function");
    assert_eq!(run(true, "9 0 tan"), "Invalid input for function");
}

#[test]
fn statistics_box_gates_data_and_can_recall_a_sample() {
    let mut calc = Calculator::default();
    calc.switch(true);
    assert!(!calc.enabled("Dat"));
    for key in ["Sta", "4", "Dat", "2", "Dat", "Ave"] {
        calc.press(key);
    }
    assert_eq!(calc.display(), "3");
    calc.load_sample(0);
    assert_eq!(calc.display(), "4");
    calc.stats = None;
    assert!(!calc.enabled("Ave"));
}

#[test]
fn statistics_recall_uses_the_displayed_integer_without_changing_the_sample() {
    let mut calc = Calculator::default();
    calc.switch(true);
    for key in [
        "Sta", "1", ".", "5", "Dat", "2", "5", "7", "Dat", "Hex", "2", "*",
    ] {
        calc.press(key);
    }
    calc.load_sample(0);
    assert_eq!(calc.display(), "1");
    calc.press("=");
    assert_eq!(calc.display(), "2");
    for key in ["Byte", "2", "/"] {
        calc.press(key);
    }
    calc.load_sample(1);
    calc.press("=");
    assert_eq!(calc.display(), "2");
    calc.press("Dec");
    calc.load_sample(0);
    assert_eq!(calc.display(), "1.5");
}

#[test]
fn scientific_sequences() {
    for (keys, result) in [
        ("2 + 3 * 4 =", "14"),
        ("( 2 + 3 ) * 4 =", "20"),
        ("2 * ( 3 + ( 1 + 4 ) ) =", "16"),
        ("3 0 sin", "0.5"),
        (". 5 Inv sin", "30"),
        ("9 Inv x^2", "3"),
        ("2 7 Inv x^y 3 =", "3"),
        ("1 Exp 3 +/-", "1e-3"),
        ("1 Exp 3 +/- + 1 =", "1.001"),
        ("Sta 1 Dat 2 Dat 3 Dat Ave", "2"),
        ("Sta 1 Dat 2 Dat 3 Dat Inv Sum", "14"),
        ("2 5 5 Hex", "FF"),
        ("2 5 5 Hex Oct", "377"),
        ("2 5 5 Hex Bin", "11111111"),
        ("Hex Byte F F + 1 =", "0"),
        ("Hex Word F F F F * 2 =", "FFFE"),
        ("Hex C Dec", "12"),
        ("Bin 1 2 0 3", "10"),
        ("Hex Byte 0 Not", "FF"),
    ] {
        assert_eq!(run(true, keys), result, "{keys}");
    }
}
