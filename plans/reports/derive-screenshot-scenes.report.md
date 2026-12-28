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
