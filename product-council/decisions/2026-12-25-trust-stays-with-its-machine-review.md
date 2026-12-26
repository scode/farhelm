# Follow-ups after keeping host trust tied to its machine

- Outcome: tentative
- Reserved: no
- Asked by: landed-plan review of trust-stays-with-its-machine
- Commit: a037856b0a330c935b6144b3f9923afa0ddf9cc5
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: not reviewed

## The question

Recent changes tightened how Farhelm keeps trust tied to a specific machine: replacing a session safely using "Replace
as guarded instead" no longer saves the old session's custom launch wrapper command, permission mode, or recent launch
setup as defaults for future launches; accepting a new machine for a host (Adopt) now disables container templates
(saved launch shortcuts using a container recipe—the saved container setup and credentials) pointing at that host and
clears its recent container setups; short Tailscale host names match only Tailscale's assigned names instead of
self-reported hostnames; and removing a host or withdrawing a saved permission (such as turning off folder trust) is
saved durably so it survives a power failure. Seven follow-up questions came out of reviewing what landed:

1. **Suggested folders after "Replace as guarded instead":** Replacing a session restarts it with the old session's
   settings; choosing "Replace as guarded instead" drops the old session's wrapper command and broad permissions so it
   starts safely, and no longer remembers that copied session's wrapper command, permission mode, or recent launch setup
   as defaults. However, it still adds the copied session's working folder to that host's eight-slot suggested-folders
   dropdown, matching plain Replace—raising the question of whether copied folders should stay out of suggestions to
   avoid remembering anything from a copied session or crowding folders you picked yourself. Should Farhelm leave folder
   suggestions as they are, stop "Replace as guarded instead" from adding copied folders to suggestions, or stop both
   plain Replace and "Replace as guarded instead" from adding copied folders to suggestions?
2. **Adopt warning wording for disabled container templates:** When a host running Farhelm has its installation identity
   change and you accept the new machine (Adopt), Farhelm now disables container templates pointing at that host and
   clears its recent container setups. However, neither the Adopt menu help text nor the host-mismatch notice mentions
   this—both list only resetting permissions, clearing saved credentials, and clearing outbound tunnels—so you do not
   find out until a template later refuses to start. Should Farhelm leave the wording as it is, add disabled container
   templates (and cleared recent container setups) to the Adopt warning wording in both places for hosts that can run
   containers, or show that line dynamically only when that host currently has container templates attached?
3. **Template list showing "on host 0" for an unavailable container host:** When a container template's host is disabled
   after accepting a new machine (or after importing a settings file whose template points to a host that is unavailable
   on this computer), the template editor labels its destination as "Unavailable host" and applying it says the
   destination is unavailable. In the template list (and quick launch picker), however, the template reads "on host 0",
   exposing an internal placeholder number instead of plain words (and working container templates in the list likewise
   show internal host numbers such as "on host 3" instead of host names). Should Farhelm leave the template list as it
   is, or update the container-destination wording so unavailable hosts read plainly as "on an unavailable host" and
   working container hosts show their real names?
4. **Open template editor, recent Undo, or waiting launch form re-attaching a container template after Adopt:** If a
   container template were still open in the editor when you accept a new machine for its host, or if you clicked Undo
   on a recently deleted template within roughly ten seconds after accepting the new machine, saving or restoring it
   could re-attach it to that host; similarly, a failed container launch form left waiting on screen still names that
   host after you accept the new machine. Should Farhelm leave this as it is, close or clear matching editors and recent
   Undo entries on Adopt, or bind container templates, edits, Undo, and waiting launch forms to the host's recorded
   Farhelm installation identity so they cannot target the replacement machine?
5. **Short Tailscale host names excluding machines shared from another tailnet:** Short Tailscale host names now match
   only the name Tailscale assigns rather than a machine's self-reported hostname. However, Tailscale also assigns names
   to machines shared into your tailnet from someone else's tailnet. If a shared machine has the same short name as one
   of yours, your short name stops connecting as ambiguous while both exist; if your own machine later leaves your
   tailnet, that short name resolves to the shared machine and—because Farhelm trusts the SSH host keys Tailscale
   supplies for the matched machine (skipping the unknown-host warning)—can connect to it and send it a password you
   type. Should Farhelm leave short Tailscale name matching as it is, restrict short Tailscale names to machines in your
   own tailnet (requiring the full Tailscale name or IP for shared machines), or keep resolving shared machines by short
   name only after an explicit opt-in or confirmation?
6. **Importing settings with an unidentified container host:** Accepting a new machine for a container host disables its
   container templates so they cannot start containers on an unverified machine with saved container credentials. When
   you import a settings file onto another computer, a container host can lack a recorded Farhelm installation identity
   in two different ways: either it never had one (such as a plain Linux container host running over SSH without Farhelm
   installed, or a host never connected before export), or its recorded identity matched this computer so import kept
   the remote host entry in the list while stripping its recorded identity, permissions, saved credentials, and tunnels.
   Today, import leaves container templates enabled in both cases: on the stripped entry that matched this computer,
   Farhelm refuses container launches through it as a duplicate if the address still points here, and lets templates
   launch containers without asking if that address later points to a different machine. Should Farhelm leave settings
   import as it is, disable container templates for every imported host with no recorded identity, hold all permissions,
   credentials, tunnels, and container templates inactive for every unidentified imported host until confirmed, or act
   only when import strips a container host's identity because it matched this computer?
7. **Anything else needed now that these changes have landed:** Considering everything that landed, does anything else
   need a fix or follow-up beyond questions 1–6?

## As the user

1. I replace a session using "Replace as guarded instead" so it starts safely without trusting the old session's wrapper
   command or broad permissions, and I keep working in that folder on that host. Later, when I start a new session on
   that same host, that folder appears among the eight suggested folders in the dropdown (which already includes folders
   from sessions started automatically by agents on that host). Picking a suggestion only fills in the folder box
   (showing the full path) without launching anything or affecting any other host. Even if replacing several sessions
   pushes older folders out of the first eight, typing part of a path still searches older folders.
2. I reinstall or replace a host I run containers on. Farhelm flags that the machine changed and offers Adopt, listing
   what accepting the new machine resets: permissions, saved credentials, and outbound tunnels. I read that as the
   complete list, click Adopt, deal with credentials and tunnels, and only discover later when a container template
   refuses to start that my container templates were disabled without warning.
3. After accepting a new machine or importing a settings file with an unavailable container host, I open Templates and
   see "New web container on host 0". I have no host named "host 0"; it looks like a leaked internal number or a broken
   import, and I have to open the editor to realize the template is disabled because its host is unavailable. Working
   container templates in the list also show numbers like "on host 3" instead of the host's name.
4. In ordinary desktop use, the Templates window covers the app and blocks the Hosts list until I close it, closing it
   cancels the ten-second Undo bar, and opening a second desktop window closes the first window's dialogs—so I cannot
   open a host's menu to accept a new machine while editing or undoing a template. What can happen is a failed container
   launch form sitting open while I respond to a host-mismatch notice and accept a replacement machine for that host;
   when I return to the form, it shows the container recipe and the familiar host name, and I press Launch myself.
5. I reach my own machine using its short Tailscale name `dev`. A colleague shares their machine, also named `dev`, from
   their tailnet into mine. While both exist, my own shortcut breaks as ambiguous; if I retire my `dev`, Farhelm
   silently connects to my colleague's machine and sends it the password I type. Tailscale's own short names never cross
   into another tailnet, so I expect Farhelm's short names to stay inside my own tailnet too, and to tell me to use the
   full name or IP if a short name matches only a shared machine.
6. I move my settings from my desktop to my laptop. My desktop had my laptop listed as a remote container host, so
   importing onto my laptop recognizes that entry as this computer and keeps it in the host list without its recorded
   identity, permissions, saved credentials, or tunnels—yet leaves container templates attached to that stripped remote
   entry. Meanwhile, I also have a plain Linux container host without Farhelm installed (which never had a Farhelm
   installation identity); if moving my settings disabled all its templates, I would think import was broken and have to
   re-pick the same host on every template.
7. Two user-facing gaps and one developer-only mismatch stand out beyond questions 1–6. First, I have a Linux container
   host over SSH without Farhelm installed; even though it has no Farhelm installation identity (and never offers
   Adopt), Farhelm still tracks which underlying Linux machine and user account own container storage on that host.
   While containers or images remain there, Farhelm blocks a mismatch; when no containers or images remain, Farhelm
   still notices a different machine or account at that address, yet silently accepts it without disabling saved
   container templates or clearing recent container setups. Second, after upgrading, a Tailscale host that was
   originally added under its self-reported name rather than Tailscale's assigned name (for example `dev` when Tailscale
   assigned `dev-1` after a reinstall) stops connecting with a message telling me to enter its Tailscale assigned name
   or IP, leaving me to look up what Tailscale now calls it. Third, nothing a user sees directly changes here, but a
   written rule for Farhelm's developers still says any host-list change may be lost in a power failure, contradicting
   the actual durable saving of host removals and withdrawn permissions.

## Decision

1. **Suggested folders after "Replace as guarded instead" — confident:** Leave folder suggestions as they are for
   "Replace as guarded instead", keeping it consistent with plain Replace. Stopping only "Replace as guarded instead"
   was turned down because splitting the two Replace actions on folder history would confuse users. Stopping both
   Replace actions was turned down because sessions started automatically by agents on that host already add their
   folders to the same list when created, so changing Replace alone would not limit the dropdown to folders you
   explicitly picked, while hiding folders you are actively working in.
   - _Limits:_ A folder from a copied session (or an agent-started session) can still take one of the eight visible
     slots in that host's suggested-folders dropdown (avoidable by skipping folder history on copied sessions—and on
     agent-started sessions too; small because picking a suggestion only fills in the path field on that same host
     without launching anything, and typing still searches older folders).
