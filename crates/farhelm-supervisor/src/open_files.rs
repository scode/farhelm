//! Raising this process's soft open-file limit on macOS, at startup.
//!
//! Every tunneled connection costs a descriptor in the supervisor and in the
//! process holding the embedded helm. macOS starts launchd jobs and apps with a
//! soft limit that the tunnel connection cap alone could use up, and a hard
//! limit far above it, so both programs raise their own soft limit before they
//! serve anything. What they promise is R-HS9EM and R-5EKAR.
//!
//! The limit belongs to the whole process and children inherit it. That is how
//! a supervisor started by the app, and every session a supervisor starts, get
//! the raised limit without code of their own.

use std::io;

use tracing::{info, warn};

/// The soft limit to ask for on macOS. This is `OPEN_MAX`, the most that
/// setrlimit(2) there documents accepting for open files, even when the hard
/// limit is unlimited.
const MACOS_SOFT_LIMIT: libc::rlim_t = 10_240;

/// Raise this process's soft open-file limit on macOS, and do nothing on any
/// other system.
///
/// Best effort: a failure is logged and the caller starts with the limit it
/// has. Call it once logging is up and before starting anything that should
/// inherit the limit. A process that already has enough, such as a supervisor
/// whose parent raised it, changes nothing and logs nothing.
pub fn raise_soft_limit() {
    // A runtime check rather than `#[cfg]` on the items, so that a build on any
    // system compiles and lints all of this.
    if !cfg!(target_os = "macos") {
        return;
    }
    match raise_to(MACOS_SOFT_LIMIT) {
        Ok(Some((old, new))) => info!(old, new, "raised the soft open-file limit"),
        Ok(None) => {}
        Err(error) => warn!(
            %error,
            "could not raise the soft open-file limit; many connections at once may fail"
        ),
    }
}

/// Raise the soft limit toward `wanted`, returning the old and new limits, or
/// `None` when there was nothing to raise. The hard limit is written back as it
/// was read.
fn raise_to(wanted: libc::rlim_t) -> io::Result<Option<(libc::rlim_t, libc::rlim_t)>> {
    let mut limit = libc::rlimit {
        rlim_cur: 0,
        rlim_max: 0,
    };
    // SAFETY: `limit` is a valid rlimit for getrlimit to fill.
    if unsafe { libc::getrlimit(libc::RLIMIT_NOFILE, &mut limit) } != 0 {
        return Err(io::Error::last_os_error());
    }
    let old = limit.rlim_cur;
    let Some(new) = raised_soft_limit(old, limit.rlim_max, wanted) else {
        return Ok(None);
    };
    limit.rlim_cur = new;
    // SAFETY: `limit` is an initialized rlimit, which setrlimit only reads.
    if unsafe { libc::setrlimit(libc::RLIMIT_NOFILE, &limit) } != 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(Some((old, new)))
}

/// The soft limit to set, given the current ones: `wanted`, or the hard limit
/// when that is lower. `None` when the current soft limit is already there or
/// above, so this never lowers a limit someone raised further.
///
/// An unlimited limit needs no case of its own. `RLIM_INFINITY` is larger than
/// any `wanted` a caller passes, so the comparisons treat it correctly.
fn raised_soft_limit(
    soft: libc::rlim_t,
    hard: libc::rlim_t,
    wanted: libc::rlim_t,
) -> Option<libc::rlim_t> {
    let new = wanted.min(hard);
    (soft < new).then_some(new)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Why: a mistake here either leaves a Mac short of descriptors for its
    /// tunnels or lowers a limit the user had raised. The system calls around
    /// it are not tested, because the limit is the whole test process's.
    ///
    /// Spec: a low soft limit goes to the wanted one, also under an unlimited
    /// hard limit, and to the hard limit when that is lower. A soft limit
    /// already at or above the result, unlimited included, is left alone.
    #[farhelm_testtrace::test]
    fn the_soft_limit_is_raised_but_never_lowered() {
        const INFINITY: libc::rlim_t = libc::RLIM_INFINITY;
        for (soft, hard, expected) in [
            // The usual macOS start: 256 with no hard limit.
            (256, INFINITY, Some(10_240)),
            (256, 20_000, Some(10_240)),
            (10_239, 10_240, Some(10_240)),
            // The hard limit is lower than what is wanted.
            (256, 4_096, Some(4_096)),
            (4_096, 4_096, None),
            // Already enough.
            (10_240, INFINITY, None),
            (65_536, 100_000, None),
            (INFINITY, INFINITY, None),
        ] {
            assert_eq!(
                raised_soft_limit(soft, hard, MACOS_SOFT_LIMIT),
                expected,
                "soft {soft}, hard {hard}"
            );
        }
    }
}
