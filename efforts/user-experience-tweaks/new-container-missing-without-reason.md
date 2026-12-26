# New container disappears from the Host menu without a reason when no host can run containers

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user who has read about container sessions, or used one last week, opens the Host menu and sees New sandbox but no New
container. Podman may be missing, too old or broken, or the first check since Farhelm started may still be running. The
menu does not say which, so the feature looks absent or removed. On a healthy setup the entry is missing for the first
seconds and then appears by itself. The reason is shown in Settings, on the Containers page, which nothing here
mentions.

## Details

`environment_choices` (`crates/gui/farhelm-gui/src/launcher/destination_rows.rs:98-134`) keeps only container hosts for
which `container_reason` is `None` in launch mode (line 112). With none left, `default_place` returns `None`, and
`offered_environments` (`crates/gui/farhelm-gui/src/launcher/view/placement.rs:175`) drops the provider unless the draft
already targets it. `container_reason` (`crates/gui/farhelm-gui/src/launcher/request.rs:175`) gives a reason for a
missing check, a failed one and an unroutable host.

The reasons are drawn on disabled rows of Container host, but that list is reachable only through New container. The
test `new_container_needs_a_usable_container_host` pins the omission. New sandbox was changed to be listed always,
tagged "needs setup", because a missing row teaches the user nothing; the same argument applies here.

Fix: list New container whenever some host could hold containers, tagged like New sandbox ("needs setup", or "checking"
while the first check runs). Choosing it should show the disabled Container host list with its reasons and a way to the
Containers page.

Confidence: confirmed from source. Suggested bucket: `other`, because the feature is experimental and Settings has the
reason. `high` is arguable for a user whose working setup silently loses the entry.

Possible cover: R-W2PMD offers New container "wherever it has a usable place" without giving a reason for the silence.
R-CWJ7Q says that the launcher shows why a host is unusable, which fails when every host is unusable. The container
guide on the website makes the same promise.

This came from the whole-product user-experience review. It was read in source and not run. The behavior is unchanged on
main at `f3cacd97a`.
