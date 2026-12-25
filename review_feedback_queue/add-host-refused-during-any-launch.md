# Add host refuses to check a new machine while any session is starting

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The user starts a sandbox session, which can take minutes, and uses the time to add their second machine. They fill in
the form, press Add and read "can't start while a session is launching. Try again once it finishes." The two have
nothing to do with each other. The dialog covers the launch, and the message stays on screen after the launch has ended,
so they have to keep trying.

## Details

`refusal()` (`crates/gui/farhelm-gui/src/hosts/add.rs:483-496`) and the sandbox form's `proceed()`
(`crates/gui/farhelm-gui/src/hosts/add/tensorlake.rs:393-412`) refuse on `launch_in_flight`
(`crates/gui/farhelm-gui/src/hosts.rs:1316`), which counts a new sandbox or container for the whole of its creation. The
error line is cleared only when a check starts.

Suspend is limited to the launch's own host, so a narrower exclusion exists elsewhere. Verify: read the two refusals.
Fix: let the check of another host go ahead, or wait and go on by itself. At least clear the line when the launch has
ended.

Suggested bucket: `other`, because the message is clear and trying again works.

Confidence: Confirmed from source.

Possible cover: R-0762X and R-XTSRJ specify that launches and host changes exclude each other, without a reason. R-X9EF2
says that 'host changes elsewhere' proceed during a pending launch, which is not what happens here.
`sign-in-button-silent-during-launch.md` and `host-command-refusal-hidden-from-rail.md` cover refusals that are not
shown; this one is about the refusal itself.

From the whole-product user-experience review at the reviewed commit. Source reading only; nothing was built or run. The
code on the main branch of 2026-12-24 still behaves this way.
