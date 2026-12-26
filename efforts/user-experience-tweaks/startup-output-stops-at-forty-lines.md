# A chat session's startup output silently stops after 40 lines

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The user starts a chat agent in a new checkout whose setup command installs dependencies. The pane shows the first lines
of output and then stops, although the work goes on for minutes. For a repository with many branches, the list of
branches and tags alone can use up what is shown. Nothing moves and nothing says that later output is not displayed. The
user concludes that the setup hangs at the last line and stops it.

## Details

Bucket: `other`. Nothing breaks if the user waits, but the display invites stopping healthy work.

From the whole-product user-experience review at `a81241ccde7526f6b3020e5624c9e9c6accffef9`. Source analysis only:
nothing was run.

`STARTUP_STDERR_NOTICES` is 40 (`crates/farhelm-supervisor/src/direct_agent/runtime.rs:204`). `on_stderr_line`
(`:1121-1152`) shows a line only up to that number and then only counts. The notice about omitted lines is added when
the start fails (`R-8SQ2T`). The first fetch names all branches and tags
(`crates/farhelm-supervisor/src/launch.rs:3283-3297`), and the clone and the setup command follow (`:3254-3263`,
`:3012-3032`), all into the same output.

Verify by feeding a starting core 41 lines and looking at the events.

Fix: keep the newest lines in view in place of the oldest. At least say at the limit that further output is not shown
and that the setup goes on. Fetch without the list of refs. An elapsed time on the starting line
(`hung-agent-start-shows-only-starting.md`) helps too, but does not replace this.

Confidence: confirmed from source for the limit and the silence. How many lines ordinary setups print was not measured.
Possible cover: `R-20EX4` (`CONTRACT/checkouts.md`) and `R-8SQ2T` specify the bound and the notice on failure. The
reason `R-20EX4` gives is that progress is visible, which argues for the finding.