2. **Adopt warning wording for disabled container templates — confident:** Fix this in a small follow-up by updating the
   Adopt warning wording in both the Adopt menu help text and host-mismatch notices to say that accepting a new machine
   also disables any container templates using that host and clears its recent container setups, shown for hosts that
   can run containers (SSH hosts and this computer—if its local Farhelm installation identity ever changes—not sandboxes
   or containers). (One council member also notes separate open findings that accepting a new machine breaks
   non-container launch templates for that host—which still remember the old installation—and removes the old
   installation's sessions from the session list, suggesting covering those in the same warning.) Checking dynamically
   whether that host currently has container templates was turned down because inspecting templates before showing the
   warning adds extra work for little gain when saved credentials and outbound tunnels are already listed
   unconditionally, and wording like "any container templates" stays accurate when none exist.
   - _Limits:_ Hosts that can run containers but currently have no container templates still mention disabling any
     container templates when Adopting (avoidable by checking whether any templates exist; small because Adopt is
     infrequent, the wording says "any", and credentials and tunnels are already unconditional). The warning does not
     name the individual affected templates (avoidable by looking them up; small because a disabled template refuses
     before starting anything and re-picking the host is quick).
3. **Template list showing "on host 0" for an unavailable container host — confident:** Fix this in a small follow-up so
   that everywhere a container template's destination phrase is shown—the template list, quick launch picker, and
   new-session launcher—an unavailable host reads plainly as "on an unavailable host" (matching the template editor's
   "Unavailable host" label), and have the template list display each working container host's actual name (as the
   launcher already does, such as "on buildbox") while templates whose host was removed also read "on an unavailable
   host" instead of internal host numbers.
   - _Limits:_ The list label does not show which machine the template used before it was disabled, because Farhelm
     discards that association when disabling it (avoidable by storing a separate display name for reference across
     export and import; small because the template's own name and container recipe identify it and the editor lets you
     choose a replacement host).
4. **Open template editor, recent Undo, or waiting launch form re-attaching a container template after Adopt —
   tentative:** Recommendation (two of three council members): leave the open template editor, ten-second Undo bar, and
   waiting launch forms as they are. Closing editors or clearing recent Undo entries on Adopt was turned down because
   ordinary single-window desktop use cannot reach Adopt while the Templates window is open, and closing editors or
   clearing Undo risks losing user work. Binding all saved container templates to a host's recorded Farhelm installation
   identity was turned down as disproportionate work across templates, editing, and launching that also does not fit
   container hosts without Farhelm installed, which have no Farhelm installation identity. A waiting launch form shows
   the container recipe and host name on screen and waits for you to press Launch after you already accepted that host.
   One council member (unsure) recommends a narrower check instead: keeping edits, Undo, and waiting launch forms intact
   without changing how saved templates are stored, while checking the expected Farhelm installation identity on any
   outstanding choice that can survive Adopt (in-flight edits, Undo, or especially a failed container launch form) and
   requiring you to pick the container host again if the machine behind it changed.
   - _Limits:_ A waiting container launch form—or a template saved or undone if a second connected client (such as a
     command-line tool) runs Adopt at the exact moment an edit or Undo is being saved—can still launch on or re-attach
     to the newly accepted host without making you pick the host again (avoidable by checking the expected Farhelm
     installation identity on outstanding edits, Undo items, and waiting launch forms; small according to the majority
     because ordinary use cannot trigger the editor/Undo overlap and a waiting launch form displays the host name before
     Launch, while the dissenting member argues that an unchanged host name on a waiting form does not warn you that the
     underlying machine changed).
5. **Short Tailscale host names excluding machines shared from another tailnet — confident:** Plan a follow-up so short
   Tailscale host names resolve only to machines belonging to your own tailnet, requiring the full Tailscale name or
   Tailscale IP to reach a machine shared from another tailnet, and explaining that requirement (showing the full name
   to enter where available) when a short name matches only a shared machine. Keeping short names for shared machines
   behind an opt-in or confirmation prompt was turned down because typing the full Tailscale name already expresses
   which network you mean without adding another prompt or remembered choice, while eliminating short-name collisions.
   - _Limits:_ Anyone who previously saved a shared machine under its short Tailscale name will need to edit that host's
     address once to its full Tailscale name or IP (necessary because a short name cannot safely distinguish another
     tailnet's machine from your own; the refusal explains what to enter). On Tailscale networks (including self-hosted
     ones) where assigned machine names do not distinguish your own machines from shared ones by network domain, Farhelm
     may have to ask for an unambiguous address when it cannot tell which network a machine belongs to (necessary when
     the network does not separate shared machines).
6. **Importing settings with an unidentified container host — tentative:** Unanimous agreement on scope (all three
   council members): leave container templates enabled for imported hosts that never had a recorded Farhelm installation
   identity (such as container hosts without Farhelm installed, or hosts never connected before export), and act
   **only** when import strips a container host's recorded identity because that entry matched this computer. Disabling
   templates or holding all host trust inactive for every unidentified imported host was turned down because container
   hosts without Farhelm never have a Farhelm installation identity and already require checking SSH host keys and
   verifying container support on the new computer. Split recommendation on what to do for templates targeting that
   stripped entry: two of three members (one confident, one unsure) recommend a small follow-up to **disable** container
   templates whose host identity was stripped because it matched this computer (matching how import already strips that
   entry's permissions, saved credentials, and tunnels); the third member (confident) recommends **pointing those
   templates to this computer** instead—since it is the same machine they already ran on—with disabling them as a
   fallback if repointing proves awkward.
   - _Limits:_ An imported container host that never had a recorded installation identity before export keeps its
     container templates enabled and can run on whichever machine answers at that address once SSH host-key and
     container checks accept it (avoidable by disabling templates or requiring review for all unidentified imported
     hosts; small because hosts without Farhelm already work this way everywhere in Farhelm and require fresh SSH and
     container checks on the new computer). Under the minority repointing option, templates pointed to this computer
     still cannot start locally if this computer cannot run containers (for example, a Mac), because containers require
     a Linux host (necessary).
7. **Anything else needed now that these changes have landed — tentative:** Three follow-up items were weighed, with
   unanimous agreement on one and 2–1 splits on the other two (and one council member unsure overall):
   - **Correct the contradictory written durability rule — unanimous recommendation (3–0):** Make a one-sentence
     correction to the written rule for developers so it reflects that removing a host and withdrawing a permission are
     saved durably to survive a power failure. No user sees this directly, and it keeps future changes from accidentally
     weakening that safeguard.
   - **Protect container templates on container hosts without Farhelm installed — split recommendation (2–1):** Two
     members (one confident, one unsure) recommend a small follow-up so that when Farhelm detects a different Linux
     machine or user account behind a container host without Farhelm installed (when no containers or images remain
     there), it disables that host's container templates and clears its recent container setups, matching Adopt. The
     third member (confident) recommends leaving container hosts without Farhelm as they are because the setup is
     unusual, the user normally replaced the machine themselves, and ordinary SSH already warns on a changed host key
     (noting the gap is somewhat stronger for Tailscale hosts, where Tailscale supplies the SSH host keys automatically
     instead of warning you about a changed key).
   - **Suggest candidate replacement names in unmatched Tailscale host refusals — split recommendation (2–1):** Two
     members (one confident, one unsure) recommend adding careful replacement-name guidance alongside the question 5
     follow-up—explaining where to find Tailscale's assigned name or IP and surfacing candidate machines that report the
     old name, without ever connecting automatically—so users whose Tailscale hosts stop connecting after an update can
     quickly find the new name. The third member (confident) opposes suggesting candidate names based on what a machine
     claims to be called, because a hostile machine on the tailnet could claim a familiar name to lure users through
     Farhelm's own error message.
   - _Limits:_ If container hosts without Farhelm are not covered, replacing such a machine at the same address when no
     containers or images remain leaves its container templates enabled (avoidable by disabling templates when Farhelm
     observes a different machine or account there; two members consider it worth fixing, one considers it small). Even
     with that fix, if Farhelm has no prior record of which machine and account owned container storage (or if you
     manually edit the address of an unused container host without Farhelm, clearing that prior record), Farhelm cannot
     detect a machine change without a one-time review or retaining the old record (necessary when no record exists;
     avoidable and small on a manual address edit since that is your own action). For unmatched Tailscale names,
     omitting candidate hints means looking up the assigned name in Tailscale yourself (avoidable, small, and avoids a
     spoofing lure), while showing candidates still cannot prove which machine you meant and must ask you to verify
     (necessary because self-reported names are unverified). Two minor leftover edges need no follow-up: a container
     launch finishing from another connected client at the exact moment you Adopt its host can still put that host back
     in recent container setups (avoidable; small, starts no template), and if an entire Tailscale network changes its
     domain name, a connection error for a container host that has not yet run containers can include a harmless "If…"
     suggestion to update the address to its existing short name (small).

## Why

1. A copied wrapper command or permission mode was dangerous because it became a global default executing automatically
   across hosts (`R-0S4WZ` scopes remembered defaults to permission mode, wrapper, and recent setups). A folder
   suggestion in `folder_history` is scoped to that single host installation and only fills an autocomplete field
   showing the full path without launching anything. In `crates/farhelm-helm/src/sessions.rs`, `record_created_history`
   / `upsert_folder_history` already records folders from agent-started sessions at creation time regardless of
   `explicit_selection`, so Option C would not keep agent-chosen temporary folders out of the eight-item dropdown while
   dropping folders the user actively replaced sessions in (and typing already searches beyond the top eight). Option B
   would split "Replace as guarded instead" from plain Replace arbitrarily.
2. Listing what Adopt resets while omitting disabled container templates misleads users and conflicts with the
   2026-12-24 ruling on incomplete app wording (`product-council/decisions/2026-12-24-messages-tell-the-truth.md`). Both
   the Adopt menu help (`hosts/menu.rs`) and host-mismatch notices (`hosts/remedies.rs`) already share
   `adopting_resets(HostKind)` in `crates/gui/farhelm-gui/src/hosts/identity/phase.rs`. Extending it via
   `HostKind::holds_containers()` (covering SSH hosts and this computer, not sandboxes or containers) is tiny and
   consistent with credentials and tunnels already being listed unconditionally; Option C's dynamic template check adds
   store plumbing and stale-tooltip risk for little gain and would still miss hosts with recent container setups but no
   saved templates. Member A also noted queued review items (`adopt-breaks-templates-and-recents.md` and
   `adopt-drops-sessions-without-asking.md`) covering ordinary templates and dropped sessions.
3. Showing `"New <recipe> container on host 0"` leaks the internal `Place::PodmanHost(HostId(0))` sentinel directly into
   the UI, contradicting `templates/editor/rows.rs` (`"Unavailable host"`) and the changelog draft. `target_label` and
   `target_sentence` in `crates/gui/farhelm-gui/src/environment_ui.rs` are shared across the template list, quick
   switcher, and launcher, so formatting `HostId(0)` (and missing host lookups) as `"an unavailable host"` fixes every
   caller at once. Passing the current host list into `templates::summary::parts` (both callers, `templates/rows.rs` and
   `templates/dialog.rs`, already read the same store snapshot) is cheap and also resolves
   `container-template-summary-shows-host-number.md` so live container hosts display their names instead of
   `"on host <id>"`.
4. All three members verified from the code that `TemplatesDialog` is modal (`dismiss_on_outside_press: false`), closing
   it cancels the ~10 s Undo bar, and opening a second window closes the first window's dialogs—so ordinary desktop use
   cannot hit the template-editor or Undo sequence described in the brief. Members A and C judged that a waiting failed
   container launch form is an interactive confirmation showing the recipe and host name after the user explicitly
   Adopted that host (and Adopt already clears the prior Podman check under `R-25TBR`), making Option C's protocol,
   store, Undo, and launcher changes—which still cannot cover container hosts without Farhelm (`host_identity` is
   absent)—disproportionate. Member B narrowed their proposal in round 2 to carrying the expected installation identity
   only on outstanding choices that can survive Adopt without changing stored templates, arguing an unchanged host name
   on a waiting form does not communicate that the machine underneath changed.
5. Tailscale's own MagicDNS scopes short names to the local tailnet because another tailnet's administrator controls
   their shared machine's name. Letting a shared peer collide with or hijack a short name—and receive a typed SSH
   password when your own machine leaves—breaks that trust boundary. Filtering short-name candidates in
   `Status::resolve` (`crates/farhelm-helm/src/ssh/tailscale.rs`, `CONTRACT/hosts-connection.md`, `R-8NGCK`) to peers
   sharing the local tailnet's DNS suffix (`CurrentTailnet.MagicDNSSuffix` or `Self.DNSName`'s suffix, verifying
   shared-node fields on control servers without MagicDNS before implementing) is small and clean. Option C adds
   confirmation UI and remembered state for a cross-tailnet shortcut Tailscale itself does not offer while leaving
   collisions open.
