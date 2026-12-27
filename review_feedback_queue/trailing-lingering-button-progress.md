# No spoken reason for a busy button

Reviewed commit: be0ae95235d55dc8931d12e6512b2c0927355b5f

## TLDR

Keep sessions running can sound unavailable without telling a screen reader user that a request is already in progress.

## Details

Later partial fix. Busy buttons expose unavailable via aria_disabled now, satisfying that part of R-R6TZG. The reason
that the request is pending still isn't in the label. See `crates/gui/farhelm-gui/src/components/button.rs`
(Button::busy), `crates/gui/farhelm-gui/src/components/button.rs` (Button::render).

### Evidence at the reviewed revision

Later partial fix. Busy buttons expose unavailable via aria_disabled now, satisfying that part of R-R6TZG. The reason
that the request is pending still isn't in the label. See `crates/gui/farhelm-gui/src/components/button.rs`
(Button::busy), `crates/gui/farhelm-gui/src/components/button.rs` (Button::render).

### Evidence at the reviewed revision

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `systemd-3/l14` at `crates/gui/farhelm-gui/src/settings/containers/lingering.rs:102-110`.

In crates/gui/farhelm-gui/src/, compare the same host while idle and pending.
settings/containers/lingering.rs:73-84,102-110 passes only busy to the control on both surfaces.
components/button.rs:477-489 explains that GPUI cannot expose this distinction and advises including it in the name. At
:1157-1168,1181-1186 the focused control swallows Enter and Space while retaining the same spoken label. The separate
host and session progress UI excludes this work (hosts/progress.rs:339, hosts/status.rs:191,
session_list/outcome.rs:336). Give this control a pending accessible name or expose an adjacent status until the reply.

Suggested bucket: other, missing feedback during a host wait even for a single host.

Confidence: confirmed by source, no execution.

Possible cover: none

Proposed drop: none
