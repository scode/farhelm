In `custom-commands.md`, the comparison with running a bare command in a terminal misses login-shell aliases and
unexported functions. The command and wrapper run in non-interactive Bash (R-C35HY, R-6G6MQ).

The post-clone command in `settings.md` has the same limit. Programs need to be on PATH and functions can be loaded
in the command itself (R-YW714, `crates/farhelm-supervisor/src/launch.rs::post_clone_command`).