6. `apply_contents` in `crates/farhelm-helm/src/store/config_bundle.rs` already strips `host_identity`, permissions,
   saved credentials, and tunnels when `host.collides_with(Some(&local_identity))` is true (`R-YQD2C`), precisely
   because without its identity that row accepts whichever machine answers first. Leaving container templates pointing
   at that stripped row was an oversight—broken as a Duplicate entry if the address still points to this computer, and
   unsafe if the address moved—and fixing it around `host_map` / `imported_template` is only a few lines. Options B and
   C overreach by penalizing legitimate Podman-only container hosts without Farhelm, which never have a `host_identity`,
   stay enabled under `R-43XN2`, and already require SSH host-key verification and a fresh Podman check on the new
   machine. Between the two colliding-entry fixes, Members B and C favored disabling those templates (parking them on
   unavailable host, matching `R-YQD2C`'s existing strip), while Member A favored repointing them to this computer
   (matching ordinary templates that follow `host_identity`, and flagging `import-lists-this-machine-twice.md`) with
   disabling as a fallback.
7. Three distinct points emerged from the code review:
   - **`R-10W5P` vs `R-7D4YH`:** `R-10W5P` still says host-list changes may be lost in a power failure while `R-7D4YH`
     and the code save host removals and withdrawn permissions durably. Following the
     `2026-12-24-wrong-written-rules.md` precedent, all three agreed a one-sentence spec fix prevents agents from
     weakening a safeguard by following the stale summary.
   - **Container hosts without Farhelm (`store/podman.rs`):** `claim_podman_place_with_twin` already tracks
     `(machine_id, uid)` in `podman_place_claims` for every container host and detects `previous_moved` on machine or
     account change, yet silently overwrites the claim when no containers or images remain. Members B and C favored
     reusing `park_container_templates` and `environment_history::forget_container_host` there (at FULL sync, bumping
     the feed) as a small, cohesive fix; Member A preferred leaving it as excluded by the plan because the setup is
     unusual and ordinary SSH checks host keys.
   - **Tailscale unmatched-name hints:** The earlier council decision (`2026-12-24-rare-secret-and-data-gaps.md`)
     promised replacement-name guidance, though the maintainer selected the smallest fix in triage and the plan left
     hints out. Members A and B favored adding careful guidance alongside Q5 (without trusting self-reported names as
     proof); Member C opposed suggesting candidate assigned names from self-reported hostnames as a spoofing lure that
     the maintainer already excluded in triage.
   - The earlier Tailscale container-host address-change dead end was already superseded by `#6242`
     (`containers-leave-nothing-behind`, `R-S6JK2`), and minor leftovers (`environment_history::record` racing a
     two-client Adopt, conditional whole-tailnet domain rename hint, queued docs refresh) need no follow-up.

## Where the members differed

- **Q1:** In round 1, A and C chose Option A (leave folder suggestions as they are) while B chose Option C (stop both
  plain Replace and "Replace as guarded instead" from adding folders so copied sessions do not crowd the eight-item
  dropdown). In round 2, B moved confidently to Option A after A and C showed that agent-started sessions already enter
  `folder_history` at creation time and typing searches older folders beyond the top eight. Result: unanimous confident
  decision for Option A.
- **Q2:** All three agreed confidently on Option B in round 1 with no avoidable limit that matters (settled without
  debate). All three favored extending the shared Adopt warning for hosts that can hold containers; A also noted queued
  findings covering ordinary templates and dropped sessions.
- **Q3:** All three agreed confidently on Option B in round 1 with no avoidable limit that matters (settled without
  debate). All three favored formatting unavailable hosts plainly as "on an unavailable host" in the shared label
  formatter, and A and C also recommended passing the host list into template summaries so live container hosts display
  their names instead of internal numbers.
- **Q4:** In round 1, all three verified that the modal Templates dialog prevents the ordinary editor/Undo sequence,
  with A and C choosing Option A (leave as is) and B choosing Option C (verify machine identity on save, restore, and
  waiting launch forms). In round 2, A and C held confidently to Option A (judging that a waiting launch form displays
  the host name before Launch and Adopt already clears the prior Podman check), while B shifted to `other` (unsure),
  dropping persistent template-storage changes in favor of carrying expected machine identity only on outstanding
  choices that survive Adopt (such as a failed container launch form). Result: 2–1 tentative for Option A.
- **Q5:** All three agreed confidently on Option B in round 1 with no avoidable limit that matters (settled without
  debate): scope short Tailscale names to your own tailnet, require the full Tailscale name or IP for shared machines,
  and explain that requirement when a short name matches only a shared machine.
- **Q6 (chair correction on script comparison):** In round 1, the three split three ways: A chose Option A (leave
  imports as is, noting in Doubts that disabling colliding-entry templates would be consistent), B chose Option C (hold
  all permissions, credentials, tunnels, and container templates inactive for every unidentified imported host until
  reviewed), and C chose `other` (disable templates only when import strips a host's identity for colliding with this
  machine, leaving never-identified hosts such as Podman-only hosts enabled). In round 2, A and B both moved to `other`
  (A confident, B unsure, C confident), so the script compared the `other` labels and reported `no majority`. The chair
  corrected Q6 to `tentative`: all three unanimously agreed on the scope—leave templates enabled for non-colliding hosts
  that never had a recorded identity, and act **only** when import strips a container host's identity because it
  collided with this machine—and split 2–1 on the action for those colliding templates, with B (unsure) and C
  (confident) recommending disabling them while A (confident) recommends pointing them to this computer instead (with
  disabling as a fallback).
- **Q7 (chair note on Option B sub-items):** In round 1, A chose Option B (confident, for the `R-10W5P` durability rule
  fix alone), B chose Option B (unsure, for machine/account changes on container hosts without Farhelm and Tailscale
  candidate-name hints), and C chose Option A (confident, nothing else needed). In round 2, all three selected Option B
  (A confident, B unsure, C confident), giving a `tentative` outcome both because B was unsure and because their Option
  B proposals converged on only one of the three sub-items: all three agreed (3–0) on fixing the one-sentence `R-10W5P`
  contradiction; B and C agreed (2–1 over A) on disabling container templates and clearing recent setups when a machine
  or account changes on a container host without Farhelm installed; and A and B agreed (2–1 over C) on adding careful
  replacement-name guidance to unmatched Tailscale refusals alongside Q5, which C opposed as a spoofing lure already
  excluded in triage.

## Members' answers

### Q1: A, first answer

#### As the user

I replace a YOLO session with a guarded one. Later I open New session on that same host, and the folder I was just
working in is in the list. That's what I'd expect: I did work there, on that host. I'd be more puzzled if it were
missing.

#### Decision

Leave it. The folder list keeps showing folders recently used on that host, including after either kind of Replace.

#### Why

A copied wrapper or permission mode was a real danger. It could silently become the default for later launches, on every
host.

A folder suggestion does nothing until I pick it, and it stays with the host the session was already on. The list isn't
purely my own picks anyway: sessions that agents start add their folders too. So C's promise that only folders I pick
become suggestions would also mean changing agent launches, and the list would become less useful.

The maintainer's words were "Remember nothing from a copied session". The finding behind them was about commands and
permissions carried over, and that is fixed.

#### What the user would still run into

- A folder chosen by an agent or a host can appear in that host's list. Nothing fundamental requires it. Removing it
  would mean tracking who first chose each folder. A typical user wouldn't be bothered, because the full path is visible
  and nothing starts by itself.

#### Doubts

The maintainer may have meant "nothing" literally. If so, plain Replace should change too.

Option: A Confidence: confident Limits: small

### Q1: A, final answer

#### As the user

I replace a session with a guarded one and keep working in the same folder on the same host. Later that folder is near
the top of the list when I start something new there. That's useful, because it's where I was just working.

#### Decision

Leave it. The folder list keeps showing folders recently used on that host, including after either kind of Replace.

#### Why

I read the list as "recent folders here", not "folders I approved". Working in a folder through Replace is recent use.
Picking a suggestion only fills in the field, which shows the full path.

A copied wrapper was different: it became a default for later launches on every host.

#### What the user would still run into

- A folder an agent chose can take one of the eight places. Nothing fundamental requires it. Removing it would mean
  leaving out agent-started sessions too, not just Replace. It is small, because typing part of a path finds older
  folders.

#### Doubts

The maintainer's "Remember nothing from a copied session" could be meant literally. Then both kinds of Replace should
change together.

#### What changed

Nothing. B's best point is that only eight folders fit, so unwanted ones push out mine. But B's example doesn't lead to
B's fix. An agent's temporary folder joins the list when the agent starts the session, before I replace anything. Under
C it would still be there, and Replace would only stop moving it back up. In the ordinary case, C would drop a folder
I'm actively using.

Option: A Confidence: confident Limits: small

### Q1: B, first answer

#### As the user

I replace a session an agent started in a temporary folder. Later, I open New and find that folder ahead of the projects
I normally work on. I might recognize it, but I never chose it as somewhere to start work. Replacing several sessions
could push useful folders out of sight.

#### Decision

Stop both plain Replace and Replace as guarded instead from adding or promoting folders in suggestions. Keep remembering
folders from launches I review and submit myself, including Replace with….

#### Why

The distinction I understand is whether I chose the launch settings. Answering a question about permissions shouldn't
make a difference to which folders Farhelm remembers.

A folder suggestion carries less risk than a remembered wrapper. It's confined to that installation, and choosing it
fills the field without launching. But the dropdown shows only eight folders, so even harmless additions compete with my
choices.

The helm already distinguishes copied settings from reviewed launches. Carry that distinction through to folder history.
Keep the records needed to recognize repeated requests, and leave existing suggestions alone. This is a small extension
of the maintainer's decision to remember nothing from a copied session.

#### What the user would still run into

A folder I only ever used through Replace won't appear in Recent from that action alone. I can still start New beside
the open session and get its folder. Remembering it automatically would undo the distinction. Few users should miss it
given that shortcut.

#### Doubts

None.

Option: C Confidence: confident Limits: small

### Q1: B, final answer

#### As the user

I replace a session and carry on working in its folder. Later, when I want another session there, I'd find it useful to
see that folder near the top of Recent. If I replace several sessions at once, I might have to type part of another
project's name to find it again.

#### Decision

Keep recording folders after both plain Replace and Replace as guarded instead.

#### Why

“Recent” makes sense as a history of where I've worked. Farhelm already includes folders from sessions agents start, and
replacing a session is a reasonable indication that I'm still interested in working there.

The eight-folder limit is a real inconvenience, but the dropdown searches a longer history when I type. A folder falling
out of the first eight remains accessible.

The original problem was a copied command or permission becoming my default across hosts. A folder suggestion stays on
the same installation and requires a separate choice before it even fills the field. The difference justifies treating
the two kinds of memory differently.

#### What the user would still run into

Replacing several sessions can push deliberately chosen folders out of the first eight. Farhelm could prioritize
explicitly chosen folders, but that would complicate the meaning of Recent. Most users should find the recently used
folders useful, and typing still finds older ones.

#### Doubts

The maintainer's earlier wording could have been intended literally, although its surrounding discussion concerned
defaults and permissions.

#### What changed

A and C persuaded me that I gave too much weight to the eight visible entries. The longer searchable history and the
existing treatment of agent-created sessions make keeping both Replace paths consistent more useful.

Option: A Confidence: confident Limits: small

### Q1: C, first answer

#### As the user

I click Replace on a session and choose "Replace as guarded instead" so it starts safely without trusting the old
session's wrapper or permissions. Later, when I open New session on that same host, the replaced session's working
folder appears among the eight suggested folders in that host's dropdown. I just chose to keep working in that folder on
that host, and picking a suggestion only fills in the folder box—it never launches anything or affects any other host. I
wouldn't be bothered, and might even find it useful.

#### Decision

Leave folder suggestions as they are for "Replace as guarded instead", keeping it consistent with plain Replace.

#### Why

A wrapper command from a remote host was dangerous because it became a global default that ran automatically on every
host. A folder suggestion is scoped to that single host installation, only populates an autocomplete dropdown, and never
runs anything on its own. Option B would split "Replace as guarded instead" from plain Replace for a reason no user
could guess. Option C takes a follow-up to change plain Replace too (while agent-created sessions still record folders
in `record_created_history` / `upsert_folder_history`) for negligible safety gain and worse convenience when you
actively replace a session in a folder you're working in. The rule on remembered defaults (`R-0S4WZ`) already covers
permission mode, wrapper, and recent setups rather than folders.

#### What the user would still run into

A copied session's folder still joins that host's suggested folders after plain Replace or "Replace as guarded instead".
Nothing fundamental requires this—skipping `upsert_folder_history` when `settings_from_source` is true would stop it for
both—but a typical user wouldn't be bothered by seeing a folder they just replaced a session in.

#### Doubts

The prior triage note said "Remember nothing from a copied session." If the maintainer meant that literally to include
folder suggestions, Option C (changing both Replace paths together) is the consistent choice rather than B.

Option: A Confidence: confident Limits: small

### Q1: C, final answer

#### As the user

I click Replace on a session and choose "Replace as guarded instead" so it starts safely without trusting the old
session's wrapper or permissions. Later, when I open New session on that same host, the folder I was just working in
appears among the eight suggested folders for that host. I did work in that folder, and picking a suggestion only fills
in the folder box without launching anything or affecting any other host. I'd sooner expect it to be there than wonder
why it's missing.

#### Decision

Leave folder suggestions as they are for "Replace as guarded instead", keeping it consistent with plain Replace.

#### Why

Unlike a copied wrapper command (which became a global default executing automatically on every host), a folder
suggestion is scoped to that single host installation and never runs anything by itself. Option B splits "Replace as
guarded instead" from plain Replace arbitrarily. Member B's case for Option C—an agent starts a session in a temporary
folder, and Replace puts it into the eight-item dropdown—actually happens before Replace: `record_created_history` /
`upsert_folder_history` already records `folder_history` for agent-created sessions regardless of `explicit_selection`.
Stopping only Replace therefore doesn't keep agent-chosen folders out of the dropdown, while making the list less useful
for folders you actively replaced sessions in. `R-0S4WZ` already scopes remembered defaults to permission mode, wrapper,
and recent setups.

#### What the user would still run into

A copied session's folder still joins that host's eight suggested folders after plain Replace or "Replace as guarded
instead". Nothing fundamental requires this—skipping `upsert_folder_history` when `settings_from_source` is true would
stop it for both—but a typical user wouldn't be bothered, and folders from agent-created sessions already enter the same
list.

#### Doubts

The prior triage note said "Remember nothing from a copied session." If the maintainer meant that literally to include
folder suggestions, Option C (changing both Replace paths together) is the consistent choice rather than B.

#### What changed

Nothing. Member B's strongest argument was that copied folders can crowd the eight-item dropdown, citing a session an
agent started in a temporary folder. Checking the code confirmed that agent-started sessions already enter
`folder_history` at creation time, so Option C wouldn't keep those folders out unless agent launches changed too, and
keeping active replaced folders in Recent is reasonable.

Option: A Confidence: confident Limits: small

### Q2: A, first answer

#### As the user

I reinstalled my build server. Farhelm says its ID changed and tells me to choose Adopt, and lists what that resets. I
read it as the complete list. Days later a template refuses to start, and I don't connect the two. I'd have wanted one
more clause up front.

#### Decision

Add it to both texts now, worded to cover every launch template that uses this host: you will need to choose the host
again in them. Say also that the old installation's sessions leave the list. Show the template part only for hosts that
templates can use, not for sandboxes or containers.

#### Why

An incomplete list of consequences misleads more than no list. Both texts share one piece of wording, so this is a small
change.

Naming only container templates would repeat the mistake. Ordinary templates for that host also stop working after
Adopt, because they remember the old installation. Two items in the review queue already describe these omissions
(`adopt-breaks-templates-and-recents.md` and `adopt-drops-sessions-without-asking.md`). This edit should narrow them.

C's live count needs more work, and "templates that use this host" is already true when there are none.

#### What the user would still run into

- The text doesn't name the affected templates. Naming them would take a lookup. This is small, because the refusal
  appears before anything starts and choosing the host again is quick.
- Adopt still acts on one click, and its help shows only on hover. A confirmation would remove that. The second queue
  item already raises it, so it should be decided there.

#### Doubts

The sentence gets longer, so it needs careful wording.

Option: B Confidence: confident Limits: small

### Q2: B, first answer

#### As the user

I reinstall Farhelm on my build machine. Before choosing Adopt, I read what I'll have to set up again. I deal with the
credentials and tunnels it mentions, then discover the next morning that my usual container launch shortcut no longer
works. I'd have fixed the template while I was already working on the host.

#### Decision

Add a short sentence to both Adopt explanations for hosts that can run containers. “This also disables any container
templates that use this host and clears its recent container setups.”

#### Why

Adopt takes effect immediately. Its help and the mismatch notice are the opportunities to explain the consequences
before I act.

The two surfaces already share wording. Farhelm also already knows which kinds of host can run containers, including the
local machine. Use that distinction independently of whether the host has SSH credentials.

“Any” keeps the warning accurate without having to load, inspect and track the template collection while showing a
connection problem. A dynamic warning would save a few words at the cost of another way for the two explanations to
become incomplete. It would also miss hosts that have recent setups but no saved templates.

#### What the user would still run into

Someone who never made container templates would see an extra sentence when accepting a replacement or reinstall. Hiding
it would require checking the affected templates and recent setups. This is an infrequent action, and the sentence makes
clear that it applies only to existing choices.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q2: C, first answer

#### As the user

A host I run containers on gets rebuilt, so Farhelm flags an identity mismatch and offers Adopt. Both the notice on the
host and the Adopt menu item's help explicitly tell me what Adopting resets—permissions, saved credentials, and outbound
tunnels. I click Adopt thinking I know the full impact, then get surprised later when my container templates refuse to
start because they were disabled without warning.

#### Decision

Update the shared Adopt warning wording in a small fix so both the Adopt menu help and the host-mismatch notice also say
that Adopting disables that host's container templates, for hosts that can hold containers (SSH hosts and this
computer).

