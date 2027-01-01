# Quick launch directs users to review Claude terms even when the destination rules out Claude

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

With Claude disabled, a quick launch combining Claude (Farhelm) and a sandbox recipe tells the user to choose Launch to
review terms. That button cannot open the terms for this draft. It reports the unsupported destination instead.

## Details

Review report launch-3/l4 on 181c18e1fa24a35425e53e3208daa1de0a754f12

Revision after checking the reveal path. Source inspection. CONTRACT/templates-quick-launch.md:299-303 R-12PKE requires
New to show the refused draft with its error or confirmation. CONTRACT/launch-agent-options.md:894-896 R-ZASES limits
destinations. A recipe and built-in agent can be combined via templates (crates/farhelm-proto/src/launcher.rs:443-478,
crates/gui/farhelm-gui/src/templates/apply.rs:943-946 and templates/dispatch.rs:420-440). Under
crates/gui/farhelm-gui/src, launcher/view.rs:563-565,486-490 sets the terms note before checking the target. Lines
621-624 call launcher/launch.rs:576-595,1855-1868 to reveal that same entity when the user waits. At
launcher/view.rs:4556-4567 and 5276-5279 that note overrides the form's error even though 1939-1946 and 4785-4787
already refuse the destination. At 2505-2518 and 2586-2595 Launch cannot build a request and won't ask for consent.
Share the unsupported-target check with quick preparation and show its reason first. Check the initial alert before any
second press with an available recipe, Claude and no opt-in.

Suggested bucket: other, misleading recovery guidance requiring an extra press. No launch or loss of work.

Confidence: confirmed by source for a complete stack naming a listed recipe, no conflicting folder, and a built-in
Claude (Farhelm) Agent choice. No runtime observation.

Possible cover: none.

Proposed drop: none.
