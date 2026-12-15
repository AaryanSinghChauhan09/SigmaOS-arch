// SPDX-License-Identifier: GPL-3.0-or-later
//! arch(1)-compatible machine hardware name printer.
//!
//! Faithful port of the GNU coreutils `arch` program (built from
//! uname.c with `uname_mode == UNAME_ARCH`): prints the machine
//! hardware name from `uname(2)`, nothing else.

#![warn(missing_docs)]

use std::sync::OnceLock;

/// Machine hardware name as reported by `uname(2)`.
pub fn machine_name() -> Result<String, std::io::Error> {
    let mut uts: libc::utsname = unsafe { std::mem::zeroed() };
    // SAFETY: `uts` is a valid, properly aligned utsname; uname fills it.
    let rc = unsafe { libc::uname(&mut uts) };
    if rc != 0 {
        return Err(std::io::Error::last_os_error());
    }
    Ok(cstr_to_string(&uts.machine))
}

fn cstr_to_string(buf: &[libc::c_char]) -> String {
    let bytes: Vec<u8> = buf
        .iter()
        .take_while(|&&c| c != 0)
        .map(|&c| c as u8)
        .collect();
    String::from_utf8_lossy(&bytes).into_owned()
}

/// Whether the locale's codeset is UTF-8 (drives ‘’ vs '' quoting).
/// Mirrors gnulib: the program calls `setlocale(LC_ALL, "")` at startup,
/// then the locale quoting style follows the locale's codeset.
pub fn is_utf8_locale() -> bool {
    static UTF8: OnceLock<bool> = OnceLock::new();
    *UTF8.get_or_init(|| {
        // SAFETY: setlocale/nl_langinfo are thread-safe enough for this
        // one-time initialization; gnulib does the same at startup.
        unsafe {
            libc::setlocale(libc::LC_ALL, b"\0".as_ptr() as *const libc::c_char);
            let cs = libc::nl_langinfo(libc::CODESET);
            if cs.is_null() {
                return false;
            }
            let s = std::ffi::CStr::from_ptr(cs).to_string_lossy();
            let u = s.to_ascii_uppercase();
            u.contains("UTF-8") || u.contains("UTF8")
        }
    })
}

/// locale_quoting_style quoting for diagnostics: ‘…’ in UTF-8 locales,
/// '…' otherwise, with embedded quote chars backslash-escaped.
pub fn lquote(s: &str) -> String {
    let (lq, rq) = if is_utf8_locale() {
        ('\u{2018}', '\u{2019}')
    } else {
        ('\'', '\'')
    };
    let mut out = String::with_capacity(s.len() + 2);
    out.push(lq);
    for c in s.chars() {
        if c == lq || c == rq {
            out.push('\\');
        }
        out.push(c);
    }
    out.push(rq);
    out
}