#### Why

Giving an explicit list of what Adopt resets while omitting disabled container templates misleads users and breaks the
rule that app messages tell the truth (matching the 2026-12-24 ruling on incomplete wording). Both messages share one
helper (`adopting_resets(HostKind)` in `hosts/identity/phase.rs`), which already lists credentials and tunnels
unconditionally for SSH hosts whether or not any exist. Extending it via `HostKind::holds_containers()`—so both SSH
hosts and the local host mention disabled container templates, while sandboxes and containers do not—is a tiny,
consistent change. Option C's dynamic lookup adds store plumbing and stale-tooltip edge cases for little benefit when
credentials and tunnels are already unconditional.

#### What the user would still run into

Hosts with no container templates still mention disabling container templates when Adopting (avoidable via Option C's
template check, small—same as credentials and tunnels today). Recent container setups and the last-used container host
are also cleared without being named (avoidable by lengthening the sentence, small since recent SSH setups aren't named
either).

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q3: A, first answer

#### As the user

I open Templates and see "New web container on host 0". I have no host by that name. I might think it's the first
machine in my list, and I wouldn't guess that the template is disabled.

#### Decision

Fix it now. The list says "on an unavailable host" when the host is gone or was replaced. When the host is available,
the list shows its name, such as "on buildbox", instead of a number.

