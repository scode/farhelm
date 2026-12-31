# Managed checkouts

Type `gh:owner/repo` in the launch composer's search field and select the repository to launch an agent in a new clone
on the selected host. Choose the agent independently: structured harnesses and raw commands both work. Ordinary folder
launches still work without any checkout configuration.

## Configure the destination

Set **Default checkout folder** under Settings → Checkouts and save it, or run this on the machine running the helm,
against its existing state:

```sh
farhelm helm checkout-config set-root '~/work'
farhelm helm checkout-config show
```

Quote `~` so the command stores it literally. The target supervisor expands it using its own home directory; the helm
does not expand it or create the root. Farhelm creates a missing root and its parents on the target host at the first
checkout. There is no default root. If the helm uses a custom state directory, pass `--state-dir /path/to/state` to each
configuration command.

Each host's settings has a **Checkouts** section with its own **Checkout folder**. Leave it empty to use the default
shown as a placeholder; saving an empty field or choosing **Use default** clears its override. This works while the host
is disconnected or suspended: saving checks the path's shape, and the host checks the directory at launch. Changing
either setting affects new checkouts, not existing ones. The default is read at launch, not copied when you add a host.

The command above sets the default. Add `--host <id>` to configure a registered host's override from the command line.
If the number isn't registered, the command changes nothing and lists every host's number and name. The root and hook
inherit independently. `clear-root --host <id>` removes that override and restores the global root; `clear-root` without
a host removes the global setting. `show --host <id>` shows the selected host's stored and effective values.

An optional post-clone shell command runs inside each new checkout, on its host, after cloning and before the agent. Set
the all-hosts **post-clone command** in Settings and save it, or use the command line. For example, if `jj` is installed
on the target:

```sh
farhelm helm checkout-config set-post-clone 'jj git init --colocate'
```

Emptying the Settings field and saving removes the all-hosts command, as does `clear-post-clone`. Opening Settings
changes nothing, including an explicitly disabled command that displays as an empty field. Changes affect future
checkouts only; an already accepted checkout and its retries keep their command. Per-host overrides are command-line
only. With `--host <id>`, `clear-post-clone` restores inheritance instead. To disable an inherited hook for one host,
set that host's post-clone command to the empty string (`''`). Configuring the hook authorizes that shell command to run
for future managed checkouts; cloning itself is built in and does not require a hook.

## Launch and reuse

Select a host, choose an agent, then select `gh:owner/repo`. Farhelm shows the exact destination before enabling Launch.
Previewing or cancelling creates nothing. With no name, `owner/bar` gets the lowest free `bar-N`; with the name `fix`,
it gets `bar-fix`. A name already starting with `bar-` keeps that prefix once. Renaming the session later does not move
its directory. An explicit name that is already occupied refuses to launch; Farhelm does not reuse it.

Clone progress, Git credential prompts and the configured hook appear in the session terminal. Git uses the target
user's ordinary configuration, including any HTTPS-to-SSH `insteadOf` rewrite. It signs in with the GitHub token chosen
for the host in Farhelm, or with the target user's own credentials when none is chosen. A clone or hook failure stops
before the agent and leaves the partial checkout available for inspection. Restart after successful preparation reuses
the checkout without repeating clone or hook. Interrupted or uncertain preparation refuses automatic repetition.

Suggestions come from repositories you recently launched as managed checkouts, on any host. Launches an agent requested
don't add any. Farhelm doesn't scan host folders or query GitHub for suggestions. You can enter any other repository
directly as `owner/repo`, not as a URL or with an `@branch` suffix. Reusing a saved repository setup creates another
managed checkout. Clone of a session in a managed checkout starts another checkout of that repository, even from a
subdirectory. Replace reuses the source session's actual directory; explicitly select a repository to request a managed
checkout instead.

Selecting a folder result or editing the ordinary folder field leaves managed-checkout mode while preserving the agent
choice. Unlabelled folder search still works; `folder:` restricts it to folders.

If a launch reply is lost, leave the request unchanged and click Launch again to recover its outcome. Farhelm keeps the
original request even if configuration changes meanwhile. When the server proves that request cannot allocate a
checkout, the composer refreshes its preview; launching that new destination requires another explicit click. A
connection error or ordinary conflict alone does not authorize a second checkout.

## Repository caches

Repeated managed checkouts of the same repository are faster because each host keeps a cache of its Git objects. When no
usable prepared checkout is available, Git fetches new branches, tags and objects into that cache in the session
terminal, then makes an independent clone with the ordinary GitHub origin. For both commands Git signs in with the
GitHub token chosen for the host in Farhelm, without asking. On a host with no chosen token it uses the host's own
credentials, and a private repository without a credential helper can ask for them twice. A cache error stops the clone
stage and names the cache path, rather than falling back to downloading the whole repository again.

Git commands that a launch waits on disable automatic cleanup. After the clone stage ends, Farhelm consolidates
accumulated cache packs in the background, whether prepared checkouts are enabled or not. When no spare needs building,
that step runs:

