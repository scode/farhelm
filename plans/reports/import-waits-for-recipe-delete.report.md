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
