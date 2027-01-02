//! A Grok hook must come from a backend that belongs to this launch.

use super::*;
use positional::PositionalAttribution;

/// Return the process that ran the hook for admission to pin. On Grok
/// Build 2.x this is Node, two levels below the Grok invocation.
///
/// The recorded launch chooses the proof. A delayed old report still needs its
/// own emitter's `--no-leader`, and that alone can never qualify a 2.x report.
/// Admission checks this before judging the pin, including on replacement.
pub(crate) fn grok_corridor(
    chain: &[ChainLink],
    unified: bool,
) -> Result<PositionalAttribution, String> {
    let attribution = positional_corridor(chain, PositionalReporter::BuiltIn)?;
    let argv = chain[attribution.emitter_index]
        .argv
        .as_deref()
        .ok_or_else(|| "the Grok emitter's command line is unavailable".to_string())?;
    if unified {
        if !private_grok_build_backend(argv, &chain[attribution.emitter_index + 1..]) {
            return Err(
                "could not verify the Grok Build backend and its immediate --no-leader launcher"
                    .to_string(),
            );
        }
    } else if !option_region(argv)
        .iter()
        .skip(1)
        .any(|arg| arg == b"--no-leader")
    {
        return Err(
            "the Grok emitter was not launched with --no-leader before its option boundary"
                .to_string(),
        );
    }
    Ok(attribution)
}

/// Grok Build 2.0.15 uses the same Node flags for its shared and private
/// backends. The private socket names the PID of the Grok invocation that
/// started Node through its supervisor shell. The shared one ends in `.daemon`
/// and runs under a separate leader. Looking farther up for `--no-leader`
/// would let a wrapper or an outer Grok vouch for a nested invocation.
fn private_grok_build_backend(argv: &[Vec<u8>], parents: &[ChainLink]) -> bool {
    let [shell, grok, ..] = parents else {
        return false;
    };
    let Some([sh, flag, script, marker, ..]) = shell.argv.as_deref() else {
        return false;
    };
    if basename(sh) != b"sh"
        || flag != b"-c"
        || script.is_empty()
        || marker != b"grok-agent-host-supervisor"
    {
        return false;
    }
    let Some(launcher) = grok.argv.as_deref() else {
        return false;
    };
    let [program, flags @ ..] = option_region(launcher) else {
        return false;
    };
    // The executable image can be versioned. Check the invocation captured
    // by the hook, which also works after the processes have exited.
    if basename(program) != b"grok"
        || !has_switch(flags, b"--no-leader")
        || flags
            .iter()
            .any(|arg| arg == b"--leader" || arg.starts_with(b"--leader="))
    {
        return false;
    }

    let [node, flags @ ..] = option_region(argv) else {
        return false;
    };
    let Some(socket) = option_value(flags, b"--listen") else {
        return false;
    };
    basename(node) == b"node"
        && socket.starts_with(b"unix:///")
        && socket.ends_with(format!("/agent-host/daemon-{}.sock", grok.pid).as_bytes())
        && standalone_option(flags, b"--stop-on-stdin-close").is_some()
        && standalone_option(flags, b"--local-loop").is_some()
        && option_value(flags, b"--grok-host-server").is_some()
        && standalone_option(flags, b"--grok-client-hooks").is_some()
}

/// Accept either a bare command or a path in argv[0]. The image behind a
/// symlink can have a different name, as it does for both sh and grok on Linux.
fn basename(program: &[u8]) -> &[u8] {
    program
        .rsplit(|byte| *byte == b'/')
        .next()
        .unwrap_or_default()
}

/// Keep argv[0] but exclude the prompt, which can itself be an option spelling.
fn option_region(argv: &[Vec<u8>]) -> &[Vec<u8>] {
    argv.split(|arg| arg == b"--").next().unwrap_or_default()
}

/// Whether a switch that takes no value is present, however often. A repeat
/// can't make it ambiguous, and it happens: a user's script can pass
/// `--no-leader` itself and forward Farhelm's arguments, which carry another,
/// and Farhelm can't see into the script. Grok 2.0.15 and 2.0.31 both accept
/// that. A joined spelling (`--no-leader=false`) still proves nothing and
/// spoils the rest.
fn has_switch(flags: &[Vec<u8>], name: &[u8]) -> bool {
    let mut spellings = flags
        .iter()
        .filter(|arg| arg.split(|byte| *byte == b'=').next() == Some(name))
        .peekable();
    spellings.peek().is_some() && spellings.all(|arg| arg == name)
}

/// Don't guess which of two values the backend used. A joined spelling
/// (`--listen=...`) can't prove the option and also makes a second one ambiguous.
fn standalone_option(flags: &[Vec<u8>], name: &[u8]) -> Option<usize> {
    let mut matches = flags
        .iter()
        .enumerate()
        .filter(|(_, arg)| arg.split(|byte| *byte == b'=').next() == Some(name));
    let (index, arg) = matches.next()?;
    (arg.as_slice() == name && matches.next().is_none()).then_some(index)
}

/// The two options checked here (`--listen` and `--grok-host-server`) took a
/// separate argument on 2.0.15. A missing value can't borrow the next flag.
fn option_value<'a>(flags: &'a [Vec<u8>], name: &[u8]) -> Option<&'a [u8]> {
    let value = flags.get(standalone_option(flags, name)? + 1)?;
    (!value.is_empty() && !value.starts_with(b"-")).then_some(value.as_slice())
}