```text
git -c gc.autoDetach=false -c maintenance.autoDetach=false -c gc.autoPackLimit=10 --git-dir <cache> gc --auto
```

When a spare does need building, its background cache refresh performs the same consolidation instead of running it
twice. This work stays under the cache lock and uses your login shell without credential prompts. A later launch of the
same repository can still wait for that lock while background cleanup finishes.

The cache is in `<supervisor-state-dir>/repo-cache/<owner>/`, outside the working-copy root. Each rebuild gets a
`<name>.git:gen-<uuid>` directory, and the `<name>.git:current` file names the generation in use. It takes roughly the
disk space of one extra repository copy per host. When the supervisor starts, it removes caches unused for more than 30
days. You can remove the selected cache directory by hand. Existing checkouts stay independent, and the next fresh
checkout downloads the cache again. Avoid removing it while a checkout is being prepared, since that preparation can
fail. Leave the sibling `.lock` files in place so simultaneous checkouts continue to take turns on the same lock.

## Prepared checkouts

The **keep a checkout ready for faster launches** switch under Settings → checkouts is on by default. Farhelm prepares
one extra independent clone per repository and host in `<checkout folder>/.farhelm-spares/<owner>/<name>`. The next
launch updates it visibly from GitHub, moves its contents into the new checkout and fast-forwards in that final
directory. It keeps the allocated directory's identity. The configured post-clone command and agent run only at launch.

Preparing the spare uses your login shell and ordinary Git configuration, without a terminal or credential prompts, at
low CPU priority with a deadline of about ten minutes. If it fails, the next launch can clone normally. A failed
launch-time update instead stops the clone stage visibly, without another clone and credential prompt. A missing or
structurally unusable spare, or one with changed or untracked files (ignored ones aside) that the update would
overwrite, falls back before moving content; a failure after moving content keeps the partial checkout and refuses
automatic repetition.

This uses one extra checkout's disk space per repository and host, in addition to the cache. It is a clone made earlier:
unchanged files keep older modification times, its reflog shows the clone and update, `FETCH_HEAD` and `ORIG_HEAD`
exist, and objects from deleted branches can remain until Git cleans them up. Git hooks and checkout filters run while
the spare is prepared in another directory, then only for the update in the final directory, using `post-merge` rather
than `post-checkout`. The check for files that the update would overwrite can also run a clean filter, before the move.
Git 2.48 and later notices a renamed default branch and clones normally; older capable Git may keep the original default
branch until the next spare. A deleted branch falls back on every version.

Changing the switch affects future creates; accepted requests keep their choice. With the switch off, a repository's
spare is discarded at its next create on that host, or with its cache after 30 days unused. Configuring another checkout
folder discards the old spare when that repository is next created there. Leave `.farhelm-spares` to Farhelm; uninstall
retains it inside your checkout folders. The
[website guide](https://farhelm.io/docs/using/start-a-session/#prepared-checkouts) has the user-facing explanation.

## What deletion does

A checkout stays in place while any retained session uses it or one of its subdirectories. Stopped, exited, and errored
sessions all count. Deleting the final session moves the entire checkout into `.farhelm-trash` under its original root,
with a timestamped name. This includes untracked files and Git metadata; it frees no disk space. The trash button beside
New opens these archives grouped by host, newest first, with their repository, archive time, disk usage and on-disk
directory. Copy anything you want to recover out of that directory before cleanup. Size totals are partial when a
directory cannot be measured; an unreachable host cannot be checked or emptied.

Existing trash moves into this hidden directory automatically when Farhelm next uses it. A session started inside an old
trash directory keeps its old working-directory path, so restarting it can fail after the move; it still prevents
Farhelm from permanently deleting that checkout.

Delete all on a host, or across reachable hosts, asks once before removing the selected archived checkouts permanently.
Uncommitted or unpushed work in them is lost. Farhelm verifies its recorded ownership again before deleting: unrelated
archive neighbours and replaced directories stay untouched, and an archive containing a retained session's working
directory is refused. Missing or replaced entries can be forgotten from the trash with a visible explanation. Cleanup
failures are shown per checkout, including a failure after some contents have already been removed. There is no restore
action, and nothing empties the trash automatically.

An ordinary session that borrows a managed checkout can be its final reference, so deleting that borrower can cause the
move. Same-directory replacement keeps a reference throughout. Moving a replacement elsewhere releases the old checkout
only when no other session retains it. Directories that Farhelm never allocated remain unmanaged and are not moved.

A failed archive move never blocks Delete. The session is removed, Farhelm stops managing the checkout, and a visible
notice names the directory left behind and the reason. Farhelm does not overwrite a foreign directory, copy across
filesystems, or recursively remove checkout contents as a fallback.

A rare interruption can occur after Farhelm creates the directory but before it records the directory's identity.
Recovery leaves an error session because the pathname alone cannot prove ownership. Deleting that session removes its
unresolved metadata and logs the preserved path, but leaves the unknown directory untouched for manual inspection.
