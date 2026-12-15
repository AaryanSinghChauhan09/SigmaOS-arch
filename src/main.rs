// SPDX-License-Identifier: GPL-3.0-or-later
//! CLI for the SigmaOS `arch` port — faithful to GNU coreutils arch:
//! getopt_long emulation, locale-quoted diagnostics, uname(2) machine name.

use sigmaos_arch::{lquote, machine_name};
use std::env;
use std::ffi::OsString;
use std::io::Write;
use std::process::ExitCode;

fn prog() -> String {
    env::args_os()
        .next()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_else(|| "arch".into())
}

fn usage_full() -> String {
    let p = prog();
    format!(
        r#"Usage: {p} [OPTION]...
Print machine architecture.

      --help        display this help and exit
      --version     output version information and exit

GNU coreutils online help: <https://www.gnu.org/software/coreutils/>
Full documentation <https://www.gnu.org/software/coreutils/arch>
or available locally via: info '(coreutils) arch invocation'
"#
    )
}

fn version() -> &'static str {
    "arch (GNU coreutils) 9.4\n\
Copyright (C) 2023 Free Software Foundation, Inc.\n\
License GPLv3+: GNU GPL version 3 or later <https://gnu.org/licenses/gpl.html>.\n\
This is free software: you are free to change and redistribute it.\n\
There is NO WARRANTY, to the extent permitted by law.\n\
\n\
Written by David MacKenzie and Karel Zak.\n"
}

fn try_help() -> String {
    format!("Try '{} --help' for more information.\n", prog())
}

fn fail(msg: &str) -> ExitCode {
    let mut err = std::io::stderr().lock();
    let _ = writeln!(err, "{}: {}", prog(), msg);
    let _ = write!(err, "{}", try_help());
    ExitCode::from(1)
}

/// Resolve a long option name (with GNU getopt_long abbreviation rules)
/// against the {"--help", "--version"} table. Returns Some(canonical)
/// or an error description.
fn resolve_long(name: &str, has_eq: bool, raw: &str) -> Result<Option<&'static str>, String> {
    const OPTS: [&str; 2] = ["help", "version"];
    if name.is_empty() {
        // "--=x": glibc getopt_long treats an empty option name as
        // matching every long option -> ambiguous.
        if has_eq {
            return Err(format!(
                "option '--{}' is ambiguous; possibilities: {}",
                raw,
                OPTS.iter()
                    .map(|o| format!("'--{o}'"))
                    .collect::<Vec<_>>()
                    .join(" ")
            ));
        }
        return Ok(None); // "--" handled by caller
    }
    let mut matches: Vec<&'static str> = OPTS
        .iter()
        .copied()
        .filter(|o| o.starts_with(name))
        .collect();
    if matches.is_empty() {
        return Err(format!("unrecognized option '--{raw}'"));
    }
    if matches.len() > 1 {
        // With only help/version, ambiguity is impossible for non-empty
        // prefixes, but keep the GNU wording for completeness.
        return Err(format!("option '--{name}' is ambiguous"));
    }
    let canon = matches.remove(0);
    if has_eq {
        // Both options are no_argument.
        return Err(format!("option '--{canon}' doesn't allow an argument"));
    }
    Ok(Some(canon))
}

fn main() -> ExitCode {
    let p = prog();
    let args: Vec<OsString> = env::args_os().skip(1).collect();

    // GNU getopt permutes: scan all args; non-options are collected as
    // operands, "--" ends option processing.
    let mut operands: Vec<OsString> = Vec::new();
    let mut i = 0;
    let mut end_opts = false;
    while i < args.len() {
        let a = &args[i];
        let bytes = a.as_encoded_bytes();
        if end_opts || bytes.len() < 2 || bytes[0] != b'-' {
            operands.push(a.clone());
            i += 1;
            continue;
        }
        if bytes == b"--" {
            end_opts = true;
            i += 1;
            continue;
        }
        if bytes[1] == b'-' {
            // long option
            let rest = &bytes[2..];
            let (name, has_eq) = match rest.iter().position(|&b| b == b'=') {
                Some(pos) => (&rest[..pos], true),
                None => (rest, false),
            };
            let name = String::from_utf8_lossy(name).into_owned();
            let raw = String::from_utf8_lossy(rest).into_owned();
            match resolve_long(&name, has_eq, &raw) {
                Ok(Some("help")) => {
                    print!("{}", usage_full());
                    return ExitCode::SUCCESS;
                }
                Ok(Some("version")) => {
                    print!("{}", version());
                    return ExitCode::SUCCESS;
                }
                Ok(None) | Ok(Some(_)) => {}
                Err(e) => return fail(&e),
            }
            i += 1;
            continue;
        }
        // short option cluster: arch has no short options, so the first
        // char is an invalid option.
        let c = bytes[1] as char;
        if c == '?' {
            // "-?" is not special; getopt reports it as invalid option
        }
        return fail(&format!("invalid option -- '{c}'"));
    }

    if let Some(first) = operands.first() {
        let s = first.to_string_lossy();
        return fail(&format!("extra operand {}", lquote(&s)));
    }

    match machine_name() {
        Ok(name) => {
            let mut out = std::io::stdout().lock();
            let _ = writeln!(out, "{name}");
            ExitCode::SUCCESS
        }
        Err(e) => {
            let mut err = std::io::stderr().lock();
            let _ = writeln!(err, "{}: cannot get system name: {}", p, e);
            ExitCode::from(1)
        }
    }
}
