## What this was about

Importing a configuration recreates remote host entries. Even importing your own export loses the way you organized
remote sessions. The maintainer chose to keep replacement and warn about the loss before you confirm.

## Things you should know

Export help now explains what the file leaves out. The import question warns that remote sessions lose their group
memberships, pins and pin order, mutes and read marks. The list of recent remote folders goes away too, even if you
import the same hosts. Groups left empty disappear. Local sessions keep their organization. Remote sessions and files
stay on their hosts. On small windows you may have to scroll for the details about what stays.

## Open questions and possible follow-ups

The question still doesn't list which hosts will disappear or explicitly say their agents keep running. I left that
separate request in the feedback queue because naming missing hosts needs more information from the helm and this
decision covered session organization.

## PRs

- [#6901](https://github.com/scode/farhelm/pull/6901/changes) explains export omissions and warns before import.

## Checks run, reused and skipped

- On Ubuntu 24.04 x86_64, recorded `cargo nextest run --locked -p farhelm-gui --lib` for settings search, transfer,
  import and export with four slots and no retries. All 103 passed on each run, with no runtime skips
  (`2e4dbad6-a4ee-4d32-9be8-7936947ea66a`, `bd992f52-6468-43c7-924b-aa54debaf83e`,
  `c8848a8f-cc2a-4cd4-9802-09d09e6d690c`). This covers accessible wording and visibility at minimum window size with
  matching and mismatched versions.
- Recorded `python3 scripts/check-gui-goldens.py --jobs 16 --update` on the same platform before and after review
  (`a84f8b91-d81f-4048-90a4-31e92b90be7b`, `413c1f17-0518-4188-b488-75f36fe6edbb`,
  `b5441d1c-17ec-42b0-abcb-75c1add141d4`). Inspected and updated the six changed images out of 822, covering export and
  both import dialogs in light and dark mode.
- Reused the latest tests and renders at `ef90c092` because only the reference list and a test comment changed
  afterwards. Rust formatting, Markdown formatting of changed material, instruction, changelog, test sleep and
  whitespace checks passed. Spec checks found no errors and 386 warnings unrelated to the changed rules.
- Skipped live imports, macOS, the workspace suite and CI. Only the displayed text changed in the app. The tests and
  captures exercise the affected screens directly.

## Review gate

Opus High flagged the risk of clipping, missing context and references. I shortened the warning, added a visibility
check, restored the export explanation and corrected the references and changelog. Spec review deferred to landing
(#6855). The work follows the approved plan, so the landing monitor reviews the rebased change. Antigravity (Gemini 4
Neon High) identified three wording issues. I grouped the export omissions, moved the warning about empty groups next to
the other losses and clarified what stays.
