# Pasting a file on Linux Wayland from a root-level folder named like `/c|/`: should Farhelm fix the bar-to-colon translation?

- Outcome: tentative
- Reserved: yes, if twin root-level folders exist, Farhelm can silently upload the wrong local file to a remote session
  host
- Asked by: triage of trailing-wayland-attach-different-file-first.md
- Commit: 2f226eacbe7a4bb8d9be7f9e9532f71ece920116
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: not reviewed

## The question

On Linux (Wayland), if you copy or drag a file from a folder right at the root of the disk whose name is a single letter
followed by a vertical bar (such as `/c|/notes.txt`) using a file manager that leaves vertical bars unescaped in file
addresses (such as COSMIC's), and paste or drop it into a Farhelm session, Farhelm's address reader mistakes the leading
letter and bar for a Windows drive letter and turns it into a colon (`/c:/notes.txt`). Usually that fails with a
file-not-found error; if a matching file also happens to exist under `/c:/notes.txt`, Farhelm uploads that wrong file
without warning. Vertical bars anywhere deeper in a path (such as inside a home directory or under `/mnt` or `/media`)
already work.

The choices were:

- fix the Linux clipboard reader so a leading vertical bar stays a vertical bar;
- drop without changing code or Farhelm's written rules;
- document the quirk as a known limitation.

## As the user

I can't picture a realistic setup where I hit this. I would have to use administrator privileges to create a folder
named with one letter and a vertical bar directly at the top of my Linux filesystem (`/c|/`), copy a file from it in a
file manager that leaves vertical bars unescaped, and paste it into Farhelm. Even then, I only get a silent wrong-file
upload if I also created a second root-level folder with a colon (`/c:/`) containing a file at the exact same subpath;
otherwise Farhelm tells me the file wasn't found.

## Decision

Recommendation: drop this without changing code or Farhelm's written rules.

What the user would still run into:

- Pasting or dragging a file from a root-level `/<letter>|/` folder via a file manager that leaves vertical bars
  unescaped fails as file-not-found, or silently uploads the matching file under `/<letter>:/` if that twin path exists.
  This is avoidable by preserving a leading vertical bar when reading local file addresses for both pasting and
  dragging, and small because creating even the first folder directly at `/` requires administrator rights, mounted
  drives normally sit under `/mnt` or `/media` where bars already work, and a wrong-file upload requires a matching
  root-level colon folder too.

Fixing clipboard paste alone was turned down because dragging the same file would remain broken, and fixing both pasting
and dragging requires carrying custom workarounds across several parts of Farhelm's Linux file handling for a root-level
folder name nobody has reported using. Documenting it as a known limitation was turned down because it adds
documentation clutter for a setup real users do not have.

## Why

Ordinary filenames with brackets or vertical bars (like `photo[1].png`, fixed in #6501 on 2026-12-24) and mounted
directories under `/mnt` or `/media` are already unaffected. Only a root-owned `/<letter>|/` directory immediately under
`/` triggers the `url 2.5.8` WHATWG drive-letter rule, and without a matching root-owned `/<letter>:/` file it fails
visibly as file-not-found.

Although `local_file_uri` in `vendor/gpui_platform_linux/src/linux/wayland/clipboard.rs` is already patched (~20–35
lines for a clipboard-only fix) and carries a comment noting this exception, Wayland drag-and-drop, X11 drag-and-drop,
and portal file handling also parse `file://` URIs via `url::Url::parse`. Unifying all of them into a shared custom
pre-parser expands vendored GPUI patches that must be carried through upstream updates, for a theoretical setup.

## Where the members differed

In Round 1, A and C chose Option B (drop), while B chose `other`—preserving the literal vertical bar across both Linux
clipboard paste and drag-and-drop—arguing that someone copying from an unusually named mounted folder expects Farhelm to
transfer only the chosen file.

In Round 2, after verifying that mounted drives live under directories such as `/mnt` or `/media` (already unaffected)
and that consistent coverage requires expanding vendored toolkit patches across multiple input paths, B moved to Option
B (drop) but remained unsure. Because B is unsure, the outcome is tentative even though all three ended on Option B.

The best argument against dropping is that silently uploading the wrong local file to a remote host is a serious class
of error, and the clipboard-only fix (~20–35 lines inside a function Farhelm already patches) is small—which aligns with
the maintainer's 2026-12-24 remark in #6501 about only skipping fixes when rarity and consequence lose to extreme
complexity.

## Members' answers

### A, first answer

#### As the user

I can't come up with a realistic situation. I would need a folder at the very top of my Linux disk named with one letter
and a vertical bar, which takes administrator rights to create. To get the wrong file, I would also need a second folder
named with the same letter and a colon, holding a file with the same path.

#### Decision

Drop it. Pasting files keeps working as it does now.

#### Why

The maintainer did fix ordinary names containing brackets and bars, because people really have files like
`photo[1].png`. That fix covers a bar anywhere else in a path. What's left is one odd folder name in one location.

The usual result is an error saying the file wasn't found, which is an acceptable failure. Uploading the wrong file
needs both folders, and that isn't a setup a reasonable user has.

The change is short, but it adds special handling to a modified copy of someone else's code, which has to be carried
through updates. The comment beside that code already describes this exception, so it needs no further documentation.

#### What the user would still run into

- Pasting from such a folder fails, or uploads the matching file from the colon folder if there is one. This is
  avoidable with a small fix to how the address is read. It is small, because almost nobody has even the first folder,
  let alone both.

#### Doubts

I read the code but didn't try it on a COSMIC desktop.

Option: B Confidence: confident Limits: small

### A, final answer

#### As the user

I still can't come up with a realistic situation. The folder must sit at the very top of my disk and be named with one
letter and a vertical bar, which takes administrator rights. Sending the wrong file also needs a second such folder,
named with a colon, holding a file at the same path.

#### Decision

Drop it. Pasting and dragging files keep working as they do now.

#### Why

Almost nobody has the first folder, and without the second the result is an error saying the file wasn't found. That is
an acceptable failure.

B is right that fixing paste alone would leave dragging the same file broken. That makes the fix less attractive,
because it means changing several places in a modified copy of someone else's code. All of that would serve a name
nobody has reported using.

The maintainer said the reason not to fix such things is rarity and consequence against extreme complexity. This fix
isn't extremely complex, so that remark leans B's way. But it was about names people really have, such as
`photo[1].png`, and those already work.

#### What the user would still run into

- A file from such a folder fails to attach, or the matching file from the colon folder is sent instead. This is
  avoidable by keeping the bar when reading file addresses, for both pasting and dragging. It is small, because it takes
  two folders that hardly anyone would create.

#### Doubts

Sending the wrong file to another machine is a serious kind of mistake, so someone who weighs that above realism could
choose the fix.

#### What changed

Nothing. B's strongest argument is a mounted folder that someone else named. But mounted disks normally appear inside
folders such as `/media` or `/mnt`, where a bar causes no problem. Only a folder directly at the top of the disk is
affected, and mounting one there also takes administrator rights.

Option: B Confidence: confident Limits: small

### B, first answer

#### As the user

I can't readily picture creating `/c|` at the root of my Linux machine. I can picture copying files from a mounted
directory someone else named and expecting Farhelm to attach exactly what I selected.

If the file is missing, I'd want an error. If Farhelm silently sends a different document to a remote machine, I might
never discover the mistake.

#### Decision

Preserve the literal vertical bar in Linux file paths for both clipboard paste and drag and drop. Refuse an address that
cannot be read safely.

#### Why

The folder name is exceptionally unusual, and sending the wrong file requires a matching file under a second unusual
name. The consequence still warrants a straightforward fix. Selecting a file authorizes transferring that file alone.

The pinned URL parser really does replace the bar with a colon in this position. The clipboard implementation even
describes the exception. Drag and drop separately uses the same URL parser, so fixing paste alone leaves the same
surprising result when dragging the very same file.

Use one local-file address reader for both, preserving existing checks against malformed addresses and remote
authorities. Escaping the literal bar before parsing is a narrow correction. The maintainer's earlier decision on
unusual COSMIC filenames supports doing this.

#### What the user would still run into

If the file manager itself has already changed the spelling before giving Farhelm the address, Farhelm cannot recover
the original name. A supplied colon could genuinely be a colon.

#### Doubts

None.

Option: other Confidence: confident Limits: necessary

### B, final answer

#### As the user

I would expect Farhelm to attach exactly the file I selected. Sending another document to a remote machine could be
serious.

On reconsideration, I can't identify an ordinary Linux setup where a folder immediately under `/` has this particular
name. Having a second folder with the colon spelling and a matching file is harder still to explain.

#### Decision

Drop this finding without changing the code or specification.

#### Why

The location matters as much as the spelling. A vertical bar in an ordinary filename or a folder beneath my home
directory doesn't trigger this conversion. Even an unusually named mounted directory would have to be mounted directly
at the filesystem root under that precise name.

The earlier COSMIC fix covered familiar filenames containing brackets and other characters. This remaining exception has
much narrower practical consequences.

The clipboard already carries a vendor patch, but correcting this consistently would introduce special URL handling
across multiple file-selection paths. I don't see sufficient benefit to justify maintaining that behavior.

#### What the user would still run into

A file at the affected path can fail to upload or, if the corresponding colon path exists, another file can be uploaded
instead. Both are avoidable by preserving the literal bar before URL parsing across the affected paths.

The wrong-file outcome is serious, but even the first prerequisite is outside any ordinary setup I can identify.

#### Doubts

The small size of the clipboard correction and the potential disclosure of another file make fixing it defensible.

#### What changed

A and C persuaded me that my mounted-directory example didn't account adequately for the root-level requirement. I had
also understated the maintenance cost of treating equivalent file-selection paths consistently.

Option: B Confidence: unsure Limits: small

### C, first answer

#### As the user

On Linux Wayland, I would have to use administrator privileges to create a folder right at the root of my filesystem
named a single letter followed by a vertical bar—such as `/c|/`—copy a file from it in a file manager that leaves `|`
unescaped, and paste it into Farhelm. Even then, I only get a silent wrong-file upload if I also created a matching
root-level `/c:/` folder with a file at the exact same relative path; otherwise Farhelm already tells me the file was
not found. I cannot come up with a realistic situation where a real user has both `/c|/` and `/c:/` at Linux filesystem
root.

#### Decision

Drop this without changing code or the specification.

#### Why

No reasonable Linux user creates `/<letter>|/` at `/`—let alone a twin `/<letter>:/` containing the same subpath—so the
silent wrong-file scenario is effectively theoretical. While `local_file_uri` in
`vendor/gpui_platform_linux/src/linux/wayland/clipboard.rs` is already patched and the fix is ~20–35 lines, adding
custom pre-URL-parser URI string rewriting into a vendored GPUI patch adds ongoing maintenance and parsing edge-case
risk for a quirk of the upstream `url` crate's WHATWG rules—and still leaves Wayland drag-and-drop, X11 drag-and-drop,
and the Linux file portal using the same `Url::parse` path. Dropping fits Principles 8 and 11 (don't build defenses for
contrived setups unless real users hit them).

#### What the user would still run into

- Pasting from a root-level `/<letter>|/` path via a file manager that leaves `|` unescaped translates the leading `|`
  to `:` (failing with file-not-found, or uploading `/<letter>:/...` if that twin path exists). Avoidable by escaping
  leading pipes before URL parsing in Linux clipboard and drag-and-drop paths (~20–35 lines for clipboard alone), but no
  typical user would plausibly create such root-level folders.

#### Doubts

Because the clipboard fix is small (~20–35 lines) in a function Farhelm already maintains and technically touches a
wrong-file upload, someone weighing security hygiene more strictly than scenario realism could choose Option A.

Option: B Confidence: confident Limits: small

### C, final answer

#### As the user

On Linux Wayland, I would have to use administrator privileges to create a folder directly at the root of my filesystem
named a single letter followed by a vertical bar—such as `/c|/`—copy a file from it in a file manager that leaves `|`
unescaped, and paste it into Farhelm. Even then, I only get a silent wrong-file upload if I also created a matching
root-level `/c:/` folder containing a file at the exact same subpath; otherwise Farhelm already reports that the file
was not found. Ordinary mounted drives under `/mnt` or `/media` are unaffected. I cannot construct a realistic situation
where a user has both `/c|/` and `/c:/` at Linux root.

#### Decision

Drop this without changing code or the specification.

#### Why

No reasonable Linux setup has `/<letter>|/` at filesystem root, let alone a matching `/<letter>:/` with the same
subpath. Fixing clipboard paste alone (`vendor/gpui_platform_linux/src/linux/wayland/clipboard.rs`) leaves Wayland
drag-and-drop, X11 drag-and-drop, and portal file picking using `url::Url::parse` unchanged; unifying all of them as
Member B proposes expands our custom vendored GPUI patches across multiple files to carry through every upstream
upgrade, all for a theoretical root-level naming collision. Under Principles 8 and 11, this is not worth extra vendored
patch maintenance unless a real user ever hits it.

#### What the user would still run into

- Pasting or dropping a file from a root-level `/<letter>|/` folder via an app that leaves `|` unescaped translates the
  leading `|` to `:` (failing visibly unless a twin `/<letter>:/` file also exists). Avoidable by escaping leading pipes
  in a shared Linux URI parser across vendored clipboard and drag-and-drop code, but no typical user will ever have such
  root-level folders.

#### Doubts

Because the clipboard-only fix is small (~20–35 lines) in a function Farhelm already maintains, someone prioritizing
strict path fidelity over scenario realism could choose Option A.

#### What changed

Held Option B. Member B's strongest point is that a user could copy files from a mounted directory someone else named
and expect exact transfer, and that paste and drag-and-drop should share one fix. That did not change my mind because
mounted directories on Linux live under paths like `/mnt/...` or `/media/...`, where `|` already works after
`#6501`—only a root-owned `/<letter>|/` directly at `/` triggers the parser's drive-letter rule, and a silent wrong
upload requires a second root-owned `/<letter>:/` twin as well. Expanding vendored GPUI patches across clipboard and
drag-and-drop for that is not justified.

Option: B Confidence: confident Limits: small
