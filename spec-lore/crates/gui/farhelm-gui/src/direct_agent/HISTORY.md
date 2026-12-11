# History: crates/gui/farhelm-gui/src/direct_agent

Read before changing or removing a cited rule; nothing here is a current rule.

## Decisions

- 2026-12-11 (R-Q76YA): sending `/clear` sets following, as sending a prompt does, so the cleared conversation opens at
  its bottom; the rule's list of what sets following had left it out; source: the whole-stack spec review of the
  `acp-slash-commands` plan
- 2026-12-11 (R-P8XKC, R-7Q1B1, R-51AQN): with the slash-command menu open, Up and Down move its highlight ahead of
  prompt history, Enter runs the highlighted row instead of sending the draft, and plain Tab completes the row instead
  of moving focus; with the menu closed, Enter on a built-in command typed in full runs it, and anything else starting
  with `/` is sent as a prompt; source: the `acp-slash-commands` plan's acceptance criteria, of which the menu being
  worked with Up, Down, Tab, Enter and Escape and an unrecognized `/command` going out as a prompt restate the
  maintainer-approved R-QHC43 wording, and plain Tab completing while the menu is open the maintainer-approved R-Y35VV
  wording.
- 2026-12-11 (R-51AQN): the menu opens only on a user edit of the draft, never on a restored draft or a history walk,
  and an Escape that closed it keeps it closed until the next edit; source: the `acp-slash-commands` plan's acceptance
  criteria (that Escape closes it without clearing the draft restates the maintainer-approved R-QHC43 wording).
- 2026-12-11 (R-51AQN): `/clear`, `/model <choice>` and `/effort <choice>` are not queued as prompts are (an agent's own
  command and any other `/` text are prompts and queue as prompts do): while the surface cannot send they are refused
  with a note under the editor and the draft is kept. The surface's queue holds prompts only, and the alternative of
  holding a command until the reconnect was not taken in this first slice; source: executor decision in the
  `acp-slash-commands` plan.
- 2026-12-11 (R-51AQN): the built-in `/model` and `/effort` rows are listed even when the agent advertises no such
  setting, and running one then gives a refusal note, so the built-ins stay the same three in every session; source:
  executor decision in the `acp-slash-commands` plan.
- 2026-12-11 (R-67S0N, R-51AQN): Tab puts an advertised command or choice in the editor in its escaped spelling, not
  raw, and sending reads that spelling back to the advertised value: a choice by its escaped ID, and a prompt starting
  with an advertised command's escaped name has the name put back raw. Rejected: completing raw (the editor would hide a
  direction override or a zero-width character the menu escaped) and refusing Tab on unsafe names (the user could not
  complete such a command at all); source: executor decision in the `acp-slash-commands` plan, answering an independent
  review's finding.
- 2026-12-11 (R-P8XKC, R-51AQN): with the menu closed, a built-in runs only from a one-line draft that starts with its
  slash, trailing spaces aside, and a typed choice is resolved by one precedence (exact ID, exact name, then each
  ignoring case) that the open menu's highlight shares, ahead of the active choice; source: executor decision in the
  `acp-slash-commands` plan, answering an independent review's findings.
- 2026-12-11 (R-51AQN): the menu's height is capped to the room above the ask bar and editor, and where not one row fits
  it draws nothing and the keys treat it as closed, rather than letting the layer manager's clamp move it over a waiting
  request; source: executor decision in the `acp-slash-commands` plan, answering an independent review's finding.
- 2026-12-11 (R-51AQN, R-P8XKC): the highlight is held by the row's identity rather than its index, and a menu with no
  highlighted row reads the draft as typed on Enter; a history walk closes the menu; any line-ending character (U+2028
  and U+2029 included) makes a draft text rather than a built-in; a choice's escaped ID outranks another choice's raw
  ID; history and put-back prompts show advertised command names escaped; source: executor decisions in the
  `acp-slash-commands` plan, answering an independent review's second round.
- 2026-12-11 (R-51AQN): Tab keeps a completed choice as the menu's pick until the user edits the draft or moves the
  highlight, so the agent withdrawing that choice cannot leave Enter on another one the completed text still matches
  (`pro-preview` after `/model pro`); source: executor decision in the `acp-slash-commands` plan, answering an
  independent review's third round.
- 2026-12-11 (R-67S0N): the menu's rows, their accessible names, the status line's model and effort, and a refusal that
  quotes a typed choice carry host text escaped like every other host string on the surface; source: the
  `acp-slash-commands` plan's acceptance criteria.
- 2026-12-11 (R-51AQN): an advertised command that shares a built-in's name is listed as the agent's own row after the
  built-ins, rather than left out, since R-QHC43 lists every command the agent advertises. Running that row sends it to
  the agent as a prompt, and Tab on it completes the name without a trailing space so the menu stays open with that row
  still picked; the name typed with the menu closed still runs the built-in, and typed exactly it highlights the
  built-in; source: the `acp-slash-commands` plan coordinator's decision (in its log), answering the stack's
  spec-compliance review.
- 2026-12-11 (R-51AQN): whether the menu is drawn for want of room is decided by the layer manager as it draws
  (R-JARBF), not by the menu re-measuring in a frame of its own, which had needed a lint exception outside the exception
  owners (R-6ZC3N). Where it is not drawn, Enter, Tab and the arrows treat it as closed and Escape still closes it. The
  rule's summary now carries the built-ins' never-queued rule, the kept chips and the identity-held highlight, and its
  mechanism moved to the code's docs; source: executor decision in the `acp-slash-commands` plan, answering the stack's
  spec-compliance review.
- 2026-12-11 (R-67S0N, R-51AQN): a prompt the editor gets back (a history walk, a put-back after a reattach) shows its
  leading `/word` escaped when it holds an invisible or direction-changing character, whether or not the agent still
  advertises the command, where it had been escaped only while advertised, so a withdrawn command's name never came back
  raw; R-67S0N's summary names the editor's escaped spelling, and R-51AQN's detail says a built-in waits only for a
  live, connected surface, not for the turn to end, as the code always did; source: the landing monitor's fixes for the
  `acp-slash-commands` plan's landing spec-compliance review.
