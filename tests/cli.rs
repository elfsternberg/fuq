use assert_cmd::Command;
use predicates::prelude::*;
use rand::distr::{Alphanumeric, SampleString};
use std::fs;

type TestResult = Result<(), Box<dyn std::error::Error>>;

struct Test {
    input: &'static str,
    out: &'static str,
    out_count: &'static str,
}

const PRG: &str = "fuq";

const EMPTY: Test = Test {
    input: "tests/inputs/empty.txt",
    out: "tests/expected/empty.txt.out",
    out_count: "tests/expected/empty.txt.c.out",
};

const ONE: Test = Test {
    input: "tests/inputs/one.txt",
    out: "tests/expected/one.txt.out",
    out_count: "tests/expected/one.txt.c.out",
};

const TWO: Test = Test {
    input: "tests/inputs/two.txt",
    out: "tests/expected/two.txt.out",
    out_count: "tests/expected/two.txt.c.out",
};

const THREE: Test = Test {
    input: "tests/inputs/three.txt",
    out: "tests/expected/three.txt.out",
    out_count: "tests/expected/three.txt.c.out",
};

const SKIP: Test = Test {
    input: "tests/inputs/skip.txt",
    out: "tests/expected/skip.txt.out",
    out_count: "tests/expected/skip.txt.c.out",
};

// --------------------------------------------------
fn gen_bad_file() -> String {
    loop {
        // Note: This is the rand 0.10+ version of the five-line sampler string in the textbook. It
        // also eliminates needing to import the extension trait and a whole bunch of other things.
        let filename: String = Alphanumeric.sample_string(&mut rand::rng(), 7);
        if fs::metadata(&filename).is_err() {
            return filename;
        }
    }
}

// --------------------------------------------------
#[test]
fn dies_bad_file() -> TestResult {
    let bad = gen_bad_file();
    let expected = "No such file or directory (os error 2)".to_string();
    Command::cargo_bin(PRG)?
        .arg(bad)
        .assert()
        .failure()
        .stderr(predicate::str::contains(expected));
    Ok(())
}

// --------------------------------------------------
// HELPER FUNCTIONS
fn run(test: &Test) -> TestResult {
    let expected = fs::read_to_string(test.out)?;
    Command::cargo_bin(PRG)?
        .arg(test.input)
        .assert()
        .success()
        .stdout(expected);
    Ok(())
}

// --------------------------------------------------
fn run_count(test: &Test) -> TestResult {
    let expected = fs::read_to_string(test.out_count)?;
    Command::cargo_bin(PRG)?
        .args([test.input, "-l"])
        .assert()
        .success()
        .stdout(expected);
    Ok(())
}

// --------------------------------------------------
fn run_stdin(test: &Test) -> TestResult {
    let input = fs::read_to_string(test.input)?;
    let expected = fs::read_to_string(test.out)?;
    Command::cargo_bin(PRG)?
        .write_stdin(input)
        .assert()
        .success()
        .stdout(expected);
    Ok(())
}

// --------------------------------------------------
fn run_stdin_count(test: &Test) -> TestResult {
    let input = fs::read_to_string(test.input)?;
    let expected = fs::read_to_string(test.out_count)?;
    Command::cargo_bin(PRG)?
        .arg("--lines")
        .write_stdin(input)
        .assert()
        .success()
        .stdout(expected);
    Ok(())
}

// --------------------------------------------------
#[test]
fn empty() -> TestResult {
    run(&EMPTY)
}

#[test]
fn empty_count() -> TestResult {
    run_count(&EMPTY)
}

#[test]
fn empty_stdin() -> TestResult {
    run_stdin(&EMPTY)
}

#[test]
fn empty_stdin_count() -> TestResult {
    run_stdin_count(&EMPTY)
}

// --------------------------------------------------
#[test]
fn one() -> TestResult {
    run(&ONE)
}

#[test]
fn one_count() -> TestResult {
    run_count(&ONE)
}

#[test]
fn one_stdin() -> TestResult {
    run_stdin(&ONE)
}

#[test]
fn one_stdin_count() -> TestResult {
    run_stdin_count(&ONE)
}

// --------------------------------------------------

#[test]
fn two() -> TestResult {
    run(&TWO)
}

#[test]
fn two_count() -> TestResult {
    run_count(&TWO)
}

#[test]
fn two_stdin() -> TestResult {
    run_stdin(&TWO)
}

#[test]
fn two_stdin_count() -> TestResult {
    run_stdin_count(&TWO)
}

// --------------------------------------------------
#[test]
fn three() -> TestResult {
    run(&THREE)
}

#[test]
fn three_count() -> TestResult {
    run_count(&THREE)
}

#[test]
fn three_stdin() -> TestResult {
    run_stdin(&THREE)
}

#[test]
fn three_stdin_count() -> TestResult {
    run_stdin_count(&THREE)
}
//
// --------------------------------------------------
#[test]
fn skip() -> TestResult {
    run(&SKIP)
}

#[test]
fn skip_count() -> TestResult {
    run_count(&SKIP)
}

#[test]
fn skip_stdin() -> TestResult {
    run_stdin(&SKIP)
}

