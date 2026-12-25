# What a user saves inside Codex, including folder trust, is lost with the session

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user starts Codex from Farhelm in a folder for the first time. Codex asks whether to trust it and says that the
decision will be saved. The user chooses "Trust and continue". The next Codex session in that folder asks again, and so
does every one after it. The same happens to a default model or effort that the user picks and saves inside Codex: the
next session starts with the old default. Codex saves these choices into a temporary settings file that Farhelm made for
that one session and later deletes. Nothing says so.

## Details

Confidence: confirmed from Farhelm's source and from Codex's public source at tag `rust-v0.177.4`; not observed running.
That a Restart of the same session asks again, and not only a new session, assumes that Codex shows the question when it
resumes a conversation, which was not checked. Suggested bucket: `high`: it affects default launches of a first-class
agent and comes back with every session. It could be argued up to `highest` because saved settings are lost, but each
one can be entered again in a moment, which the bucket rules leave out of `highest`.

Farhelm's side: a structured Codex launch with conversation hooks, which are on by default, passes `--profile` with a
name of its own for every session and every start (R-T7RS3). With the switch "Answer Codex's folder-trust question" off,
which is the default, the file holds no trust entry (`crates/farhelm-supervisor/src/agent_kind/codex.rs:525-546`).
`unlink_recorded_profile` (`crates/farhelm-supervisor/src/launch.rs:2174-2204`) removes the file on Restart and Delete
without reading it.

Codex's side: the trust screen says "Your trust decision will be saved."
(`codex-rs/tui/src/onboarding/trust_directory.rs:74`). The write names no file (`write_config_batch` in
`codex-rs/tui/src/config_update.rs:156-180`), so `apply_edits` (`codex-rs/app-server/src/config_manager_service.rs`)
uses the user configuration path. With `--profile` that path is the profile's file
(`loader_overrides_for_profile_at_codex_home`, `codex-rs/cli/src/main.rs:2096-2108`). The default model and other
settings go through the same call.

How to verify: with the switch off, start Codex in an untrusted folder, answer the question, read the session's
`farhelm-*.config.toml` in Codex's configuration folder, then start a second session in the same folder.

Fix: before deleting a profile, carry what Codex added to it over to the user's own `config.toml`, or pass Farhelm's
settings in a way that does not redirect Codex's saves. R-ZED3J says that granting trust leaves the user's `config.toml`
unchanged, but it speaks of trust that Farhelm grants, so a carry-over needs a decision from the maintainer. At the
least, the hint Farhelm shows above Codex's trust question and the Codex docs page should say that the answer lasts only
for this session and point to the switch.

Rules that might seem to cover it: R-T7RS3 and R-ZED3J (`CONTRACT/harness-codex.md`) describe the profile, its lifetime
and where trust goes. Neither mentions settings that Codex saves itself, and no recorded decision accepts losing them.

From the whole-product user-experience review at the reviewed commit. Source analysis only; nothing was run.
