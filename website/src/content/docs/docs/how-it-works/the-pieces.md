---
title: The pieces
description: "The Farhelm app, the helm, supervisors and hosts: what each one is and where it runs."
sidebar:
  order: 1
  badge:
    text: Stub
    variant: caution
---

:::note[Stub]

This page is planned but not written yet. The text below says what it will cover.

:::

The mental model in one diagram and a paragraph per piece: the Farhelm app on your Mac (a Linux desktop app is not yet
supported), whose window is what you look at and which runs the helm (the one control plane) inside it; a supervisor on
each host (the owner of that host's sessions); and the hosts themselves, the computer the app runs on and the machines
you add. Also where each one runs, and that the supervisor on your Mac keeps running after you quit Farhelm. Also that
one Farhelm manages each host at a time, and how
[taking a host over](/docs/using/manage-hosts/#take-over-a-host-from-another-farhelm) moves it. And the small Farhelm
processes the supervisor starts on its host to keep each terminal running, and each
[Antigravity (Farhelm)](/docs/agents/antigravity/#antigravity-farhelm),
[Claude (Farhelm)](/docs/agents/claude/#claude-farhelm), or [Codex (Farhelm)](/docs/agents/codex/#codex-farhelm) agent
with its transcript, while the supervisor itself restarts or updates.
