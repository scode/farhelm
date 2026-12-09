# The installer points to the wrong place for ?, and two CLI help texts show spec rule IDs

Reviewed commit: 0707b8918569d7e6cbfe7be26310413179fc1784

## TLDR

Two pieces of text users or agents read are wrong. After a fresh install, the installer says to click ? "at the top of
the sidebar"; the ? button is at the foot of the navigation rail. And the citation rewrite b77af4809 put spec rule IDs
into clap doc comments, so `farhelm supervisor --help` and `farhelm agent rename --help` now show strings like
"R-FNKWQ's no-fuss try-it path", which mean nothing to a user or an agent.

## Details

Bucket: `other`. From the trailing review of `b2d540a8..0707b891` (run bfc60e63-3574-41fe-ad2f-3f5afa0bed46). The 2
sections below are the reviewers' records, copied from their findings logs; line numbers are against the reviewed commit
each names (the tip above unless a section says otherwise).

NOTE: Bare mentions of the old root specs in the copied records are spelled here as their frozen copies' paths
(`spec-lore/frozen/SPEC.md`, `spec-lore/frozen/SPEC_impl.md`), which the repository's spec checker requires; nothing
else in them was changed.

### The fresh-install message points new users to a ? button at the top of the sidebar that does not exist there.

Reviewer record `p02/f4` (finding); location: scripts/install.sh:1273-1275; docs/install_uninstall.md:59.

Reviewer's TLDR: After a fresh install, the installer tells the user 'In Farhelm, click ? at the top of the sidebar and
choose Send feedback'. The top of the sidebar holds only the wordmark and version readout; the ? button is at the foot
of the navigation rail, below the settings gear. A first-time user following the installer's directions looks in the
wrong place for the feedback entry point.

scripts/install.sh:1273-1275 prints the invitation on every fresh install. CONTRACT/feedback-announcements-help.md
R-QDVED (lines 17-18, 116-121): 'The host rail's foot has a ? button below the settings gear.' Code agrees with the
rule: crates/gui/farhelm-gui/src/help_menu.rs:1 ('The host rail foot's ? button') and 238-239;
crates/gui/farhelm-gui/src/sidebar/header.rs:1-18 (the header row has the wordmark and version only). The website's
send-feedback page already says 'the foot of the navigation rail'
(website/src/content/docs/docs/using/send-feedback.md:8-9). docs/install_uninstall.md:59 similarly calls the settings
gear 'the gear at the top of the sidebar', which is stale for the same reason. scripts/test-install-sh.sh and
scripts/fixtures/install-v0.27.0.sh also contain the phrase (the fixture is an old installer and should stay). Verify:
grep 'top of the sidebar' in scripts/install.sh and compare with help_menu.rs:1. Fix: change the installer line to
'click ? at the foot of the sidebar's navigation rail' (and the matching test expectation), and the docs line about the
gear.

Reviewer's suggested bucket: other. Misleading user-facing text with no security, data or process consequence.

Confidence: confirmed (source).

proposed_drop: none.

possible_cover: none known.

### Rule IDs written into clap doc comments now show in `farhelm supervisor --help` and `farhelm agent rename --help`.

Reviewer record `r02/f4` (finding); location: crates/farhelm/src/main.rs:1402.

Reviewed commit: b77af4809c9f8861d4b31ab427ddc0b5ef5b8c43

Reviewer's TLDR: Someone running `farhelm supervisor --help` sees the `run` subcommand described as "Run the supervisor
in the foreground (R-FNKWQ's no-fuss try-it path; systemd wraps this same invocation later)", and an agent reading
`farhelm agent rename --help` sees "the control-character rule (R-EGXWB)" next to internal names. A spec rule ID means
nothing to a user or an agent; the help text is user-facing output, not a code comment.

In clap derive, a variant's doc comment becomes the subcommand's about/long_about and a field's doc comment its
help/long_help (clap_derive 4.6.7, the version in Cargo.lock: src/item.rs:152
`push_doc_comment(&variant.attrs, "about", Some("long_about"))` and :227
`push_doc_comment(&field.attrs, "help", Some("long_help"))`). (1) crates/farhelm/src/main.rs:1402-1403,
`SupervisorCmd::Run`'s doc comment; `Cmd::Supervisor` (main.rs:165-166) is not hidden, so this line is the `run` entry
in `farhelm supervisor --help` and the about of `farhelm supervisor run --help`. The commit changed
"spec-lore/frozen/SPEC.md's no-fuss try-it path" to "R-FNKWQ's no-fuss try-it path". (2)
crates/farhelm/src/main.rs:285-295, the positional `title` of `AgentCmd::Rename` has no `#[arg(help = ...)]`, so its
whole multi-paragraph doc comment is the long help that `farhelm agent rename --help` prints. The commit changed
"spec-lore/frozen/SPEC.md's control-character rule" to "the control-character rule (R-EGXWB)". The surrounding text in
(2) already exposed internal names (`CREATE_FIELD_CAP`, `validate_agent_verb`) and the old text named
spec-lore/frozen/SPEC.md, so the leak of implementation commentary into help predates the commit; the commit changed
that user-visible text and added a new kind of meaningless token. A third instance, `InternalCmd::StopTerminalHosts`
(main.rs:1520-1532, "(R-D5CQS)"), is under the hidden `farhelm internal` command and matters less. The other rewritten
docs on clap types in this file are on hidden args (main.rs:126, 351, 454, 488, all `hide = true`) or on a Subcommand
enum or flattened Args struct whose about the variant's own doc overrides (main.rs:520-522 `TemplateCmd`, 570-573
`HostCmd`, 1077-1078 `LaunchFlags`; clap_derive src/derives/subcommand.rs:263-286 applies the variant's methods last).
Verification: source analysis only; help output was not executed. Fix: keep the user-facing first paragraph clean and
move the spec reasoning into a `//` comment or after an explicit `#[arg(help = ...)]`/`#[command(about = ...)]`, e.g.
"Run the supervisor in the foreground."

Reviewer's suggested bucket: other (cosmetic user-visible text; no behavior change).

Confidence: likely (clap derive's doc-to-help mapping read from source; the help output itself was not run).

proposed_drop: none

possible_cover: none
