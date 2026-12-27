//! The `farhelm-desktop` binary: the desktop app's process, which owns an embedded helm and the local supervisor.
//!
//! All app startup lives in the library half ([`farhelm_desktop::run`]). The release build runs
//! `--licenses` on the finished binary (R-TJG0J), so handle it here, before anything needs a display,
//! and return even if output fails.

use std::io::{self, Write};

use anyhow::Context;

fn main() -> anyhow::Result<()> {
    // A launcher can pass arguments that aren't valid Unicode. Ignore them without panicking.
    if std::env::args_os()
        .nth(1)
        .is_some_and(|arg| arg == "--licenses")
    {
        return print_licenses(io::stdout().lock());
    }
    // SAFETY: startup is still on the only thread. Argument handling above
    // starts no runtime. `run` sets PATH before starting the first one.
    unsafe { farhelm_desktop::run() }
}

/// A reader such as `head` can have all it wants before the last notice (R-6SWP4).
/// Flush explicitly so we can still distinguish that case from a full disk if stdout buffered
/// the last few bytes.
fn print_licenses(mut out: impl Write) -> anyhow::Result<()> {
    let written = out
        .write_all(farhelm_desktop::licenses_text().as_bytes())
        .and_then(|()| out.flush());
    match written {
        Err(error) if error.kind() == io::ErrorKind::BrokenPipe => Ok(()),
        result => result.context("could not write the license notices to standard output"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Fail after a known prefix or on flush so neither pipe capacity nor scheduling decides
    /// which error path the test exercises.
    enum Failure {
        After(usize, io::ErrorKind),
        Flush(io::ErrorKind),
    }

    impl Write for Failure {
        fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
            match self {
                Self::After(0, kind) => Err((*kind).into()),
                Self::After(left, _) => {
                    let n = bytes.len().min(*left);
                    *left -= n;
                    Ok(n)
                }
                Self::Flush(_) => Ok(bytes.len()),
            }
        }

        fn flush(&mut self) -> io::Result<()> {
            match self {
                Self::After(..) => panic!("flushed before reporting the write failure"),
                Self::Flush(kind) => Err((*kind).into()),
            }
        }
    }

    /// A redirected copy must include everything the notices window shows, byte for byte.
    #[test]
    fn prints_the_complete_notices() {
        let mut output = Vec::new();
        print_licenses(&mut output).unwrap();
        assert_eq!(output, farhelm_desktop::licenses_text().as_bytes());
    }

    /// A pager can quit before the first byte, partway through, or while stdout still buffers data.
    #[test]
    fn a_closed_pipe_ends_output_successfully() {
        use io::ErrorKind::BrokenPipe;
        print_licenses(Failure::After(0, BrokenPipe)).unwrap();
        print_licenses(Failure::After(1, BrokenPipe)).unwrap();
        print_licenses(Failure::Flush(BrokenPipe)).unwrap();
    }

    /// Losing a redirected copy must fail the command and tell the user what failed, even
    /// when the writer initially accepted all the bytes.
    #[test]
    fn other_output_errors_keep_the_cause() {
        use io::ErrorKind::StorageFull;
        for writer in [Failure::After(1, StorageFull), Failure::Flush(StorageFull)] {
            let error = print_licenses(writer).unwrap_err();
            assert!(error.to_string().contains("license notices"));
            assert_eq!(
                error.downcast_ref::<io::Error>().unwrap().kind(),
                StorageFull
            );
        }
    }
}
