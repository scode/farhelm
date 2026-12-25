# A sandbox is suspended as idle while the user is using it through a tunnel, a download or a shell tab

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

An agent in a sandbox finishes a web app and starts its server. The user opens the localhost link and tries the app in a
browser for half an hour without typing in Farhelm. At 30 minutes, the default, Farhelm suspends the sandbox and the
page stops answering. The browser cannot say why. Back in Farhelm they read that it was suspended 'because it was idle'.
A long download, or a long test run in a shell tab, is stopped in the same way. The help beside the setting mentions
shell tabs but neither tunnels nor downloads.

## Details

`sessions_block_idle` and `Idle::current` (`crates/farhelm-helm/src/environment/auto_suspend.rs:26-35`, `:92-108`) look
at session states, input, changes in progress and approvals. The tunnel relay never records activity
(`crates/farhelm-helm/src/tunnels.rs:318-328`), although an upload does (`crates/farhelm-helm/src/uploads.rs:193`). The
timer goes straight to Suspend, with no notice before. The help is `IDLE_AUTO_SUSPEND`
(`crates/gui/farhelm-gui/src/environment_ui.rs:1679-1690`), the later sentence is at `:1457`, and the docs have the same
gap (`website/src/content/docs/docs/using/tensorlake-sandboxes.md:236-242`).

To verify, read those places beside R-AM9XZ. A fix counts new tunnel connections and running downloads as use, perhaps
with a limit so that a forgotten page that polls does not keep the sandbox awake for ever. A notice a few minutes
before, with a way to keep the sandbox running, would also cover shell tabs. At the least, the help and the docs should
name tunnels and downloads, and the later sentence should say what was not seen (no typing and no working agent) instead
of 'idle'.

Confidence: confirmed from source and from the rule's own text. What the browser shows is inferred.

Suggested bucket: `high`. Trying an agent's web app is ordinary use, the default setting triggers the suspension, and it
appears in another program. `other` is defensible, because Resume brings everything back.

Possible cover: R-AM9XZ says that tunnels and downloads 'are not activity signals, so a sandbox used only through them
can be suspended'. It gives no reason and does not call this accepted; its only '(accepted)' concerns a stalled voice
recording. R-0AT2H accepts the risk of misreading an agent's status and asks for the warning about shell tabs.

This came from the whole-product user-experience review. It rests on reading the source; nothing was built or run.
