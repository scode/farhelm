### What this was about

You delete a recipe called `build`, then import settings containing a recipe with the same name. If Delete was still
waiting behind another request, it could run after the import and remove the recipe you just imported. You'd have to
import it again. In triage you chose to refuse the import until the helm answers Delete.

### Things you should know

You can still close Settings during a deletion. Even if you reopen it, **Import configuration…** now shows “Not
imported: a recipe is being deleted. Wait for it to finish, then import again.” No file picker opens. The app checks
again when you confirm an import. If it refuses there, the question stays open. Nothing retries automatically.

This applies to any unanswered recipe deletion, even if the file contains unrelated recipes. Once the helm replies, you
can try again. If it says cleanup is still running, you can choose the file but the helm still prevents replacement
until cleanup finishes. The same helm check covers builds. A build alone doesn't prevent choosing a file.

### Open questions and possible follow-ups

- If cleanup finishes after the helm says it's still running and you later import the same name, the new recipe can show
  the old deletion message. That message neither deletes the recipe nor blocks import. I corrected a comment that ruled
  this out. Deciding when to clear old messages is separate from protecting the import.
- Reopening Settings during deletion of a leftover sandbox or container can still let you open the picker too early.
  That's a different operation already in the feedback queue. I found no evidence here that the import can finish ahead
  of that deletion.
- The Settings guide can mention this refusal at the next docs refresh. Code plans leave those pages to that flow.

### PRs

- [#7217](https://github.com/scode/farhelm/pull/7217/changes) protects imported recipes from a queued Delete.

### Checks run, reused and skipped

- Ran `cargo nextest run --locked -p farhelm-gui --lib -E <focused selection>` through the recorder on Linux x86_64. All
  99 selected tests passed in run `cae868f8-e694-4de1-abe0-30cc13c8cba6`. They cover Settings transfers, leaving the
  recipe editor, session outcomes and operation classification. The regression uses the real buttons and holds two
  ordered requests unanswered on a fake connection. It checks reopening, refusal and retry after a cleanup reply.
- Reused that run at `3fafdeb7` through `5d86ee62`. Only an archive link and comments changed afterwards. Rustfmt,
  targeted dprint, whitespace, changelog, instruction, test delay and spec checks passed. The spec checker reported 366
  warnings, including an unrelated existing warning about Restart. Rechecked formatting and rule citations on both files
  whose comments changed and whitespace across the final diff.
- Skipped a live reproduction and the full suite. The change is in the app and the tests control the exact order of
  replies. The helm's queue and import checks are unchanged. No screenshot scene changed.

### Review outcome

Opus found no code issues. Both reviewers checked the whole change against their assigned specs. I corrected and
verified comments locally after that review, including citations for what the helm does before and after a reply. The
final wording review found no issues on either import screen.

### Landing

Farhelm now refuses to import settings while a recipe deletion is still waiting for the helm's answer, so a delayed
Delete can't remove a recipe you just imported. You start the import again yourself once the helm has answered.

This was the only plan in its round. Since the executor started, main had gained only plan bookkeeping, and moving the
change onto the latest main altered nothing in it. The executor's full specification review therefore still applied and
I didn't repeat it. After that review the executor changed only comments. I read the whole change myself, found nothing
to fix and merged it as delivered.

I also checked whether you could start a Delete after pressing **Import configuration…**, while the file picker is open.
The import's own dialog covers Settings from that press, so you can't.

I left the executor's three follow-ups alone. The old deletion message that can appear on an imported recipe was
possible before this plan, and when to clear such messages is a separate choice. The leftover sandbox or container case
is a different operation with its own feedback entry. The Settings guide is updated only by the docs flow.

**Run at landing.** All 7,619 desktop unit tests passed on a Linux x86_64 cloud machine, because the test worker
couldn't be reached (`0d7fd5bc-d489-411a-8209-94c49ebef898`). Another 28 run only on request, such as benchmarks and the
screenshot comparison. The executor had run 99 of these tests and no lint. The lint of the desktop app passed. I turned
off three style rules that earlier landings found main already breaks. The formatting, whitespace, specification,
changelog, instruction and test delay checks passed. The Markdown check still reports old entries in the triage archive.
This change only added its own entry there, and old ones stay as they were written.

**Reused.** The executor's specification, code and wording reviews, as explained above.

**Skipped.** The screenshot comparison, because no test scene shows the new message. The helm's tests and end-to-end
tests, because only the desktop app changed. I ran nothing on a Mac.

```sh
cargo nextest run --locked -p farhelm-gui --lib
cargo clippy --locked -p farhelm-gui --all-targets -- -D warnings \
  -A clippy::large-enum-variant -A clippy::err-expect -A clippy::cloned-ref-to-slice-refs
python3 -B scripts/spec-for check
python3 releasing/check-changelog.py format
python3 scripts/check-agents-md.py
python -B scripts/check-test-sleeps.py
python -B scripts/test-check-test-sleeps.py
dprint check <changed Markdown files>
cargo fmt --check
git diff --check <base> <tip>
```
