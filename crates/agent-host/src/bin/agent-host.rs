//! The agent host on its own: `agent-host --socket <path> < child-spec`
//! (CONTRACT.md, "Command line and child spec"). An embedding program can
//! run the same thing from a subcommand through [`agent_host::main_entry`].

fn main() {
    std::process::exit(agent_host::main_entry(std::env::args_os().skip(1)));
}
