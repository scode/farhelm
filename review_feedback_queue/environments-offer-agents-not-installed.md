# New sandbox and New container offer every agent although Farhelm installs only two of them

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user who works with Cursor, OpenCode or another agent makes a recipe on Managed Ubuntu, picks New sandbox or New
container and chooses that agent. The launcher says nothing. Minutes later, after a build and for a sandbox a charge,
the session fails because the program is not there. Installing it by hand helps only in that one environment. Recipes
can add only Ubuntu packages, so a lasting solution needs a custom base, which nothing suggests at this point.

## Details

The builds install Claude Code and Codex only (`crates/farhelm-helm/src/tensorlake/build_script.rs:199` and `:205`, used
for containers by `software` in `crates/farhelm-helm/src/environment/podman/build.rs:205`). The helm's checks before
anything is created cover the title, repository, prompt and size, not the agent
(`crates/farhelm-helm/src/sessions.rs:1204`). `environment_refusal`
(`crates/gui/farhelm-gui/src/launcher/request.rs:908`) checks the recipe, account and host. Choosing an environment
leaves the agent as it was (`crates/gui/farhelm-gui/src/launcher/draft.rs:1474`).

The recipe editor's help says which agents Farhelm adds, but not that others will be missing. A failed start is reported
in the form `exec_failed argv0=<program>` (`crates/farhelm-supervisor/src/launch.rs:1686`).

Fix: when a new environment is chosen with another agent, say beside the agent that Farhelm installs only Claude Code
and Codex there and that the recipe's base must include this one. Do not refuse, because a custom base may have it.

Confidence: confirmed from source that nothing warns; the failing session was not observed. Suggested bucket: `high`,
because an ordinary choice leads to a long wait, possibly a charge, and a session that cannot start.

Possible cover: R-SJ36M and R-M1AFN state what is installed and what the editor says. Neither accepts the missing
warning.

This came from the whole-product user-experience review. It was read in source and not run. The behavior is unchanged on
main at `f3cacd97a`.