#### Why

"Host 0" is an internal placeholder that looks like a real host. The changelog draft also says these templates "say
their container host is unavailable", which the list doesn't do today.

The brief describes only half the problem. The list never uses host names, so a working template reads "on host 3". The
review queue already has this as `container-template-summary-shows-host-number.md`. Fixing only the zero case would
leave the same confusion for everyone with several container hosts.

The launcher already looks up the name for the same label, so the summary can do the same. It costs slightly more than B
as written, because the places that draw the summary must pass in the host list. The words for a missing host belong in
the shared label, so that the launcher gets them too.

#### What the user would still run into

None.

#### Doubts

The code deliberately keeps summaries independent of the host list, so a summary will now change when a host is renamed.
I think that's what a user expects.

Option: B Confidence: confident Limits: none

### Q3: B, first answer

#### As the user

I open Templates after moving my settings to another computer. One entry says “New web container on host 0”. I don't
know whether that's this computer, a machine I forgot to rename, or something that went wrong during the move. I have to
open the editor to discover that I need to choose a host.

#### Decision

Show “New web container on an unavailable host” in the list, using the template's actual recipe name. Use the same
description wherever Farhelm displays that unavailable destination.

#### Why

The list should tell me enough to recognize a template that needs attention. Farhelm already knows this particular
destination can never work, and the editor already says so plainly.

The shared formatter currently prints a host number whenever it receives no display name. Zero is reserved for a missing
destination after import or adoption. Give that value its own wording, including in the corresponding sentence
formatter. A real host whose name wasn't supplied should keep its existing fallback.

This needs no lookup, persistent state or change to how templates launch.

#### What the user would still run into

The label won't tell me which machine the template used previously. Farhelm has discarded that association. Keeping a
previous display name for reference would require storing it separately and handling it during export and import. Most
people should be able to identify the template by its name and recipe, and the editor lets them select a replacement.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q3: C, first answer

#### As the user

After accepting a new machine for a container host or importing settings, I open Templates (or the quick switcher or
Cmd+J) and see "New web container on host 0". I have no host named "host 0"; it looks like a leaked internal number,
especially when opening the editor shows "Unavailable host".

#### Decision

Fix the shared container-target label formatter now (or in a small follow-up) so any unavailable container host reads
plainly as "on an unavailable host" in the template list, quick switcher, Cmd+J, and launcher, and pass the current host
list into template summaries so live container hosts show their names and removed container hosts also read "on an
unavailable host" instead of an internal host number.

#### Why

