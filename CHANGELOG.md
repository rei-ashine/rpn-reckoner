# Changelog

## 2.3.0 (2026-12-28)

- Added `eval_located`, which works like `eval` but returns a `LocatedError` with the byte range
  of the token that failed. `eval` and `Error` keep their types, so existing code is not affected.
- The message of `Error::InvalidToken` is now `Invalid token: x` instead of `Invalid operator: x`,
  because the token may also be a mistyped number such as `1_000`.
  The `Error` type is unchanged; only code that compares the message text is affected.
- REPL: on Windows, the banner and `--help` name Ctrl-Z and Enter, not Ctrl-D, as the keys that end the input.
- CI also runs the tests on macOS and Windows.
- Releases: GitHub releases now include prebuilt binaries for Linux, macOS and Windows,
  with their SHA-256 checksums in `SHA256SUMS`.

## 2.2.1 (2026-12-25)

- Command line: closing the output early (for example `| head -1`) now ends the program quietly.
  Previously it panicked, or printed `Error: Os { ... kind: BrokenPipe ... }`.
- Command line: an argument that is not valid UTF-8 is reported as an error (exit status 2)
  instead of a panic.
- Command line: input and output errors are reported as `rpn-reckoner: <message>`
  instead of Rust's debug format.
- Added end-to-end tests that run the binary (`tests/cli.rs`).

## 2.2.0 (2026-11-18)

- Added the unary operators `sqrt` (square root), `abs` (absolute value) and `neg` (negation).
  `-1 sqrt` is an error, like every other result that is not finite.
  These names were invalid tokens before, so no expression that evaluated in 2.1.0 changes its result.
- Command line: `rpn-reckoner <expression>` evaluates the expression, prints the result and exits.
  The arguments are joined with spaces, so `rpn-reckoner 3 4 +` works too.
  A failing expression prints the error to standard error and exits with status 1.
- Command line: when the input is not a terminal (for example a pipe), each line is evaluated
  and printed as one result per line, without the banner and prompt.
  Errors go to standard error with their line number, and the exit status is 1 if any line failed.
  Previously, piped input was shown with the banner and prompts.
- Command line: arguments that start with `--`, other than `--help` and `--version`, are still
  reported as unknown options (exit status 2). Other arguments are no longer rejected:
  they are evaluated as an expression.
- Documentation: the crate page now starts with a short summary, the package description
  mentions the command-line tool, and the README no longer embeds an image from an external site.

## 2.1.0 (2026-11-16)

- REPL: added the `-h`/`--help` and `-V`/`--version` options.
  Any other argument is now reported as an error (exit code 2) instead of being ignored.
- REPL: a line that is not valid UTF-8 is reported as an error instead of stopping the REPL.
- REPL: blank lines are ignored instead of reporting `No result.`
- REPL: the prompt line is ended when the input ends (Ctrl-D), so the shell prompt starts on a new line.
- Releases: pushing a version tag now also creates a GitHub release,
  with the version's CHANGELOG entry as the release notes.

## 2.0.2 (2026-11-02)

- REPL: `quit` and `exit` also leave the REPL, in addition to `q` and Ctrl-D.
- REPL: fix two characters in the start-up banner so the `R` and `P` match the colossal font.

## 2.0.1 (2026-11-02)

- Documentation: describe the operator rules (`%` keeps the sign of the dividend,
  `^`/`**` are real-number powers) and the accepted number syntax.
- README: show a text transcript of the REPL instead of an outdated screenshot.
- Releases are now published from GitHub Actions using crates.io trusted publishing.

## 2.0.0 (2026-10-12)

### Breaking changes

#### `eval` returns a typed error

`rpn_reckoner::eval` now returns `Result<f64, rpn_reckoner::Error>` instead of `Result<f64, String>`.

`Error` is a `#[non_exhaustive]` enum that implements `Display` and `std::error::Error`:

