# Pasted text keeps a hidden Ctrl+C character, which can break the shell's paste protection

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

When a user pastes text into a shell, the shell normally holds it as one block and runs nothing until the user presses
Enter. If text copied from an untrusted page or file hides an interrupt character (what Ctrl+C sends), the terminal acts
on it in the middle of the paste. The shell can then drop the block and read the rest as if the user had typed it, so
commands in it run without Enter. Other terminals had to fix the same problem; it has not been run against Farhelm.

## Details

Bucket: `highest`. Text copied from an untrusted source with a hidden Ctrl+C can run commands in a bash or zsh terminal
without the user pressing Enter. The step inside the shell is shown by public reports against other terminals (see the
end of the details), not by a run against Farhelm.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `sup-hosts-terminal-2/f2`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: R-DMFXM ('Pasted plain text passes through as ordinary terminal input') and R-BDRZG (a
paste is 'intentional delivery of the pasted content') describe pasting. Neither mentions control characters or accepts
that pasted text runs by itself, and the sanitizer already removes ESC despite both.

Established by source: PasteText (crates/farhelm-supervisor/src/grid_input.rs, 'Paste' section) removes the end-of-paste
marker and every ESC, converts line endings, and passes every other control character on. Its doc comment says this is
'so pasted text can never close the bracketed paste around it and have the rest run as typed commands' and that the
guarantee 'belongs here'. The test pasted_text_cannot_close_the_bracketed_paste (grid_input/tests.rs:383) tries only ESC
sequences. Nothing else on the way filters: the macOS, Wayland and X11 clipboard text reads
(vendor/gpui_platform_macos/src/pasteboard.rs:172; gpui_platform_linux 0.3.0, wayland/clipboard.rs:98 and
x11/client.rs:1872; the X11 helper behind the last was not opened), classify
(crates/gui/farhelm-gui/src/terminal/attachments.rs:189), pasted_text (crates/gui/farhelm-input-mapping/src/lib.rs:44),
GridInput::validate (crates/farhelm-proto/src/grid.rs, Paste arm, length only) and the host's write_input
(crates/terminal-host/src/host.rs:581).

Which programs act on it: any program that leaves the terminal driver's signal characters on, whatever it does with
bracketed paste.

- The driver: the installed termios(3) manual says that with ISIG set the INTR character generates SIGINT and is 'then
  not passed as input', and describes NOFLSH as 'Disable flushing the input and output queues when generating signals'.
  So by default unread input before the character is discarded, and the bytes after it are still delivered. QUIT and
  SUSP are signal characters too.
- The pty: the host keeps the kernel's defaults apart from VERASE and IUTF8 (crates/terminal-host/src/spawn.rs:371-397).
  The repository describes the same behavior: in the default mode the kernel 'intercepts or reinterprets control bytes
  (erase, escape, SIGINT) before the program reads them' (crates/farhelm-fixtures/src/fake_agent.rs, set_raw_mode).
- bash: its installed manual (5.2) has enable-bracketed-paste on by default, says interactive bash catches and handles
  SIGINT, and says readline echoes a character for 'a signal generated from the keyboard' (echo-control-characters).
  That points to signal characters being active while a line is edited. It does not say outright that they stay active
  during a paste, or what happens to the bytes after the interrupt.
- zsh: no manual or source is available here, so it is unsettled. bash and zsh are the supported shells
  (CONTRACT/global.md, R-3EAYV), and shell tabs are a shipped feature (CONTRACT/terminal-tabs.md, R-DR3QM).
- Agents: a program in raw mode turns signal characters off and gets the byte inside the paste. The test fake agent does
  this. No repository evidence was found for each real agent.

Rules: no rule that accepts it was found in CONTRACT/ and the module specs (searched for paste and control characters).
R-DMFXM (CONTRACT/attachments.md) says pasted plain text 'passes through as ordinary terminal input' and its detail
section says nothing more. R-BDRZG (CONTRACT/terminal-links.md) calls a paste 'intentional delivery of the pasted
content to the selected terminal' and is about programs reading the clipboard. Neither mentions control characters, ESC
is already removed despite both, and neither accepts pasted text running by itself. The commit that made the sanitizer
drop every ESC (dd9573cc0, 'make GUI pastes and template text safe') gives as its reason that hidden text could end a
terminal paste early. It adds that 'Other text, including ordinary Unicode, remains intact', which is a choice in a
commit message, not a rule. The initial-prompt check already refuses every control character but newline and tab
(check_initial_prompt, crates/farhelm-proto/src/launcher.rs).

Fix: in PasteText, drop or visibly replace control characters other than tab, CR and LF (and DEL), bracketed or not,
extend the test, and state the rule in the spec.

Confidence: confirmed by source that Farhelm delivers the character to a terminal whose driver acts on signal characters
by default. Likely for commands running. Unverified premises: that bash or zsh keeps signal characters active while
reading a paste and then reads the remaining bytes as typed; and that a source application puts such a character on the
clipboard. What would settle the first: readline's and zsh's terminal setup and interrupt handling source, or one
observation in each shell. Not observed in execution.

What would move it to `highest`: showing that a shipped shell runs the text after the interrupt character.

Possible cover: R-BDRZG and R-DMFXM, in part only, for the reasons above.

Added when recorded: the missing shell step has been shown publicly, which supersedes the statements above that it is
not established. The Ghostty advisory
[GHSA-4jxv-xgrp-5m3r](https://github.com/ghostty-org/ghostty/security/advisories/GHSA-4jxv-xgrp-5m3r) (CVE-2026-26982)
says that control characters such as `0x03` in pasted text "can be used to execute arbitrary commands in some shell
environments" and that "In testing, only Bash and Zsh were affected". Its fix replaces such characters with spaces, as
xterm does. [zellij-org/zellij#6114](https://github.com/zellij-org/zellij/issues/6114) reproduces it at a bash prompt
with bracketed paste on; 7 of 14 runs executed the line after the pasted Ctrl+C. Farhelm passes the same byte to a
terminal that keeps the kernel's default interrupt settings. It was not run against Farhelm.