Showing "on host 0" exposes an internal sentinel directly to the user and contradicts both the editor ("Unavailable
host") and the changelog note. `target_label` and `target_sentence` in `environment_ui.rs` are shared across the
template list, quick switcher, Cmd+J, and launcher. Formatting host 0 (and any missing host when looked up in the host
list) as "an unavailable host" fixes every caller at once. Passing the host list into `templates::summary::parts` is
cheap—both callers (`templates/rows.rs` and `templates/dialog.rs`) already read the same store snapshot—and also removes
the remaining `"on host <id>"` fallback for removed or live container hosts.

#### What the user would still run into

None.

#### Doubts

None.

Option: B Confidence: confident Limits: none

### Q4: A, first answer

#### As the user

I can't come up with a realistic situation. Templates is a dialog that covers the window, so I can't reach a host's menu
to accept a new machine while a template is open. Closing the dialog closes the editor and ends the Undo offer. If I
open Farhelm in a second window, the first one goes inert and its dialogs close.

#### Decision

Leave it as it is.

#### Why

The brief treats this as an unusual order of steps. From the code, ordinary use can't produce it. It would take opening
a template in the instant between clicking Adopt and Farhelm recording it, then saving that stale copy.

An unfinished launch form can survive accepting a new machine, and it still names that host. That one is realistic but
not a problem. I accepted the machine, I can see its name on the form, and I press Launch myself. Choosing the same host
in a fresh form would do the same thing.

B adds invalidation for something nobody will hit. C changes what templates store. It also can't cover container hosts
without Farhelm installed, because they have no recorded installation identity.

#### What the user would still run into

- The brief overlap while Adopt is being recorded. Nothing fundamental requires it. Refusing a save when the template
  changed underneath would close it. It is small because the window is normally a moment and the user must also save or
  undo the stale copy.

#### Doubts

I read the code and didn't try it in the app. If host menus ever become reachable while Templates is open, this needs
another look.

Option: A Confidence: confident Limits: small

### Q4: A, final answer

#### As the user

I can't reach a host's menu while Templates is open, so the editor and Undo cases don't come up. The waiting form can. A
container launch fails, I accept the new machine, and I come back to the form. It says "new web container on buildbox".
I press Launch because I want exactly that.

#### Decision

Leave it as it is. An unfinished form stays usable after I accept the new machine.

#### Why

Templates needed protection because they can start a container from a shortcut, long after I chose the host. A waiting
form is different. I just accepted the machine, the form names the recipe and the host, and I press Launch myself.

If Farhelm cleared the host, I would pick the same name from the list and press Launch again. That is a second question
about something I've already answered. Farhelm also deliberately has no separate permission for running containers on a
host.

C needs machine identity carried through templates, forms and launches, which is a lot for that extra click.

#### What the user would still run into

- A stale template could be saved if the editor opens in the instant while Adopt is being recorded. Nothing fundamental
  requires it, and refusing a save over a changed template would close it. It is small because ordinary use can't leave
  the editor open across an Adopt. A second window doesn't help either, since taking over closes the first window's
  dialogs.

#### Doubts

If the form was filled in long ago, the user may not connect its host name with the machine they just accepted.

#### What changed

B is right that the waiting form is the one realistic case, so I weighed it separately. I agree that accepting a machine
and choosing to run a recipe there are separate decisions. Pressing Launch on a form that names both is the second
decision.

Option: A Confidence: confident Limits: small

### Q4: B, first answer

#### As the user

A container launch fails while I'm working elsewhere. I fix the host problem by accepting a replacement machine, then
return to the waiting launch form. It still has my recipe and everything I typed. I want to keep that work, but I want
to choose whether the replacement machine gets the recipe's credentials.

#### Decision

Keep the template, edits, Undo and waiting launch form. If the machine behind their container host has changed, make
that destination unavailable until I choose a host again, explaining why.

#### Why

Accepting a machine and authorizing a particular recipe to run there are separate decisions. Clearing Undo or throwing
away an editor would sacrifice work unnecessarily.

The brief overstates the ordinary editor sequence. Templates is modal, closing it ends Undo, and the app has one main
window. I couldn't establish a straightforward way to open the host menu underneath it. But a failed launch can wait
behind a notice while I work on the host, and its container destination names only the host entry.

Check the machine the user chose when saving, restoring and launching. The helm should enforce that check even if the
app hasn't received the latest host update. That also covers an operation already submitted when adoption finishes.

#### What the user would still run into

A reinstall requires choosing the host again even on the same hardware. Farhelm cannot establish that the new
installation deserves the old one's permissions. The other fields stay intact.

#### Doubts

I couldn't confirm the editor and Undo sequence as described. The waiting launch form independently warrants the
protection.

Option: C Confidence: confident Limits: necessary

### Q4: B, final answer

#### As the user

A container launch fails while I'm doing something else. I accept a replacement machine and later return to the failed
launch. The host still has the same familiar name. I want my work in the form preserved, but I'd appreciate knowing that
retrying will give my recipe's credentials to a different machine.

#### Decision

Keep edits and Undo intact. If the host has been adopted since I chose it, require me to choose the container host again
before saving, restoring or launching. Limit this check to outstanding choices that can survive adoption.

#### Why

The ordinary editor and Undo sequence in the brief isn't available in the desktop app. The waiting launch form is a
stronger case. It can survive adoption without a race, and seeing the same host name gives me no indication that the
destination changed.

Farhelm already disables saved templates during adoption. It can carry the expected installation alongside outstanding
choices and check it when accepting them, without changing how every saved container template identifies its host. Hosts
without a Farhelm installation need no new installation requirement for this check.

A stale Undo should restore the template with its destination unavailable, preserving the user's work.

#### What the user would still run into

Reinstalling Farhelm can require choosing the host again even when the hardware is unchanged. The previous
installation's identity cannot establish that the new installation should receive the same credentials.

#### Doubts

The waiting form requires an explicit Launch press, so reasonable people could regard that as sufficient renewed
consent.

#### What changed

A and C convinced me that changing the persistent representation of all container templates is disproportionate. I still
disagree that displaying an unchanged host name adequately communicates a changed machine. A narrower check addresses
that concern.

Option: other Confidence: unsure Limits: necessary

### Q4: C, first answer

#### As the user

In the desktop app, the Templates dialog blocks me from clicking Hosts until I close it, and closing it ends the
ten-second Undo bar. The only way I could hit this is by running two Farhelm clients at once, editing or deleting a
container template in one while clicking Adopt for that exact host in the other, and then saving (while looking at the
host name on screen) or clicking Undo within ten seconds.

#### Decision

Leave the open template editor and ten-second Undo timing window as they are.

#### Why

Single-window desktop users cannot even trigger this sequence because `TemplatesDialog` is modal
(`dismiss_on_outside_press: false`) and closing it cancels Undo. Hitting it requires three coincidences at once—a host
identity change, an open template editor or active ten-second Undo for that host, and Adopting concurrently from a
second client. Option C (binding `Place::PodmanHost` to `host_identity` across protocol, store, config bundles, editor,
and launcher) is a heavy rewrite that does not even fit container hosts without Farhelm installed, which have no
`host_identity`. Option B adds delicate GUI invalidation that risks discarding unsaved edits and still misses non-GUI
clients.

#### What the user would still run into

In a two-client race during an open template editor or the ten-second Undo window—or if an unfinished container launch
form sits waiting across an Adopt—saving, undoing, or submitting can still target the adopted host entry. Nothing
fundamental prevents closing this (carrying expected host identity on template saves and waiting container forms, or
Option C), but typical users won't hit the two-client template race, and a waiting launch form displays the host name
before Launch.

#### Doubts

An unfinished container launch form kept across sessions can overlap with Adopt in a single desktop window; even though
the host name is visible before Launch, a cautious person could still argue for clearing waiting container forms on
Adopt.

Option: A Confidence: confident Limits: small

### Q4: C, final answer

#### As the user

In the desktop app, the Templates dialog blocks the Hosts panel until I close it, closing it ends the ten-second Undo
bar, and opening a second window closes the first window's dialogs. I can't realistically trigger an open template
editor or Undo across accepting a new machine. A failed container launch form can stay waiting while I accept a new
machine, but when I return to it, I see the host's name right on the form and press Launch myself—no different from
opening a fresh form for the host I just accepted.

#### Decision

Leave the open template editor, ten-second Undo window, and waiting launch forms as they are.

#### Why

Ordinary single-window desktop use cannot hit the template-editor or Undo sequence (`TemplatesDialog` is modal and
closing it cancels Undo). A waiting container launch form can survive Adopt, but unlike a saved template that starts
containers unasked through quick launch, a waiting form shows the recipe and host name on screen and waits for an
explicit Launch click after you already accepted that host. Adopt also clears the host's prior Podman check (`R-25TBR`).
Option C requires carrying expected host identity through protocol messages, templates, Undo state, and launcher drafts,
adds new error states, and still cannot cover container hosts without Farhelm installed (which have no `host_identity`).

#### What the user would still run into

A waiting container launch form, or an in-flight/two-client save or Undo overlapping Adopt, can still target the adopted
host entry. Nothing fundamental requires this (carrying expected host identity on saves, Undo, and waiting forms would
close it), but the template race is practically unreachable and a waiting launch form displays the host name before
Launch.

#### Doubts

A cautious person could still argue for clearing or flagging waiting container launch forms on Adopt so a user doesn't
submit an older form without noticing.

#### What changed

Nothing. Member B's strongest argument shifted Option C to waiting failed container launch forms. That didn't persuade
me because a waiting form is an interactive confirmation showing the host name after you explicitly Adopted that host
(plus Adopt already clears the previous Podman check), so the cross-cutting protocol and UI complexity of Option C isn't
justified.

Option: A Confidence: confident Limits: small

### Q5: A, first answer

#### As the user

A colleague shares their machine `dev` with my Tailscale network, and I have my own `dev`. When I type `dev`, I mean
mine. If mine is retired, I want Farhelm to say it can't find it. I'd be alarmed to learn that it connected to my
colleague's machine and sent it a password I typed.

#### Decision

Plan a follow-up: a short name finds only machines in my own Tailscale network. A shared machine needs its full
Tailscale name or IP. When a short name fits only a shared machine, the refusal says so and gives the full name to
enter.

#### Why

The maintainer already decided that a short name mustn't reach a machine that merely shares it. This is the same harm
through another door: the other network's owner controls their machine's name. It takes an unlikely combination, but a
password sent to someone else's machine can't be taken back.

It also fixes an ordinary annoyance. Today, being given access to someone's `dev` makes my own `dev` stop connecting as
ambiguous.

The check should be small, because Tailscale's assigned names include the network they belong to. C adds a question and
a remembered choice where typing the full name already expresses the intent.

#### What the user would still run into

- Anyone who added a shared machine by its short name must edit the address once. This is necessary, because a short
  name can't say whose machine is meant. The refusal gives the replacement.

#### Doubts

I couldn't check a live network with a shared machine. Self-hosted control servers may form names differently, so the
plan should check that they keep working. A container host whose machine was never recorded can't have its address
changed, so the plan must handle that case.

Option: B Confidence: confident Limits: necessary

### Q5: B, first answer

#### As the user

I use `build` for my own machine. A colleague shares another machine called `build` with me. I expect my existing
shortcut to keep working. If I retire my machine, I expect the shortcut to stop working. I would be alarmed to discover
that my next sign-in went to my colleague's machine.

#### Decision

Resolve short Tailscale names only within my own tailnet. Require the full Tailscale name or IP for a shared machine,
and explain that requirement when a short name finds only a shared machine.

#### Why

This matches [Tailscale's own naming rules for shared machines](https://tailscale.com/docs/features/sharing). The full
name already expresses which network I mean. A separate opt-in would introduce another choice to remember and explain.

Farhelm selects the address and trusted SSH keys together from Tailscale's answer. Verifying those keys establishes that
it reached the selected machine. It doesn't establish that the short name selected the machine I meant. Scope the lookup
before connecting, including on automatic retries.

If Farhelm cannot establish which tailnet a named peer belongs to, it should ask for an unambiguous address.

#### What the user would still run into

People who deliberately saved a shared machine under a short name will need to edit its address once. Farhelm cannot
reliably infer the intended network from the saved name alone. Show the full name as a candidate where available,
without silently switching the saved destination.

#### Doubts

None.

Option: B Confidence: confident Limits: necessary

### Q5: C, first answer

#### As the user

I add my own Tailscale machine under its short name `dev`. Someone from another tailnet shares a machine with me, and
they control what their machine is named in their tailnet. If they name it `dev`, my short name suddenly breaks as
ambiguous while both exist; worse, if my `dev` later leaves my tailnet, Farhelm silently connects to their shared
machine and can send it the SSH password I type. Tailscale's own short names never cross into another tailnet, so I
would never expect Farhelm's to.

#### Decision

Plan a follow-up so short Tailscale host names match only machines belonging to your own tailnet, requiring a full
Tailscale DNS name or Tailscale IP to reach a machine shared from another tailnet.

#### Why

Letting another tailnet's administrator collide with or hijack a short name—and receive a typed SSH password—is a
cross-tailnet security boundary failure. Tailscale's own MagicDNS already restricts short names to your own tailnet's
domain suffix. Filtering short-name candidates in `Status::resolve` (`ssh/tailscale.rs`) to peers sharing the local
tailnet's DNS suffix (`CurrentTailnet.MagicDNSSuffix` or `Self.DNSName`'s suffix) is small and clean. Option C's
confirmation flow adds UI and state for a shortcut Tailscale itself doesn't offer while leaving name collisions open.

#### What the user would still run into

Any existing host saved under a shared machine's short name will need its address edited once to its full Tailscale DNS
name or IP. That is necessary because a short name cannot safely distinguish another tailnet's machine from your own
(and container hosts with a recorded machine can now edit their address cleanly). On networks with no assigned DNS names
at all, Farhelm cannot separate tailnets by DNS suffix unless Tailscale's status marks shared nodes separately.

#### Doubts

The exact JSON fields Tailscale emits for shared-in nodes (including on control servers without MagicDNS) were not
verified against a live Tailscale daemon here and should be confirmed before implementing.

Option: B Confidence: confident Limits: necessary

### Q6: A, first answer

#### As the user

I move to a new laptop and import my settings. My container templates should work there as they did before. If some said
their host was unavailable while that host sits in my list, I'd think the import was broken.

#### Decision

Leave imports as they are. Templates keep pointing at the container host that came with them.

#### Why

Adopt and import differ. At Adopt, Farhelm knows that the machine changed. At import, nothing has changed: I'm bringing
my own hosts and templates, at the addresses I chose.

A missing identity is also normal. Container hosts work without Farhelm installed, and those never get one. B would
disable their templates on every import, and C would wait for a confirmation that such hosts can never give.

The case in the landing report is a settings file that lists the very computer I'm importing on. Farhelm removes that
entry's identity, permissions and saved credentials. If the address does reach this computer, Farhelm recognizes a
duplicate and refuses new containers through it. The risk remains only if the address now leads to a different machine
that my SSH setup also accepts.

#### What the user would still run into

- In that last case, a container could start on the other machine with the recipe's credentials. Nothing fundamental
  requires it. Farhelm could disable templates only for the entry whose identity it removed. It is small because it
  needs a file that lists this computer as a remote container host, an address that has since moved, and SSH access to
  the new machine.

#### Doubts

Import already withdraws permissions and credentials from that one entry, so disabling its templates too would be
consistent. A sensible person could want that narrow fix.

Option: A Confidence: confident Limits: small

### Q6: A, final answer

#### As the user

My laptop managed my desktop, and my container templates ran on the desktop. I make the desktop my main computer and
import my settings there. I expect those templates to run here, on the same machine as before. For my other hosts, I
expect templates to work as they did.

#### Decision

Plan a small follow-up. When an imported container host turns out to be the computer I'm importing on, its container
templates should point to this computer. All other imported templates stay as they are.

#### Why

Import already recognizes this entry as this computer and removes its identity, permissions, credential choices and
tunnels, because any machine could answer there next. Container templates were left pointing at it, which is the same
gap.

C would disable them. That is safe, but pointing them here is better and about as small. It is the same installation
they ran on before, so no new machine gains anything. Ordinary templates for that host already behave this way, because
they follow the installation's identity.

B's version goes further than the import justifies. A host that never had an identity was already open to whichever
machine answered first on the old computer. Import doesn't change that. Holding it back would also make people reconfirm
working container hosts that don't have Farhelm installed.

#### What the user would still run into

- A host that never had a recorded identity can still run its templates on the first machine that SSH accepts there.
  Nothing fundamental requires it. B's review step would remove it. It is small because import adds no risk that wasn't
  there before.
- If this computer is a Mac, those templates can't start here, because containers need a Linux host. That is necessary.

#### Doubts

I read this in the code and didn't run it. If pointing templates here proves awkward, disabling them as C proposes is a
good fallback. The review queue has a related item, `import-lists-this-machine-twice.md`, and the two should be handled
together.

#### What changed

C convinced me. I had put this in Doubts as merely consistent. But the reason import removes the other permissions
applies equally to templates, and the fix is small. Looking again, I found that following the machine serves the user
better than disabling.

Option: other Confidence: confident Limits: small

### Q6: B, first answer

#### As the user

I move my settings to a new computer. One SSH host was configured before it ever connected, and another entry points
back at the computer I'm importing onto. I want the addresses and templates to come across. I don't expect whoever
answers those addresses next to inherit permission to use my credentials or reach services through my tunnels.

#### Decision

Import unidentified SSH hosts without activating their saved permissions, credential choices, outbound tunnels or
container templates. Explain what needs review and let me restore those choices explicitly once I've confirmed the
destination.

#### Why

The distinction that matters is whether Farhelm can associate my earlier decisions with the machine now answering.

Import already clears grants, credential choices and tunnels when it strips a remote identity because it matches the
importing machine. It still reconnects container templates to that entry. An entry that arrived without an identity can
retain all four kinds of authority. Saving credentials before first contact is a supported workflow.

Apply one rule to both cases. Preserve the template and make its destination unavailable. Show affected hosts and
choices during import, with accurate counts of what will actually take effect. Keep the existing treatment of the
importing machine's own local entry.

#### What the user would still run into

An intentionally preconfigured host needs review after the move. The file contains no machine identity against which to
check the first answer. Farhelm should retain the inactive choices for review so I don't have to reconstruct them by
hand. A container host without Farhelm installed should be confirmable through its machine and account check.

#### Doubts

None.

Option: C Confidence: confident Limits: necessary

### Q6: B, final answer

#### As the user

I move my settings to a laptop that my desktop previously used as a remote container host. I expect Farhelm to recognize
that the old remote entry needs attention. My other container host runs without Farhelm installed, and I'd be surprised
if moving my settings disabled every template for it.

#### Decision

Disable container templates when import removes their host's recorded identity because it matches this computer. Keep
templates and host settings that already operated without a recorded Farhelm identity, subject to the existing
connection and container checks.

#### Why

There's an important difference between deliberately using a host without a Farhelm installation and losing an identity
that previously constrained where credentials could go.

Import already recognizes the latter case and withdraws permissions, credentials and tunnels. Container templates should
follow that decision. Duplicate-host detection helps when the address still reaches this computer, but it cannot protect
the old choice if the address subsequently leads elsewhere.

The importer can exclude those particular hosts when translating template destinations while retaining their entries for
other purposes.

#### What the user would still run into

A host that never had a recorded installation identity can still resolve to a different machine after a move. Its SSH
connection and container checks must succeed, but they establish the current destination without proving continuity with
the exporting computer. Removing that uncertainty would require transferring additional machine evidence or asking the
user to confirm such hosts. A changed destination that also passes those checks is an unusual combination.

#### Doubts

A user whose SSH aliases mean different things on different computers could reasonably prefer an explicit review of
unidentified hosts during import.

#### What changed

C's distinction between a missing identity and a deliberately stripped identity changed my recommendation. My broader
proposal imposed a new review requirement on a supported way of running containers, even when import removed no previous
protection.

Option: other Confidence: unsure Limits: small

### Q6: C, first answer

#### As the user

Suppose I export settings from my desktop—where my laptop was added as an SSH container host—and import them onto my
laptop. Farhelm recognizes that the SSH host entry is this same machine and strips its recorded identity, permissions,
saved credentials, and tunnels so nothing silently trusts whichever machine answers at that address. I expect container
templates for that stripped host to be disabled too. By contrast, if I have a plain container host without Farhelm
installed (which never has a Farhelm identity) and move my settings to a new computer, disabling all its templates on
import would just force me to re-pick the exact same host on every template.

#### Decision

Plan a small follow-up so importing settings disables container templates whenever import strips their container host's
recorded identity due to colliding with this machine, while leaving templates intact for non-colliding hosts that never
had a recorded Farhelm identity (such as container hosts without Farhelm installed).

#### Why

`apply_contents` in `store/config_bundle.rs` already strips `host_identity`, permissions, credentials, and tunnels when
`host.collides_with(Some(&local_identity))` is true (`R-YQD2C`), precisely because without its identity the row accepts
whichever installation answers first; it only forgot to also park that colliding host's container templates on host 0 (a
few lines around `host_map` / `imported_template`). Options B and C overreach by breaking migration of legitimate
Podman-only container hosts without Farhelm, which never have a `host_identity`, already stay enabled under `R-43XN2`,
and still require SSH host-key verification and a fresh Podman check on the new machine.