#[test]
fn skip_stdin_count() -> TestResult {
    run_stdin_count(&SKIP)
}

// --------------------------------------------------
// IGNORECASE
//
// These fixtures may contain bytes that are not valid UTF-8, so the helpers below read input and
// expected output as raw bytes rather than as strings.

const ICASE_ASCII: Test = Test {
    input: "tests/inputs/icase_ascii.txt",
    out: "tests/expected/icase_ascii.txt.i.out",
    out_count: "tests/expected/icase_ascii.txt.i.c.out",
};

// Each line exercises one property of Unicode case folding:
//   Straße / STRASSE / strasse  full folding (ß -> ss), across unicase's ASCII and Unicode paths
//   ΣΊΣΥΦΟΣ / σίσυφος           Greek, including final sigma (ς -> σ)
//   Привет / ПРИВЕТ             Cyrillic
//   Kelvin / kelvin             U+212A KELVIN SIGN folds to ASCII 'k'
//   I / ı / İ / i               Turkish dotless and dotted I do *not* fold to ASCII i
//   café / CAFÉ / cafe\u{301}   precomposed folds; decomposed is *not* normalized, so stays unique
const ICASE_UNICODE: Test = Test {
    input: "tests/inputs/icase_unicode.txt",
    out: "tests/expected/icase_unicode.txt.i.out",
    out_count: "tests/expected/icase_unicode.txt.i.c.out",
};

// Lines that differ only in invalid UTF-8 bytes are distinct and have no case, so they must all
// survive; the valid portions around invalid bytes are still folded, so FOO\xff matches foo\xff.
const ICASE_INVALID: Test = Test {
    input: "tests/inputs/icase_invalid.txt",
    out: "tests/expected/icase_invalid.txt.i.out",
    out_count: "tests/expected/icase_invalid.txt.i.c.out",
};

fn run_icase(test: &Test) -> TestResult {
    let expected = fs::read(test.out)?;
    Command::cargo_bin(PRG)?
        .args([test.input, "-i"])
        .assert()
        .success()
        .stdout(expected);
    Ok(())
}

fn run_icase_count(test: &Test) -> TestResult {
    let expected = fs::read(test.out_count)?;
    Command::cargo_bin(PRG)?
        .args([test.input, "-i", "-l"])
        .assert()
        .success()
        .stdout(expected);
    Ok(())
}

fn run_icase_stdin(test: &Test) -> TestResult {
    let input = fs::read(test.input)?;
    let expected = fs::read(test.out)?;
    Command::cargo_bin(PRG)?
        .arg("--ignorecase")
        .write_stdin(input)
        .assert()
        .success()
        .stdout(expected);
    Ok(())
}

fn run_icase_stdin_count(test: &Test) -> TestResult {
    let input = fs::read(test.input)?;
    let expected = fs::read(test.out_count)?;
    Command::cargo_bin(PRG)?
        .args(["--ignorecase", "--lines"])
        .write_stdin(input)
        .assert()
        .success()
        .stdout(expected);
    Ok(())
}

// --------------------------------------------------
#[test]
fn icase_ascii() -> TestResult {
    run_icase(&ICASE_ASCII)
}

#[test]
fn icase_ascii_count() -> TestResult {
    run_icase_count(&ICASE_ASCII)
}

#[test]
fn icase_ascii_stdin() -> TestResult {
    run_icase_stdin(&ICASE_ASCII)
}

#[test]
fn icase_ascii_stdin_count() -> TestResult {
    run_icase_stdin_count(&ICASE_ASCII)
}

// Without -i, every case variant is a distinct line.
#[test]
fn icase_ascii_without_flag() -> TestResult {
    let expected = fs::read(ICASE_ASCII.input)?;
    Command::cargo_bin(PRG)?
        .arg(ICASE_ASCII.input)
        .assert()
        .success()
        .stdout(expected);
    Ok(())
}

// --------------------------------------------------
#[test]
fn icase_unicode() -> TestResult {
    run_icase(&ICASE_UNICODE)
}

#[test]
fn icase_unicode_count() -> TestResult {
    run_icase_count(&ICASE_UNICODE)
}

#[test]
fn icase_unicode_stdin() -> TestResult {
    run_icase_stdin(&ICASE_UNICODE)
}

#[test]
fn icase_unicode_stdin_count() -> TestResult {
    run_icase_stdin_count(&ICASE_UNICODE)
}

#[test]
fn icase_unicode_without_flag() -> TestResult {
    let expected = fs::read("tests/expected/icase_unicode.txt.out")?;
    Command::cargo_bin(PRG)?
        .arg(ICASE_UNICODE.input)
        .assert()
        .success()
        .stdout(expected);
    Ok(())
}

// --------------------------------------------------
#[test]
fn icase_invalid_utf8() -> TestResult {
    run_icase(&ICASE_INVALID)
}

#[test]
fn icase_invalid_utf8_count() -> TestResult {
    run_icase_count(&ICASE_INVALID)
}

#[test]
fn icase_invalid_utf8_stdin() -> TestResult {
    run_icase_stdin(&ICASE_INVALID)
}

#[test]
fn icase_invalid_utf8_stdin_count() -> TestResult {
    run_icase_stdin_count(&ICASE_INVALID)
}
