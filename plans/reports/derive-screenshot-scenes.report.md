### What this was about

The screenshot comparison tool refused to run when a new reference picture appeared in the golden manifest without a
matching manual entry. Separately, three app scenes could miss their subjects on a small screen.

### Things you should know

The tool now takes all 413 golden names from the manifest, including the 106 without manual entries. It keeps custom
titles and old-interface comparisons where supplied. Missing pictures and themes still fail the batch. Neither the
manifest nor the stored pictures changed.

I checked the actual pictures in both themes at both widths. Notifications shows all four default sound switches. The
last line of local-network help sits above the Permissions footer, and Remove opens the confirmation dialog. The
Tensorlake screenshot shows “Command copied” below Copy within the existing 1.5 seconds. I also repaired the preceding
steps that missed Create SSH key, the Credentials page or the Claude Code section.

### Open questions and possible follow-ups

None.

### PRs

- [#7065](https://github.com/scode/farhelm/pull/7065/changes) Include every golden in screenshot comparisons and repair
  Settings captures.

### Checks run, reused and skipped

All 51 script tests passed at `402696bf` (`33942440-354b-4d68-af2e-c2700d56323d`), including fake capture, page order,
counts, multi-platform pictures and invalid overrides.

```sh
python3 scripts/record-test-run.py --kind development --selection 'Screenshot batch catalog and fake bridge' --concurrency 'serial unittest' -- python3 -B scripts/test-gui-screenshot-batch.py
```

For the real Linux app I ran the two affected groups in scene order, one app at a time. The original narrow light run
bypassed the catalog failure to exercise the old steps. Seven scenes failed (`51d5f0b1-16c3-4361-a783-db1b388a088b`),
including all three requested scenes.

Both repaired groups passed at `24ee4b8d` with 100 captures (`132b9984-3fc7-4fc1-b410-b9bf3490fc82`). Only the SSH key
setup changed afterward, so the scripted-host group still applies. One worker sync stopped before testing. The final
zero-session group passed all 24 captures (`b3cf4a95-4340-4320-bd13-bd7e2b33bca2`). The redacted command below shows the
two-group run. The last run used only `--sessions 0`.

```sh
python3 scripts/record-test-run.py --kind development --selection 'Screenshot batch after1' --concurrency 'one app at a time, two full start groups' --termination-grace 30 -- python3 -B -c 'import json,runpy,sys,shutil
from pathlib import Path
batch=runpy.run_path("scripts/gui-screenshot-batch.py")
out=Path(sys.argv[1])
scenes=json.loads(batch["SCENE_LIST"].read_text()) if sys.argv[2]=="original" else batch["load_scenes"]()
groups=[["--sessions","0"],["--sessions","1","--scripted-hosts"]]
scenes["app_scenes"]=[s for s in scenes["app_scenes"] if s.get("start") in groups]
scenes["foundation_goldens"]=[]
if sys.argv[2]=="original":
    scenes["app_variants"]=[v for v in scenes["app_variants"] if v["size"]=="narrow" and v["theme"]=="light"]
record=batch["capture"](out,scenes,sys.argv[2]=="original",goldens=out)
print("SCENE FAILURES",record["errors"],record["start_failures"],record["stop_failures"],flush=True)
shutil.make_archive(str(out),"gztar",out)
sys.exit(int(batch["capture_failed"](record)))' "$OUT" updated
```

Markdown formatting, instruction checks and whitespace checks passed. The spec check reported 371 warnings and no
errors. I skipped unrelated app scenes, golden regeneration and other product suites because the change affects
comparison tooling and these two groups only.

### Review gate

Opus High caught stale wording, a redundant check and a possible race while waiting for the account to load. The setup
now waits for Create SSH key itself. No in-app wording changed, so I skipped the text review. The whole-stack spec
review was clean at `402696bf`.

### Landing

The screenshot comparison tool now includes every reference picture in the golden manifest without a manual entry for
each. The three Settings scenes that missed their subjects on a small window are repaired too. This is maintainer
tooling, so nothing changes in the app.

This was the only plan in the round. Since the work was based, main had gained only plan queue updates and this plan's
report, so nothing could interact with it. The rebase had no conflicts and left the change exactly as delivered. I made
no fixes.

I skipped both landing reviews. The executor's final review against the product's rules had already covered this same
change and was clean, after the problems its earlier code review found were fixed. The review comparing the change with
what main gained had nothing to compare, because main had gained only plan queue updates and this plan's report. I still
read the whole change myself and found no problems.

Nothing is left over from this landing.

I ran no new runtime tests, because the code is the same as the executor tested. I reused these runs:

- the tool's 51 script tests, which all passed on the final code (`33942440-354b-4d68-af2e-c2700d56323d`)
- the real app captures for the group with the Tensorlake scene, which passed on the final code
  (`b3cf4a95-4340-4320-bd13-bd7e2b33bca2`)
- the real app captures for the group with the Notifications and Permissions scenes, which passed one revision earlier
  (`132b9984-3fc7-4fc1-b410-b9bf3490fc82`). The executor reports that the last revision changed only how the Tensorlake
  group reaches Create SSH key, so I counted that run too.

I loaded the committed scene list with the landed tool, and it gave 413 reference picture names, matching the report.
The spec check reported no errors and 371 warnings, the same number as at the previous landing. The instruction, TODO,
Markdown formatting and whitespace checks passed. Main now matches the tree I checked, apart from status changes in the
plan queue.

I skipped the Rust tests and linter because no Rust code changed. I didn't regenerate the reference pictures because
neither they nor their manifest changed.

```sh
python3 -B scripts/spec-for check
python3 scripts/check-agents-md.py
python3 -B scripts/todo-picker.py check
dprint check <changed-Markdown>
git diff --check <base> <tip>
```