#### What the user would still run into

An imported container host that already had no recorded machine identity before export (a container host without
Farhelm, or a host never connected before export) keeps its container templates enabled and can start containers on
whichever machine answers once SSH and Podman accept it. This is avoidable via Option B, and small because hosts without
Farhelm already work this way everywhere in Farhelm and require a fresh Podman check after import.

#### Doubts

A sensible person could still prefer Option B (disabling imported templates for all identity-less container hosts) as an
extra manual confirmation step on a new machine, trading migration convenience for uniform caution.

Option: other Confidence: confident Limits: small

### Q6: C, final answer

#### As the user

I export my settings from my desktop—where my laptop was added as an SSH container host—and import them onto my laptop.
Farhelm recognizes that the SSH entry is this same computer and clears its recorded identity, permissions, saved
credentials, and tunnels so nothing silently trusts whichever machine answers at that address. I expect container
templates targeting that stripped entry to be disabled too. By contrast, if I have a plain container host without
Farhelm installed (which never has a Farhelm identity) and move my settings to a new computer, disabling its templates
or putting its settings on hold on every import would just force me to redo working setup.

#### Decision

Plan a small follow-up so importing settings disables container templates whenever import strips their container host's
recorded identity because it collided with this machine, while leaving templates and settings intact for non-colliding
hosts that never had a recorded Farhelm identity (such as container hosts without Farhelm installed).

#### Why

`apply_contents` in `store/config_bundle.rs` already strips `host_identity`, permissions, credentials, and tunnels when
`host.collides_with(Some(&local_identity))` is true (`R-YQD2C`), specifically because without its identity the row
accepts whichever installation answers first. Leaving container templates attached to that stripped row is a direct
oversight—broken even when the address still points to this computer (as a Duplicate entry) and unsafe if the address
moved—and fixing it takes only a few lines in `host_map` / `imported_template`. Member B's Option C invents a whole new
"inactive pending review" subsystem across storage, import UI, and host confirmation, while disrupting migration of
Podman-only container hosts that already require SSH host-key verification and a fresh Podman check on the new computer.

#### What the user would still run into

An imported container host that already had no recorded identity before export (a host without Farhelm, or one never
connected before export) keeps its templates and saved choices enabled once SSH and Podman accept it. This is avoidable
via Option B or C, and small because hosts without Farhelm work this way everywhere in Farhelm and require a fresh
Podman check after import.

#### Doubts

A sensible person could still prefer Option A (leaving even the colliding-entry templates alone because the
moved-address scenario is rare) or Option B (disabling imported templates for all identity-less container hosts as an
extra confirmation step).

#### What changed

Nothing. Member A's argument for A understates how cheap and clean the collision-only fix is (a few lines completing
`R-YQD2C`'s existing strip and preventing templates from pointing at a broken Duplicate row). Member B's Option C
overreaches by introducing a substantial inactive-trust review workflow for rare never-connected preconfigured hosts
while penalizing Podman-only hosts.

Option: other Confidence: confident Limits: small

### Q7: A, first answer

#### As the user

Nothing else here would bother me. My defaults stay mine, replaced machines don't get my containers, and folder trust
stays off once I turn it off.

One change I might notice is a Tailscale host that stops connecting because I added it under a name Tailscale didn't
assign. The message tells me to enter its node name or Tailscale IP, which I can look up.

#### Decision

Make one small correction that no user will see. A written rule for Farhelm's developers says that any change to the
host list may be lost in a power failure. Removing a host and withdrawing a permission are in fact saved to survive one,
so the rule should say so.

#### Why

The executor reported this mismatch, the landing left it, and I found it tracked nowhere else. The rule (`R-10W5P`)
still reads that way and conflicts with `R-7D4YH`. Agents treat these rules as binding, so one could weaken a safeguard
by following it. The maintainer has already chosen to correct rules like this, and it is one sentence of text.

The other leftovers can stay. A container launch that finishes just as I accept a new machine can only bring back a
recent suggestion. Wrappers saved by an older version are covered in the changelog.

#### What the user would still run into

