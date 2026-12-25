# The template editor leaves some hosts out of its list without a reason

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user adds a host that is switched off, then makes a template for it. The host is in the Hosts panel but not in the
template's Host list, and nothing says why.

The same happens to a host that was reinstalled, so that Farhelm reports a changed identity. A template that already
uses it shows only "Previously saved host (unavailable)", without the host's name or a word about the identity that
needs attention.

## Details

Confidence: confirmed from source.

`host_select` (`crates/gui/farhelm-gui/src/templates/editor/rows.rs:713-760`) drops every host for which
`install_identity` (`templates/apply.rs:86-91`) gives nothing: one whose identity does not match, or one with no
recorded identity because it was never reached. If no host qualifies, the list is empty.

Fix: list these hosts as unavailable with the reason, as the container host list does for a host without Podman. When a
saved host's identity matches a listed host, show that host's name.

Bucket: `other`. The user can find the cause in the Hosts panel.

Coverage: `R-N5PTQ` explains why such a host cannot be chosen, since a template names a host by its install identity. It
does not say that the omission may go unexplained. `R-0ZDVS` requires an explanation for the same omission in Save as
template.

This came from the whole-product user-experience review at the reviewed commit. It rests on reading the source; nothing
was built or run.
