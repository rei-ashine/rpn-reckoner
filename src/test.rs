use crate::{Error, eval, eval_located};

#[test]
fn test_binary_operators() {
    assert_eq!(eval("1 2 +"), Ok(3.0));
    assert_eq!(eval("1 2 -"), Ok(-1.0));
    assert_eq!(eval("2 3 *"), Ok(6.0));
    assert_eq!(eval("6 2 /"), Ok(3.0));
    assert_eq!(eval("5 3 %"), Ok(2.0));

    assert_eq!(eval("2 3 ^"), Ok(8.0));
    assert_eq!(eval("5 2 **"), Ok(25.0));
}

#[test]
fn test_operator_semantics() {
    // `%` is the remainder of truncated division: the sign follows the dividend
    assert_eq!(eval("-7 3 %"), Ok(-1.0));
    assert_eq!(eval("7 -3 %"), Ok(1.0));
    assert_eq!(eval("7.5 2 %"), Ok(1.5));

    // `^` and `**` are real-number powers
    assert_eq!(eval("2 -2 ^"), Ok(0.25));
    assert_eq!(eval("4 0.5 **"), Ok(2.0));

    // Any finite number syntax accepted by `str::parse::<f64>`
    assert_eq!(eval(".5 .5 +"), Ok(1.0));
    assert_eq!(eval("5. 1 +"), Ok(6.0));
    assert_eq!(eval("1E3"), Ok(1000.0));
}

#[test]
fn test_unary_operators() {
    assert_eq!(eval("9 sqrt"), Ok(3.0));
    assert_eq!(eval("2 sqrt"), Ok(2_f64.sqrt()));
    assert_eq!(eval("0 sqrt"), Ok(0.0));
    assert_eq!(eval("-3 abs"), Ok(3.0));
    assert_eq!(eval("3 abs"), Ok(3.0));
    assert_eq!(eval("3 neg"), Ok(-3.0));
    assert_eq!(eval("-3 neg"), Ok(3.0));

    // Unary operators act on the top of the stack only
    assert_eq!(eval("1 9 sqrt +"), Ok(4.0));
    assert_eq!(eval("5 2 neg -"), Ok(7.0));
    assert_eq!(eval("16 sqrt sqrt"), Ok(2.0));

    // The square root of a negative number is not finite
    assert_eq!(eval("-1 sqrt"), Err(non_finite_result("sqrt")));
    assert_eq!(eval("sqrt"), Err(not_enough_operands("sqrt")));
    assert_eq!(eval("abs"), Err(not_enough_operands("abs")));
    assert_eq!(eval("neg"), Err(not_enough_operands("neg")));

    // Names are case-sensitive
    assert_eq!(eval("9 SQRT"), Err(Error::InvalidToken("SQRT".to_string())));
}

#[test]
fn test_factorial_operator() {
    assert_eq!(eval("4 !"), Ok(24.0));
    assert_eq!(eval("4 ! 2 +"), Ok(26.0));
    assert_eq!(eval("6 4 ! +"), Ok(30.0));

    assert_eq!(eval("0 !"), Ok(1.0));
}

#[test]
fn test_compound_expressions() {
    assert_eq!(eval("5 2 - 3 +"), Ok(6.0));
    assert_eq!(eval("5 2 3 ^ +"), Ok(13.0));
}

#[test]
fn test_number_formats() {
    assert_eq!(eval("-3 2 +"), Ok(-1.0));
    assert_eq!(eval("+5"), Ok(5.0));
    assert_eq!(eval("2.5 2 *"), Ok(5.0));
    assert_eq!(eval("1e3 2 *"), Ok(2000.0));
}

#[test]
fn test_white_space() {
    assert_eq!(eval("  1\t2\n+  "), Ok(3.0));
    assert_eq!(eval("\u{3000}1 2 +"), Ok(3.0));
}

#[test]
fn test_errors() {
    assert_eq!(eval("a + 2"), Err(Error::InvalidToken("a".to_string())));
    assert_eq!(eval(""), Err(Error::NoResult));
    assert_eq!(eval("1 2 3"), Err(Error::TooManyValues));

    assert_eq!(eval("+"), Err(not_enough_operands("+")));
    assert_eq!(eval("1 +"), Err(not_enough_operands("+")));
    assert_eq!(eval("!"), Err(not_enough_operands("!")));

    assert_eq!(eval("0 4 !"), Err(Error::TooManyValues));
}

#[test]
fn test_non_finite() {
    // Non-finite numbers are rejected as input
    for token in ["inf", "-inf", "+inf", "infinity", "nan", "NaN", "1e400"] {
        assert_eq!(
            eval(token),
            Err(Error::NonFiniteNumber(token.to_string())),
            "{token}"
        );
    }
    assert_eq!(
        eval("inf !"),
        Err(Error::NonFiniteNumber("inf".to_string()))
    );

    // Non-finite results are errors, wherever they occur
    assert_eq!(eval("1 0 /"), Err(non_finite_result("/")));
    assert_eq!(eval("-1 0 /"), Err(non_finite_result("/")));
    assert_eq!(eval("0 0 /"), Err(non_finite_result("/")));
    assert_eq!(eval("5 0 %"), Err(non_finite_result("%")));
    assert_eq!(eval("-8 0.333 ^"), Err(non_finite_result("^")));
    assert_eq!(eval("1e308 10 *"), Err(non_finite_result("*")));
    assert_eq!(eval("1 0 / -1 ^"), Err(non_finite_result("/")));
    assert_eq!(eval("1 0 / x"), Err(non_finite_result("/")));
    assert_eq!(eval("171 !"), Err(non_finite_result("!")));

    // Large but finite values are still fine
    assert_eq!(eval("1e308"), Ok(1e308));
    assert!(eval("170 !").is_ok_and(f64::is_finite));
}

