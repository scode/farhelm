# The Suspend question does not say which session is working or that the check failed

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user presses Suspend on an idle session. Last time it went through at once. This time Farhelm asks "Suspend the whole
sandbox? Every process in it freezes, including any other sessions, and continues on Resume."

Farhelm asks because another session in that sandbox is in the middle of a task, or because it could not check. It says
neither. That other session may not even be visible, if the list is filtered. To find out, the user has to cancel and
search. The question also says twice in a row that processes freeze and continue on Resume.

## Details

Bucket: `other`. A wrong answer is recoverable, because Resume continues the frozen processes.

`begin_shown` calls `read_activity` (`crates/gui/farhelm-gui/src/session_list/environment.rs:539`), which reduces the
answer to whether to ask. `HostActivity` (`environment.rs:556`) holds the sessions, and its `uncertain` method tells
known work from a reading that could not be trusted. `question` (`environment.rs:655`) then joins two fixed texts:
`suspend_question` (`crates/gui/farhelm-gui/src/environment_ui.rs:1532`) and `suspend_help` (`environment_ui.rs:1393`),
whose first sentence repeats the end of the other.

The question about marked sessions already does better: R-MVW5B (`CONTRACT/destructive-consent.md`) has it list
"activity or uncertainty" for each host. R-0QQ0X and R-D008V (`CONTRACT/tensorlake-hosts.md`) say when a single Suspend
asks and what its title and buttons are. Neither says that the reason is withheld.

Fix: hand the activity to the question and add one line, "Working now: <titles>" or "Farhelm could not check whether
anything is working here." Drop the repeated sentence. Hosts' Suspend reads its activity through the same function, so
check its question too.

Verify: in `environment_tests.rs`, open the question with one working sibling and with a failed read, and compare the
lines.

Confidence: confirmed from source; nothing was run. Found in the whole-product user-experience review.
