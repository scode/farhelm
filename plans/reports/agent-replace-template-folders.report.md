# Template folders in `farhelm agent replace`

## What this was about

A template could say `~/src/project` and point to exactly the folder shown for the session, yet `farhelm agent replace`
would refuse it because the paths were spelled differently. The suggested workaround also assumed you could supply every
template setting on the command line. Custom permission flags require a template.

## Things you should know

At planning the maintainer adopted the council's confident recommendation to limit the change to the CLI. The CLI can
ask the host before approval, at the cost of an extra round trip per alternate spelling. A home-relative path or a
symlink now works if it resolves to the same folder. The replacement still uses the session's verified folder. The
desktop app's **Replace with…** and **Restart with…** dialogs still compare paths literally, ignoring trailing slashes.
They apply templates immediately without waiting for the host.

Every template has to match, even if a later one sets the folder again. A different folder or a failed lookup stops the
request before approval. If the host can't resolve a template folder, the refusal names the template and keeps the
host's reason. All folder checks share 20 seconds. If that time runs out, nothing has started and you can retry.

## Open questions and possible follow-ups

None.

## PRs

- [#7593](https://github.com/scode/farhelm/pull/7593/changes) Accept matching template folder aliases in
  `farhelm agent replace`.

## Checks run, reused and skipped

- On Ubuntu 24.04 x86_64, the test recorder ran
  `cargo nextest run --locked -p farhelm-helm --lib -E 'test(agent_requests::)'` with four slots and no retries. All 236
  selected tests passed each time. The 2,861 filtered tests were outside the selection. No runtime skips. Runs
  `f45faca0-a824-48c9-947a-7d5b84c7601b`, `77f46732-d110-42bb-abd7-4d32ef879f2a` and
  `046501ca-7d8e-4720-b6e1-fea6aa2a07b5` cover the initial change and both wording revisions. The tests script host
  replies for aliases, errors and timeouts. Two transport cases use the error classifier directly because the scripted
  host can't force a failed send or an invalid directory listing.
- `cargo clippy --locked -p farhelm-helm --all-targets -- -D warnings` passed with unrelated Cargo manifest warnings.
  Rust formatting, dprint, whitespace, test delays, spec structure, TODO assignments and changelog format passed. The
  spec checker reported 378 warnings, none new in the wording fixes.
- No earlier results reused. Skipped the full workspace and desktop suites because only the helm's CLI checks changed.
  The host's existing path resolution and the desktop dialogs are unchanged.

## Review

Opus found one misleading remedy for templates that specify a host. The two-part spec review then called for naming the
field at fault and clarifying the shared deadline, overwritten folders and host errors in the summary. Reviewed, then
corrected locally with stronger assertions for the refusal reasons. Gemini reviewed the CLI text. The final wording
avoids repeating the folder check, uses “managed checkout” and distinguishes an empty path from an empty folder on disk.

### Landing

This was the only plan in this landing. While it was being built, main gained the fixes for context estimates after
Compact ([#7590](https://github.com/scode/farhelm/pull/7590/changes),
[#7591](https://github.com/scode/farhelm/pull/7591/changes)) and the plan for the next step of keeping a session when
its agent is replaced ([#7592](https://github.com/scode/farhelm/pull/7592/changes)). Neither changes how
`farhelm agent replace` works today. The only conflict was in the TODO list, where this plan and the Compact one each
removed a finished entry next to the other. Both entries are gone. Your approval of `split-restart-first-half` reached
main last and doesn't affect this plan either.

I had the plan reviewed again after the rebase. One fresh reviewer checked it against the specs and looked for bugs, and
another looked for conflicts with main. I also read the full change myself. Apart from the TODO entries, nothing on main
clashed with this plan. There was one bug, which only the first reviewer caught. I fixed it before landing.

The bug was in the advice an agent gets when a template is refused. Say you ask an agent to replace a Claude session in
YOLO with Codex in Guarded, and it picks a template that belongs to another folder. The delivered message told it to use
another template, "or omit --template if you don't need custom permission flags". An agent that only dropped
`--template` would have run a plain Replace, which copies the old launch. It would have started Claude in YOLO again and
deleted the session you wanted changed. The approval dialog would have shown the wrong launch, but if you let agents
manage sessions on that host without asking, and allow YOLO there, no dialog appears. Before this plan, the message told
agents to pass the template's choices as launch flags instead. The plan changed that because custom permission flags
can't be passed that way, but it also dropped the advice to pass the other settings as launch flags. That advice is what
kept an agent from running a plain Replace.

The message now says that you can drop this `--template` flag and pass the settings you want as launch flags, and that
without a template or launch flags, Replace copies the old launch, including its permissions. A test checks that the
warning is there. Gemini reviewed the new wording and I took its suggestion to make it clearer. It also suggested
rewriting the refusal for a folder the host can't find. I left that one as delivered, because it doesn't suggest
dropping the template and already gives the host's reason. I checked the fix against the spec myself, without another
spec review, since it only makes the message agree with what Replace already does. I also corrected one code comment.

The spec reviewer noticed something older that I left alone, because this plan is only about Replace. When a host takes
more than 20 seconds to check a folder before an approval, `farhelm agent create` and `farhelm agent clone` still report
a timeout where Replace now reports the host as unavailable. The message an agent reads is the same and nothing was
started, so this only matters to code that looks at the kind of error.

One thing to remember for later. The effort to keep a session when its agent is replaced will eventually rebuild
`farhelm agent replace`, and its brief lists the pull requests whose behavior has to survive that. This one
([#7593](https://github.com/scode/farhelm/pull/7593/changes)) isn't on the list. The brief already asks for every change
to Replace since 2026-12-31 to be accounted for, so nothing is lost. I left the brief alone because such briefs are
updated when you review a plan.

Checks for the landing:

- After the fix I ran the 236 tests of the commands agents send to Farhelm again, with the same command as in the
  report. All passed, none skipped at runtime (run `460623ad-de14-45f1-9698-cf748b4a06c6`, on a cloud Ubuntu 24.04
  machine).
- Formatting, whitespace, changelog, TODO, test delay, instruction and spec checks pass on the final version. The spec
  check gives the same 378 warnings as the report.
- I didn't run Clippy again. Since the report's run, the plan's code changed only in one message, one test assertion and
  comments, and main gained only Codex compaction code and tests on the host's side, which Replace doesn't use.
