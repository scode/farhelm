# A Grok launch that fails its version check never says that Grok is missing or was too slow

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user picks Grok on a host where it is not installed. The session's error reads "Farhelm couldn't verify Grok Build
2.x. Check `grok --version` on this host. To upgrade from 1.x, run `grok update --channel unified`." The upgrade command
cannot work, and nothing says that Grok was not found. A user who does have Grok 2 gets the same text when its first
start on a slow or busy machine takes more than five seconds. They run the suggested command, see a 2.x version, and
have nothing left to fix.

## Details

Confidence: confirmed from source for the shared message. How often a real first start of Grok passes five seconds was
not measured. Suggested bucket: `other`. It is limited to Grok, and the suggested command shows a careful reader that
the program is missing.

Before starting Grok, the launch runs `grok --version` with a five second limit (`shim_grok_version_ok`,
`crates/farhelm-supervisor/src/launch.rs:2305-2323`, called at `1582-1585`). `grok_version_output`
(`launch.rs:2252-2264`) turns a missing program, a timeout, a failing exit and too much output into the same empty
answer, and `GROK_BUILD_REQUIRED` (`launch.rs:2222-2223`) is the only message. A version that was read and is too old
gives the same text without naming the version found.

Fix: return the kind of failure and word each one: not found on this host (install it, or fix PATH), no answer within
five seconds (try again), or version X found where 2.x is needed. The comment at `launch.rs:2220-2221` keeps arbitrary
shell output out of the message, and naming the kind of failure respects that. The test around `launch.rs:5997-6050`
pins one message for all cases.

Partly covered: a Restart refused because the login shell starts slowly is `grok-restart-refused-by-slow-shell.md`,
planned in `plans/queue/restart-finds-the-conversation.md`, PR 3. That PR makes the Restart check return its reason and
adds two timeout messages. It says that other failures keep the present text and that the check inside a launch is not
changed, so this remainder is best done with it or right after it. R-XQKAZ requires a bounded check and a refusal and
says nothing that accepts hiding the reason.

From the whole-product user-experience review at the reviewed commit. Source analysis only; nothing was run.
