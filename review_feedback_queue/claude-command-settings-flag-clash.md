# A Claude command with its own --settings can silently lose the user's deny rules

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user who runs Claude through their own command line, declared as Claude so that Farhelm can track it, may pass Claude
a settings file with `--settings`, for example one that forbids reading certain files. Farhelm adds its own `--settings`
at the place the user marked for it. According to notes in Farhelm's source, Claude uses only the last one.

If the user's comes first, their file is ignored. Claude runs without the restrictions they wrote, and nothing says so.
If the user's comes last, their rules hold but Farhelm never learns the conversation, so Restart never becomes
available. The notice about that suggests a cause that is not the real one. The launcher and the docs mention neither.

## Details

Bucket: `highest`, because one order removes security restrictions the user wrote, without a message. It depends on a
premise that was not checked, and a rule may accept it (both below), so triage may lower it.

At launch the supervisor replaces `{farhelm_args}` in the command without looking at the other words
(`crates/farhelm-supervisor/src/service/core.rs:3420-3429`). For Claude the replacement includes `--settings` with
inline JSON for Farhelm's hooks. The comment at `crates/farhelm-supervisor/src/agent_kind/mod.rs:1793-1804` says "Claude
keeps only the LAST such flag, so appending a second one would silently discard theirs". The check that prevented this,
`hook_refusal` in `agent_kind/claude.rs:26-36`, is used only for sessions saved by old versions.

- `claude --settings strict.json {farhelm_args}`: Farhelm's flag is last, so by that comment the user's file is dropped.

- `claude {farhelm_args} --settings strict.json`, the order the docs examples suggest: the user's file is last, so
  Farhelm's hooks are dropped. The later notice (`service/notifications.rs:241-250`) tells the user to check that the
  command "passes on `{farhelm_args}`", which it does, and otherwise to send feedback.

The same clash in the launcher's Custom permission flags was fixed on main after the reviewed commit, by 6621505a3
(#6142), which refuses `--settings` there. Its changelog entry says that commands and wrappers the user writes are not
affected. That commit also notes that which flag Claude honors was not checked. If Claude honors the first one, the two
orders swap their results; only if it merged both would there be no defect.

Verify first: run the installed Claude with two `--settings` flags, one with a deny rule, in both orders.

Fix: at the least, say on the Command tab and in the docs page on custom commands that a declared Claude command must
not carry its own `--settings`, and where to put those settings instead. Name this cause in the notice. If a check is
wanted, refuse or warn when a declared Claude command visibly contains the flag.

Possible cover: R-ESR6G says that the user owns the flags in a custom command, that Farhelm does not guard against
clashes, and "Accepted: Farhelm trusts the user's own local configuration". Its example is Muse's hook settings. It does
not mention that Farhelm's own flag can silently cancel the user's restrictions, and trusting the user's configuration
is a different matter from dropping it. R-Z3TQ4 and R-V7NRR keep Farhelm from parsing commands, which limits the
possible fixes to words or a simple check.

Confidence: confirmed from source that both flags are passed. What Claude does with them is the repository's statement
and was not observed.

This finding came from the whole-product user-experience review at `a81241ccde7526f6b3020e5624c9e9c6accffef9`. It rests
on reading the source; nothing was run.
