# The test for clicking a file link whose text just changed draws a frame first, so it cannot fail

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Farhelm must not download a file when the text under the pointer changed between the last picture on screen and the
click. The code gets this right today, but the only test for it on file links lets the screen update before it clicks,
so it would stay green if that protection were removed.

## Details

Bucket: `other`. A test gap; the shipped behavior was read and is correct.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-terminal-files-1/l3`. Source and contract analysis only, unless the text says
otherwise.

Location: `crates/gui/farhelm-gui/src/terminal/files/tests.rs:1373`

a_click_right_after_output_changed_the_path_is_judged_on_the_new_text (files/tests.rs:1373) says the output is delivered
and 'a click follows at once, with no frame asked for in between'. It delivers the output, then calls run_until_parked
(1382) before the press (1383). In GPUI's test mode every update ends by drawing each dirty window
(vendor/gpui/src/app.rs:2495-2509, flush_effects), and applying output that changes what is drawn notifies the view. So
a frame with the new path is drawn before the press. In that frame place_disclosure (terminal/attached.rs:3252) drops
the old path's display, because its link is no longer the wanted one. The press then finds no display at all and records
no file disclosure. The guards that matter when no frame was drawn, shown.link == link and file_hover_ready in press
(attached.rs:4174-4182), are never what decides. Removing both would leave this test green.

No other test of this window was found for file links: a_replacement_file_check_cannot_inherit_a_press (1564 on) redraws
between the changes and pins the generation, and a_second_click_before_the_panel_is_shown_stays_silent changes no
output. The web-link test shows the working technique: a_printed_address_extended_on_the_next_row_opens_its_new_address
(attached/tests.rs, about 5555-5620) applies the output and dispatches the click inside one window update with
test_support::click_before_redraw, and asserts the changed link as its premise.

Product behavior, from source: apply recomputes the hovered link before any draw (terminal.rs refresh_hovered_link,
754), so the press sees the new path while the display and the check still name the old one, file_disclosure stays None
and link_released returns. No product defect.

Fix: apply the output and dispatch the click in one update, asserting before the click that the old display is still
held.

Conclusion from source; the test was not run or mutated.

Confidence: confirmed from source that a frame is drawn first; likely that no other test pins the two guards (searched
by reading the file tests and by grep for same-update clicks).

`R-M5XPE` (`CONTRACT/file-links.md`) lists this test among those that enforce "The link text must stay unchanged from
hover".