| Variant | `Display` message |
|---|---|
| `NotEnoughOperands { operator }` | `Not enough operands for operator '+'` |
| `InvalidToken(token)` | `Invalid operator: x` |
| `NonFiniteNumber(token)` (new) | `Not a finite number: inf` |
| `NonFiniteResult { operator }` (new) | `Result of operator '/' is not a finite number` |
| `InvalidFactorialOperand(value)` (new) | `Factorial requires a non-negative integer, got 2.5` |
| `NoResult` | `No result.` |
| `TooManyValues` | `Too many values in the stack.` |

The messages of the existing errors keep their previous wording,
but no longer start with `[Error] `.
The REPL still prints that prefix, so its error lines look the same as before.

#### Only finite numbers are accepted and produced

- Number tokens that are not finite (`inf`, `-inf`, `infinity`, `nan`, `1e400`, ...) are rejected.
- Any operator result that is not finite (division by zero, `0 0 /`, overflow, ...) is an error,
  reported at the operator that produced it. So `eval` only ever returns finite values.

#### Factorial is defined only for non-negative integers

- `!` on a value that is not a non-negative integer is an error.
  Previously such values were silently rounded (`2.5 !` gave `6`), or produced `NaN` for negative values.
- `-0 !` is still `1`, and `170 !` is still the largest factorial that fits in an `f64`.

#### Before and after

| Expression | 1.x | 2.0.0 |
|---|---|---|
| `1 0 /` | `Ok(inf)` | `Err(NonFiniteResult { operator: "/" })` |
| `0 0 /` | `Ok(NaN)` | `Err(NonFiniteResult { operator: "/" })` |
| `5 0 %` | `Ok(NaN)` | `Err(NonFiniteResult { operator: "%" })` |
| `1e308 10 *` | `Ok(inf)` | `Err(NonFiniteResult { operator: "*" })` |
| `171 !` | `Ok(inf)` | `Err(NonFiniteResult { operator: "!" })` |
| `1 0 / -1 ^` | `Ok(0.0)` | `Err(NonFiniteResult { operator: "/" })` |
| `inf` | `Ok(inf)` | `Err(NonFiniteNumber("inf"))` |
| `nan` | `Ok(NaN)` | `Err(NonFiniteNumber("nan"))` |
| `1e400` | `Ok(inf)` | `Err(NonFiniteNumber("1e400"))` |
| `2.5 !` | `Ok(6.0)` | `Err(InvalidFactorialOperand(2.5))` |
| `-1 !` | `Ok(NaN)` | `Err(InvalidFactorialOperand(-1.0))` |

Note `1 0 / -1 ^`: in 1.x an intermediate infinity could disappear and give a finite result.
In 2.0.0 the expression fails at the operator that first produced a non-finite value.

### Migration

- Code that only uses `unwrap()`, `expect()` or `is_ok()` keeps compiling.
- `?` keeps compiling when the caller's error type can be built from `rpn_reckoner::Error`
  (for example `Box<dyn std::error::Error>`). If the caller returns `Result<_, String>`,
  convert with `.map_err(|e| e.to_string())`, or change the error type to `rpn_reckoner::Error`.
- Code that names `Result<f64, String>` for the return value of `eval` must use `rpn_reckoner::Error`.
- Code that compared error strings should match on the enum instead.
  Because `Error` is `#[non_exhaustive]`, a `match` on it needs a wildcard arm.
- `error.to_string()` no longer includes `[Error] `; add it yourself if you displayed it.
- Code that relied on `inf`/`NaN` results, or on rounding in `!`, must handle the new errors.

### Other changes

- REPL: very small results (magnitude below `1e-7`) are shown in exponent notation, and `-0` is shown as `0`.
- Added the `mathematics` category to the package metadata.

## 1.0.1 (2026-10-11)

- Declare `rust-version = "1.85"` and include `LICENSE` in the published package.
- REPL: large results (magnitude `1e16` or more) are shown in exponent notation.
- Documentation, README and internal cleanups; no change to `eval` results.
