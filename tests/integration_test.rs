// SPDX-License-Identifier: GPL-3.0-or-later
//! Integration tests for the SigmaOS `arch` port.

use sigmaos_arch::{is_utf8_locale, lquote, machine_name};
use std::process::{Command, Output};

fn our_arch(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_arch"))
        .args(args)
        .output()
        .unwrap()
}

fn gnu_arch(args: &[&str]) -> Output {
    Command::new("arch").args(args).output().unwrap()
}

#[test]
fn machine_name_nonempty() {
    let name = machine_name().unwrap();
    assert!(!name.is_empty());
    assert!(name.is_ascii());
}

#[test]
fn bare_output_matches_uname_m() {
    let out = our_arch(&[]);
    assert!(out.status.success());
    let uname = Command::new("uname").arg("-m").output().unwrap();
    assert_eq!(out.stdout, uname.stdout);
}

#[test]
fn gnu_parity_bare_and_options() {
    for args in [&[][..], &["--version"][..]] {
        let ours = our_arch(args);
        let gnu = gnu_arch(args);
        // argv[0]-independent parts: stdout for --version is identical
        // (fixed "arch" program name); bare output is the machine name.
        assert_eq!(ours.stdout, gnu.stdout, "stdout for {args:?}");
        assert_eq!(ours.status.code(), gnu.status.code());
    }
}

#[test]
fn help_text_shape() {
    let out = our_arch(&["--help"]);
    assert!(out.status.success());
    let s = String::from_utf8_lossy(&out.stdout);
    assert!(s.starts_with("Usage: "));
    assert!(s.contains("Print machine architecture."));
    assert!(s.contains("--help"));
    assert!(s.contains("--version"));
}

#[test]
fn extra_operand_fails() {
    let out = our_arch(&["foo"]);
    assert_eq!(out.status.code(), Some(1));
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(err.contains("extra operand"));
    assert!(err.contains("foo"));
}

#[test]
fn invalid_option_fails() {
    let out = our_arch(&["-x"]);
    assert_eq!(out.status.code(), Some(1));
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(err.contains("invalid option -- 'x'"));
}

#[test]
fn unrecognized_long_option_fails() {
    let out = our_arch(&["--bogus"]);
    assert_eq!(out.status.code(), Some(1));
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(err.contains("unrecognized option '--bogus'"));
}

#[test]
fn long_option_abbreviation() {
    // --he must resolve to --help like GNU getopt_long.
    let out = our_arch(&["--he"]);
    assert!(out.status.success());
    assert!(String::from_utf8_lossy(&out.stdout).contains("Usage:"));
}

#[test]
fn lquote_utf8_or_c_locale() {
    let q = lquote("foo");
    if is_utf8_locale() {
        assert_eq!(q, "‘foo’");
    } else {
        assert_eq!(q, "'foo'");
    }
}
