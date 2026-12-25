# An update refusal the user has read still raises a warning that leads nowhere

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The user presses Update in the session list. A dialog says why it was refused and they close it. The host now carries a
warning, 'Setup or update needs attention'. They press Details to see what else is wrong. Hosts opens, the warning
vanishes and the row says nothing. The reason they had already read is gone.

## Details

The refused branch in `crates/gui/farhelm-gui/src/hosts/update.rs:227-230` calls `status::failed`, which raises the
warning while Hosts is closed, and then `refusal::show_and_forget`, which drops the stored reason once the dialog has
opened. The row then has nothing to draw. If the host also has a connection error, Details shows that unrelated error.

The module's comment (`update.rs:35-41`) says the warning is raised 'whether or not the dialog showed it' and gives only
the old app as the reason.

Verify: read the branch. Fix: raise the warning only when the dialog did not open, or keep the reason under the row
until the user has seen it there.

Suggested bucket: `other`, because it confuses and nothing is lost; pressing Update again shows the reason.

Confidence: Confirmed from source.

Possible cover: R-6V03Q marks a failed setup or update while Hosts is closed. It does not mention a refusal that was
already read.

From the whole-product user-experience review at the reviewed commit. Source reading only; nothing was built or run. The
code on the main branch of 2026-12-24 still behaves this way.
