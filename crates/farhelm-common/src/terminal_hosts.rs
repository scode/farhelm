//! Names and bounds of the supervisor's terminal hosts and agent hosts that
//! the helm uses too.
//!
//! The hosts and the command that stops them are the supervisor's
//! (`farhelm_supervisor::hosts`). The helm's uninstall step runs that command
//! on a host and removes what it leaves, so it needs the directories' names
//! and the command's time bound without linking the supervisor (R-8F135).

use std::time::Duration;

/// The socket directory's name inside the state directory. The test-state
/// sweep (`farhelm-teststate`) looks for directories of this name to end the
/// hosts a test run leaves behind; a test pins that the two agree.
pub const HOSTS_DIR_NAME: &str = "hosts";

/// The agent hosts' socket directory's name inside the state directory: the
/// sibling of [`HOSTS_DIR_NAME`] for `farhelm internal agent-host`, kept
/// apart so that nothing reading `hosts/` with the terminal host's protocol
/// meets an agent host. The test-state sweep and the helm's uninstall step
/// look for it too; a test pins that the sweep's name agrees.
pub const AGENTS_DIR_NAME: &str = "agents";

/// How long `farhelm internal stop-terminal-hosts` takes at most, from the
/// call to the exit status: the supervisor's `hosts::stop::STOP_BUDGET` for
/// finding and stopping the hosts, then at most its `REPORT_WAIT` for the
/// report on stderr. The supervisor holds its parts to this total with a
/// compile-time assertion; the helm sizes its uninstall step's timeout from it.
pub const STOP_COMMAND_BUDGET: Duration = Duration::from_secs(30);
