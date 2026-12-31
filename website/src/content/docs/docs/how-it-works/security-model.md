---
title: Security model
description: What Farhelm exposes and trusts, and the connections it makes on your behalf.
sidebar:
  order: 3
  badge:
    text: Stub
    variant: caution
---

:::note[Stub]

This page is planned but not written yet. The text below says what it will cover.

:::

What Farhelm exposes and trusts: SSH for reaching hosts; the app's window, which reaches the helm built into it over
loopback only, with a credential made fresh at each launch; a helm that refuses any request a page in your browser
sends; and no Farhelm relay or account. Adding an SSH host needs no root;
[Tensorlake sandboxes](/docs/using/tensorlake-sandboxes/) use passwordless sudo to prepare user services and need a
Tensorlake account. Also how much the helm is trusted with on each host, since it can run commands there, and what an
agent on one host can do to sessions on others through Farhelm, with your approval or a host's **Run farhelm commands
without asking**. The narrower **Manage sessions on this host without asking** covers session actions only on that same
host, including a copy's source; it grants no authority over other hosts or templates. Both choices still need Farhelm
to be open, because the [helm](/docs/how-it-works/the-pieces/) runs inside the app. Host changes (adding, editing or
removing a host) and resuming a **Codex (Farhelm)** conversation with an active or unknown goal always need your
approval ([Approve what agents do](/docs/using/approve-agent-requests/)). Agent requests to start or restart **Claude
(Farhelm)** require a Linux x86-64 SSH host and require **Allow Claude (Farhelm)** and Claude's folder-trust switch to
already be enabled (approving a request never turns either switch on). The SSH prerequisite for adding a host is in
[Add a remote host](/docs/get-started/add-a-remote-host/). It will also cover
[SSH sign-in](/docs/using/manage-hosts/#sign-in-to-a-host): answers you type go straight to SSH and are never stored or
logged (though if SSH itself prints an answer in its error text, that message can appear locally in **Hosts**). That a
host's memory of which Farhelm manages it guards against connecting two Farhelms by accident, not against your own
programs on that machine. And that Farhelm trusts your own configuration, such as your `PATH`, your SSH destinations and
the flags in your custom commands. It will also cover the connections that leave your machines: setting up or updating a
host, including the automatic remote host updates that are on by default, downloads Farhelm's release files from
get.farhelm.io, which hands them over from GitHub, feedback you choose to send goes over HTTPS to a feedback service the
project runs ([Send feedback](/docs/using/send-feedback/)), and the Farhelm app on your Mac checks get.farhelm.io for
new releases and downloads them, checking each one's signature, by itself unless you turn that off
([Update or uninstall Farhelm](/docs/using/update-and-uninstall/)). The app also checks get.farhelm.io for announcements
from the Farhelm project when it starts and every 12 hours, shows only ones signed by the project, and sends no account,
version or machine details with the request; **Check for announcements** in
[Settings → Notifications](/docs/using/settings/#notifications) turns that off. If you set up
[ntfy alerts](/docs/using/session-list/#ntfy-alerts), your helm sends a waiting session's name and its host's name to
the ntfy server you chose, where anyone who knows the topic can read them. An alert that an agent is blocked also
carries the reason the agent gave, in its own words, which may include file paths, commands or anything else it wrote.
And downloading a file from a session's terminal: the helm can read any file the session's account can read on that
host, and files saved on your Mac are marked as downloaded (the macOS quarantine mark, like browser downloads, so macOS
warns before opening downloaded programs or scripts; saves fail if the drive cannot store that mark). `Cmd`-click also
opens the saved copy in its default app for Markdown, text and JSON files and common image types by default.
[**File types to open with Cmd-click**](/docs/using/settings/#terminal) in Settings → Terminal can allow any file type
you add, including one that may run code in its default app, and warns beside each type Farhelm does not recognize as
safe. An opened HTML-like page can run browser scripts and send requests to services on your computer, including
localhost on other ports. Plain clicks only download; check the disclosed host and path first
([Work in a session](/docs/using/work-in-a-session/#copy-paste-and-links)). And opening links: with your approval, or a
host's link permission, an agent on that host can make your browser open a web address, and the local-network permission
lets it reach addresses on your own machine and network without asking. Farhelm's optional localhost tunnels also let
you open a remote development server as a local page, after accepting a separate warning about cookies, local-network
access and other programs using the tunnel
([Open a remote localhost link](/docs/using/work-in-a-session/#open-a-remote-localhost-link)). It will also cover
[container session containment](/docs/agents/containerized-sessions/#proxies-and-containment). The checkout and selected
credentials live inside, with the host's home and checkout kept outside. Rootless Podman supplies containment. Farhelm
leaves network access, CPU and memory use unrestricted.

It will also cover [Antigravity (Farhelm)](/docs/agents/antigravity/#antigravity-farhelm),
[Claude (Farhelm)](/docs/agents/claude/#claude-farhelm), and [Codex (Farhelm)](/docs/agents/codex/#codex-farhelm)
sessions. A terminal shows what its program prints, but the transcript of such a session is Farhelm's own drawing of
what the agent sent, so Farhelm shows invisible and direction-changing characters in it as visible escapes (while
keeping real emoji intact), as it does for other text from your hosts, in the agent's replies, changes, question forms,
and approval requests (for startup notices, error output, and non-approval command output — never permission requests —
the host first removes standard terminal color, cursor, and erase codes and collapses overwritten progress updates,
leaving other control and invisible characters escaped in the app). Selecting and copying from the transcript copies the
displayed escaped text, whereas **Copy** on a waiting permission request copies the agent's original raw text —
including any hidden characters — and warns on hover when hidden characters are present. Farhelm offers those agents no
terminal and no file reading or writing through the protocol: the agent runs commands and edits files with its own tools
under your account on the host, as it would in a terminal, and Farhelm adds no access of its own. For **Claude
(Farhelm)**, the integration is off by default behind per-helm consent (**Allow Claude (Farhelm)**), runs only on Linux
x86-64 SSH hosts (never sandboxes or containers), requires Claude's folder-trust switch on every start and Restart
without editing `~/.claude.json` (pinning the resolved folder and refusing your home folder and its parents), requires
verified auto mode in Guarded launches (failing closed if auto mode is lost), offers one-time inline approvals for
supported built-in tools while declining MCP tools, sandbox exceptions, and credential-looking questions, and inherits a
Farhelm-configured Claude API endpoint on SSH hosts. For **Codex (Farhelm)**, Farhelm never sends a Codex API endpoint,
refuses command approvals, and warns that with automatic folder trust off Codex itself can still save trust for a new
project before the first message. Mid-session permission changes require live consent to the shown offer without
changing launch settings (switching modes in **Antigravity (Farhelm)** never removes a YOLO launch bypass, and `/clear`
restores launch permissions), the session list shows a green shield only with current verified evidence of checks
(falling back to amber with a hover reason whenever Farhelm cannot verify current permissions, including while
disconnected), and Markdown web links whose label differs from their destination open from the label only after the full
address is disclosed on hover or in the label's menu.

It will also cover Tensorlake's API, which the helm calls over HTTPS with your saved API key (including automatic status
checks, idle auto-suspension for registered sandboxes, and checking which recorded sandboxes and snapshots a replacement
key can see before saving it), Farhelm's own SSH key for those sandboxes, and the API key, GitHub tokens and agent
endpoint tokens stored unencrypted on the helm's machine. Forgetting an unreachable container host (**Forget this
host**) or forgetting a Tensorlake sandbox that no saved key can confirm — or uninstalling a remote host while its data
folder stays on disk — leaves any credentials Farhelm delivered there in place if that machine or sandbox still exists,
so delete them there or revoke them with the vendor. It will also cover the
[configuration export](/docs/using/settings/#export--import), which leaves secrets out unless you check **Include
credentials (unencrypted)** (in which case it holds them in plain text and should be deleted once imported), leaves SSH
host outbound tunnels out unless you check **Include SSH host outbound tunnels**, and leaves your pinned microphone
choice, **Allow Claude (Farhelm)** consent, and kept voice recordings local. Farhelm never stores Claude Code or Codex
subscription logins or sends them to your hosts; the only agent credentials it supplies are API endpoints, streamed
directly from memory to sandboxes and containers without creating a local temporary staging file on your Mac. When a
host or recipe has a chosen GitHub token, Farhelm passes it to Git for `github.com` over HTTPS through the process
environment (without editing Git configuration files on SSH hosts), replacing your own Git credential helpers for
`github.com` and preventing Git from handing the token to other helpers to save. A recipe's
[tunnels to your side](/docs/using/tensorlake-sandboxes/#tunnels-to-your-side) — and SSH host outbound tunnels
configured in Host settings → **Tunnels** — bind `127.0.0.1` ports on the remote host while connected and let anything
running there (including other users on a shared SSH host) reach the configured services through the helm's machine.
These tunnels use the host's existing connection, including your SSH configuration and **ProxyJump**. Voice dictation
uses macOS microphone permission, does no transcription, and makes no external network call: audio is written privately
on disk on your Mac as a WAV while recording and if kept after an interruption (until delivered or discarded), and
uploaded directly to the session's host over the existing host connection.
