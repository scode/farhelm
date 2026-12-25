# A working agent in a sandbox is frozen 30 minutes after the laptop sleeps, though the app says only idle sandboxes are

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The user starts an agent in a new sandbox, gives it a task of several hours, sees it working and closes the laptop. The
question before launch said that Tensorlake suspends 'the idle sandbox' after 30 minutes without a connection, and this
one is not idle. On other remote hosts agents do keep running. Half an hour later the sandbox is frozen anyway. In the
morning the task has made 30 minutes of progress. Resume continues it, but the night is lost.

## Details

A session's sandbox is created with a timeout of 1800 seconds (`crates/farhelm-helm/src/tensorlake/hosts.rs:499`). The
project measured what counts: `lore/2026-11-03-tensorlake-sandbox-hosts-design.md:79-81` says that only traffic through
Tensorlake's proxy resets the timeout and that work inside the sandbox never counts. The misleading words are in the
creation question (`crates/gui/farhelm-gui/src/environment_ui.rs:388-396`), in the launch help and in the plan text
(`crates/farhelm-helm/src/environment/mod.rs`, about 618). The text shown after the fact leaves out 'idle'
(`environment_ui.rs:1464-1470`). The front page of the docs promises that agents keep running when the laptop closes,
with no exception for sandboxes (`website/src/content/docs/docs/index.mdx:26`, `:53`). The setting that turns off idle
suspension does not say that this limit still applies.

To verify, read those texts beside the measurement. A fix says in the question and the launch notice that the sandbox is
suspended 30 minutes after Farhelm disconnects, a working agent included, for example when the computer sleeps or
Farhelm quits.

Confidence: confirmed from source. The behavior of Tensorlake's timeout comes from the project's recorded measurement.

Suggested bucket: `high`. It defeats a main reason to use a remote sandbox, and the words given beforehand point the
wrong way. It is not `highest`, because Resume continues the processes.

Possible cover: R-NV79D and R-1FQYB require both timeouts to be explained and call this one an idle timeout. They do not
say that a working agent counts as idle. The risk accepted in R-0AT2H concerns the status that Farhelm reads while it is
connected.

This came from the whole-product user-experience review. It rests on reading the source; nothing was built or run.