#[test]
fn test_factorial_operand() {
    for (expression, value) in [
        ("2.5 !", 2.5),
        ("0.4 !", 0.4),
        ("0.5 !", 0.5),
        ("-1 !", -1.0),
    ] {
        assert_eq!(
            eval(expression),
            Err(Error::InvalidFactorialOperand(value)),
            "{expression}"
        );
    }
    assert_eq!(eval("-0 !"), Ok(1.0));
    assert_eq!(eval("1e3 1e3 / !"), Ok(1.0));
}

#[test]
fn test_error_messages() {
    assert_eq!(
        not_enough_operands("+").to_string(),
        "Not enough operands for operator '+'"
    );
    assert_eq!(
        Error::InvalidToken("a".to_string()).to_string(),
        "Invalid token: a"
    );
    assert_eq!(
        Error::NonFiniteNumber("inf".to_string()).to_string(),
        "Not a finite number: inf"
    );
    assert_eq!(
        non_finite_result("/").to_string(),
        "Result of operator '/' is not a finite number"
    );
    assert_eq!(
        Error::InvalidFactorialOperand(2.5).to_string(),
        "Factorial requires a non-negative integer, got 2.5"
    );
    assert_eq!(Error::NoResult.to_string(), "No result.");
    assert_eq!(
        Error::TooManyValues.to_string(),
        "Too many values in the stack."
    );
}

#[test]
fn test_error_location() {
    for (expression, failed) in [
        ("1 2 x", Some((4, "x"))),
        ("+", Some((0, "+"))),
        ("1 sqrt +", Some((7, "+"))),
        ("inf 1 +", Some((0, "inf"))),
        ("1 0 / 2 /", Some((4, "/"))),
        ("2.5 !", Some((4, "!"))),
        ("4 neg sqrt", Some((6, "sqrt"))),
        // The first of two equal tokens fails here, the second one below
        ("0 0 / 1 /", Some((4, "/"))),
        ("1 1 / 0 /", Some((8, "/"))),
        // Offsets count bytes: U+3000 takes 3, and `\u{e9}` takes 2
        ("  1\t2\n\u{3000}\u{e9}", Some((9, "\u{e9}"))),
        ("", None),
        ("1 2", None),
    ] {
        let located = eval_located(expression).unwrap_err();
        let found = located
            .span
            .clone()
            .map(|span| (span.start, &expression[span]));
        assert_eq!(found, failed, "{expression:?}");
        assert_eq!(located.to_string(), located.error.to_string());
    }
    assert_eq!(eval_located("1 2 +"), Ok(3.0));
}

fn not_enough_operands(operator: &str) -> Error {
    Error::NotEnoughOperands {
        operator: operator.to_string(),
    }
}

fn non_finite_result(operator: &str) -> Error {
    Error::NonFiniteResult {
        operator: operator.to_string(),
    }
}

/// Evaluates many pseudo-random expressions and checks invariants that must hold
/// for every input: `eval` never panics, and every successful result is finite.
#[test]
fn test_random_expressions() {
    const TOKENS: [&str; 27] = [
        "0", "1", "2", "-3", "2.5", "-0", "0.5", "1e3", "1e308", "170", "171", "inf", "nan",
        "1e400", "+", "-", "*", "/", "%", "^", "**", "!", "sqrt", "abs", "neg", "x", "++",
    ];
    const SEPARATORS: [&str; 4] = [" ", "  ", "\t", "\n"];

    // A fixed-seed linear congruential generator keeps the test deterministic
    let mut state: u64 = 0x2545_F491_4F6C_DD1D;
    let mut next = |bound: usize| {
        state = state
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (state >> 33) as usize % bound
    };

    for _ in 0..20_000 {
        let length = next(10);
        let expression = (0..length)
            .map(|_| TOKENS[next(TOKENS.len())])
            .collect::<Vec<_>>()
            .join(SEPARATORS[next(SEPARATORS.len())]);

        let located = eval_located(&expression);
        if let Err(error) = &located {
            let whole = matches!(error.error, Error::NoResult | Error::TooManyValues);
            assert_eq!(error.span.is_none(), whole, "{expression:?}");
            if let Some(span) = error.span.clone() {
                assert!(TOKENS.contains(&&expression[span]), "{expression:?}");
            }
        }
        assert_eq!(located.map_err(Error::from), eval(&expression));

        match eval(&expression) {
            Ok(value) => assert!(value.is_finite(), "{expression:?} => {value}"),
            Err(error) => assert!(!error.to_string().is_empty(), "{expression:?}"),
        }
    }
}