- The Tailscale message doesn't name the new address. The plan left that hint out on purpose. Adding it would mean
  suggesting a machine by the name it claims for itself, which must be worded with care. It is small, because it is a
  one-time edit and Tailscale shows the name.

#### Doubts

The council's earlier decision promised to show the name to use, but the maintainer chose the smallest fix. If people
get stuck on this, the hint could join the Q5 follow-up.

Option: B Confidence: confident Limits: small

### Q7: A, final answer

#### As the user

I added a machine as `dev`. Tailscale actually calls it `dev-1`, because I once reinstalled it. After the update it
stops connecting, and Farhelm says that no Tailscale node matches. I didn't change anything, so I'd like to be told that
the name is now `dev-1`.

#### Decision

Do two small things:

1. When a short name no longer matches but a machine reports that name for itself, the refusal gives the name Tailscale
   uses for it. Farhelm never connects to it by itself. Do this in the Q5 follow-up.
2. Correct the written rule about host-list changes and power loss. No user sees this one.

Leave container hosts without Farhelm as they are.

#### Why

**Tailscale name.** The update causes this failure, and a reinstalled machine is an ordinary way to get there. The
council decision the maintainer agreed with promised this help, though the maintainer's chosen option was the smallest
fix and the plan left the hint out. Q5 now changes the same refusal to suggest a full name, so adding it there costs
little.

**Written rule.** `R-10W5P` says that host-list changes may be lost, while `R-7D4YH` says that removals and withdrawn
permissions are saved durably. The code does the second. Agents treat rules as binding, and the maintainer has already
chosen to correct such contradictions.

**Container hosts without Farhelm.** B is right that Farhelm records their machine and account, so protection is
possible. But the plan excluded this case and the rule states it openly. On ordinary SSH hosts, a different machine
normally shows a different key, which SSH refuses.

#### What the user would still run into

- On a container host without Farhelm, templates keep working after the machine is replaced. Nothing fundamental
  requires it. Disabling them when the recorded machine changes would remove it. It is small because this is an unusual
  setup, and the user normally replaced the machine themselves.
- The suggested Tailscale name may belong to a machine that merely claims the old name. This is necessary, because
  Farhelm can't know which one I meant. The wording must ask me to check.

#### Doubts

Tailscale hosts don't get SSH's changed-key warning, so B's container case is somewhat stronger there. The maintainer
may have left the name hint out on purpose.

#### What changed

B persuaded me on the Tailscale hint. I had called it optional, but the update itself breaks these hosts and Q5 reopens
the same message. B's container case is a real gap, but too unusual for a new mechanism. C calls the rule a nit that
predates this plan. That's true, but it is tracked nowhere else and takes one sentence to fix.

Option: B Confidence: confident Limits: small

### Q7: B, first answer

#### As the user

I have a Linux machine that runs containers over SSH without Farhelm installed on it. After replacing that machine, I
reuse its address. I would expect the same protection for my saved container launches as on a machine where Farhelm is
installed.

Separately, after upgrading, a Tailscale host stops connecting. “Enter its node name” leaves me wondering what's wrong
with the name I've always used.

#### Decision

Extend the container protection to changes of machine or account on hosts without Farhelm installed. Also finish the
previously agreed Tailscale guidance by showing the assigned name or IP to consider when an old name stops matching.

#### Why

The report leaves hosts without Farhelm installed outside the adoption fix because they never offer Adopt. But Farhelm
already records the machine and account that own container storage, even on those hosts. When no resources remain, that
record can change. Use the old association to invalidate reusable choices before accepting the new one, including recent
setups and late completions from the old machine.

The earlier council decision explicitly promised replacement-name guidance. Today's unmatched-name message gives no
candidate. A reported hostname can help explain a possible rename without authorizing a connection.

The later address-change work and the stronger save for folder trust need no further change.

#### What the user would still run into

If no earlier machine record survives, Farhelm needs a fresh choice. If several machines could explain an old name, it
can show candidates but cannot safely pick one. Both limits follow from missing evidence.

#### Doubts

The right treatment of existing templates whose original machine was never recorded deserves a maintainer decision. A
one-time review is safer but could affect otherwise working shortcuts.

Option: B Confidence: unsure Limits: necessary

### Q7: B, final answer

#### As the user

I replace a Linux machine that runs containers over SSH without Farhelm installed. I keep its familiar address. I'd
expect Farhelm to notice that the machine changed before starting my saved container setup there.

After upgrading, I might also need to correct a Tailscale name. I want useful directions without being pointed
confidently at the wrong machine.

#### Decision

Protect saved container choices when Farhelm detects that the machine or account behind a container host has changed,
including hosts without Farhelm installed. Correct the written durability rule and improve the Tailscale guidance
alongside Q5.

#### Why

Farhelm already records which machine and account own container storage. When no resources remain, it can replace that
record. A confirmed change is meaningful evidence that the old template choice needs review, even without an Adopt
action. Disable affected templates and clear reusable setups at that transition.

The durability summary should explicitly exempt the stronger writes covered by `R-7D4YH`. This is a small correction
with no runtime change.

The earlier council decision promised useful replacement-name guidance. Explain where to find the assigned name or IP.
Show candidates when reliable evidence identifies them, without treating a machine's self-reported hostname as proof.

#### What the user would still run into

If Farhelm has no previous machine record, it cannot determine whether the destination changed. A one-time review could
cover legacy templates, at the cost of interrupting working setups. Likewise, an old Tailscale name alone cannot
reliably identify its intended replacement.

#### Doubts

Whether legacy templates warrant a one-time review remains unsettled.

#### What changed

A persuaded me to include the durability correction and narrow my proposed Tailscale hints. C's point about the
completed address-change work stands, but it doesn't address a detected change of machine behind an otherwise unchanged
address.

Option: B Confidence: unsure Limits: necessary

### Q7: C, first answer

#### As the user

All four protections from this plan now work as intended: guarded Replace no longer overwrites my defaults, adopting a
new machine disables its container templates and clears recent container setups, short Tailscale names use Tailscale's
assigned names, and turning off folder trust survives a power loss. The earlier Tailscale container-host rename dead end
has already been superseded by verified address changes. Beyond Q1–Q6, nothing else here gets in my way.

#### Decision

Nothing else needs to happen beyond Q1–Q6.

#### Why

All four commits (#6147, #6156, #6157, #6160), the report, and the superseding address-change commit (#6242) are
consistent and complete. #6242 already updated the container-host address refusal, `R-S6JK2`,
`releasing/changelog.d/tailscale-assigned-names.md`, and `TODO.md`. The `R-10W5P` summary wording is a pre-existing
internal spec nit whose code is right. The Manage hosts docs page will pick up disabled container templates on the next
docs refresh from `CONTRACT/` and the changelog fragment. The three silently-skipping install/uninstall tests noted in
landing checks are unrelated and already handled separately.

#### What the user would still run into

Two minor avoidable edges remain: (1) a container launch finishing from another client at the exact moment you Adopt its
container host can still put that host back into recent container setups and last-used container host (no template
starts anything, and a single desktop window already serializes Adopt behind launches; closing it would require checking
the place host's identity in `environment_history::record`, small); (2) if an entire tailnet changes domain name while a
container host has no recorded machine and account, the conditional Tailscale rename hint suggests renaming to its
current short name (harmless because it starts with "If" and claims nothing false, small).

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q7: C, final answer

#### As the user

I have a Linux server running containers over SSH without Farhelm installed on it. If that machine is replaced or its
account changes at the same address while no containers are running, I expect my saved container templates for it to
stop launching unasked—just like on a container host that has Farhelm installed. Beyond that and Q1–Q6, everything from
this work behaves cleanly; I wouldn't see a developer-rule fix directly, though keeping those rules accurate stops
future updates from weakening protections.

#### Decision

Do two small follow-ups beyond Q1–Q6: (1) disable a container host's templates and forget its recent container setups
whenever Farhelm observes a different machine or account on a container host without Farhelm installed; and (2) correct
the contradictory developer rule that says host-list changes may be lost in a power failure so it reflects that host
removals and withdrawn permissions are saved durably. Do not add Tailscale candidate-name hints to unmatched-name
errors.

#### Why

Checking `store/podman.rs` confirms Member B's finding: `claim_podman_place_with_twin` already tracks
`(machine_id, uid)` in `podman_place_claims` for every container host (including ones without Farhelm) and explicitly
detects `previous_moved` when the machine or account changes, yet silently overwrites the claim when no containers or
images remain. Reusing `park_container_templates` and `environment_history::forget_container_host` there (at FULL sync,
bumping the feed) closes that gap cheaply and consistently. On `R-10W5P`, `2026-12-24-wrong-written-rules.md` sets clear
precedent to fix contradictory written rules (one sentence pointing to `R-7D4YH`) so agents don't weaken safeguards. On
Tailscale hints, the maintainer explicitly excluded the council's additions in triage
(`2026-12-24-rare-secret-and-data-gaps.md`), and recommending a node's assigned name from its self-reported hostname
would let a hostile machine on the tailnet lure users through Farhelm's own error message.

#### What the user would still run into

If you manually edit the address of an unused container host without Farhelm, its old machine-and-account record is
cleared before the next check, so a different machine at the new address isn't flagged as changed (avoidable by
retaining the prior claim to compare, small since editing the address is your own action). An unmatched Tailscale host
still requires looking up its assigned name in Tailscale (avoidable, small, and safer than suggesting self-reported
matches). The rare two-client Adopt-during-launch recent-setup race and the conditional Tailscale hint on a
whole-tailnet domain rename also stay (small).

#### Doubts

None.

#### What changed

Changed from Option A to Option B after reviewing Members A and B and verifying both points in the repository. Member A
convinced me on `R-10W5P` based on the maintainer's `2026-12-24-wrong-written-rules.md` precedent. Member B convinced me
on container hosts without Farhelm after checking `store/podman.rs` showed Farhelm already detects `previous_moved` on
`podman_place_claims`, making the fix small and cohesive. I rejected Member B's Tailscale candidate-name hint because
the maintainer excluded it in triage and suggesting matches from self-reported hostnames creates a spoofing lure.

Option: B Confidence: confident Limits: small
