# The container guide says a stopped container can be started by launching on it, but New never offers it

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user's container stays Stopped after its automatic start failed. The guide says that it can be started manually "with
Resume or by launching on it". The user opens New and looks for the container in the Host menu. It is not there.
Choosing New container with the same recipe makes a second, empty container without their files.

## Details

The sentence is in `website/src/content/docs/docs/agents/containerized-sessions.md:117-118`. Every container belongs to
a session, and the launcher leaves such hosts out unless one is already chosen
(`crates/gui/farhelm-gui/src/launcher/view/host_picker.rs:131`). The helm refuses an ordinary create there
(`crates/farhelm-helm/src/sessions.rs:1645-1655`). Only a dialog that keeps the session's own host, such as Replace
with, can wake it (`can_wake`, `crates/gui/farhelm-gui/src/launcher/request.rs:522`).

Fix: name Resume alone, or Resume and Replace with. This is a docs page, so the change belongs to a dedicated docs
session (`website/AGENTS.md`, "Regular changes do not edit docs pages").

Confidence: confirmed from source. Suggested bucket: `other`, because Resume is named first and works.

Possible cover: R-ESEV3 describes a launch on a stopped container and does not say that New offers one. The page did not
become outdated through a code change: the sentence is newer than the launcher's rule.

This came from the whole-product user-experience review. It was read in source and not run. The behavior is unchanged on
main at `f3cacd97a`.
