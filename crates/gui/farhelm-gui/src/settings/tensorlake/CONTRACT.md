+++
summary = "Settings → Tensorlake: API key account context, Farhelm's Tensorlake SSH key, and the leftover-sandbox list."
depends = ["crates/farhelm-helm-client","crates/farhelm-proto","crates/farhelm-proto/src/gui_api","crates/gui/farhelm-gui/src/components","crates/gui/farhelm-gui/src/focus","crates/gui/farhelm-gui/src/hosts","crates/gui/farhelm-gui/src/layers","crates/gui/farhelm-gui/src/prompt","crates/gui/farhelm-gui/src/session_list","crates/gui/farhelm-gui/src/settings/credentials","crates/gui/farhelm-gui/src/store"]
wire_depends = ["crates/farhelm-helm/src/credentials","crates/farhelm-helm/src/tensorlake","crates/farhelm-helm/src/ui_channel"]
implements = ["tensorlake-hosts","environments-credentials","environments-recipes","security","settings-and-preferences","keyboard-focus","desktop-chrome-and-ui"]
implements_rules = ["R-AM9XZ","R-NV79D","R-G9KB0","R-MSEN9","R-AHFM9"]

[[owns]]
path = "crates/gui/farhelm-gui/src/settings/tensorlake.rs"
tag = "permanent"
reason = "module file beside its directory"

[[owns]]
path = "crates/gui/farhelm-gui/src/settings/tensorlake_key.rs"
tag = "move"
reason = "shared Tensorlake API key context and editor; belongs with settings/tensorlake"

[[owns]]
path = "crates/gui/farhelm-gui/src/settings/tensorlake_key_tests.rs"
tag = "move"
reason = "tests of the check and question before a key save; belongs with settings/tensorlake"

[[owns]]
path = "crates/gui/farhelm-gui/src/settings/tensorlake_sandboxes.rs"
tag = "move"
reason = "leftover Tensorlake sandboxes list; belongs with settings/tensorlake"

[[owns]]
path = "crates/gui/farhelm-gui/src/settings/tensorlake_ssh_key.rs"
tag = "move"
reason = "Farhelm Tensorlake SSH key controls; belongs with settings/tensorlake"

[[owns]]
path = "crates/gui/farhelm-gui/src/settings/tensorlake_tests.rs"
tag = "move"
reason = "Tensorlake settings tests; belongs with settings/tensorlake"

[[owns]]
path = "crates/gui/farhelm-gui/src/settings/tensorlake_sandbox_tests.rs"
tag = "move"
reason = "leftover-sandbox list tests; belongs with settings/tensorlake"
+++

# Settings Tensorlake: contract

What Settings and Credentials rely on from the Tensorlake key form and the leftover-sandbox list.

## Summary

- R-VB603: The leftover-sandbox list keeps the last successful discovery, the current cleanup snapshot, a local-time
  "checked HH:MM", and a failed Delete's reason until a read after the one its own answer starts has a successful
  discovery and lists the sandbox neither there nor in cleanup (other ends in detail). While a confirmed Delete or Retry
  cleanup is out, its row's busy button shows Deleting… until a read shows its cleanup running (Cleaning up…, R-JGA4K).
- R-J1A8Q: With a saved Tensorlake key the leftover-sandbox list stays drawn when empty, with Refresh beside the
  heading, unavailable while a Delete is out.
- R-R2Y93: A successful Tensorlake key Test does not reread the leftover-sandbox list, whether the list was healthy or
  failed; a key saved or a failure fixed elsewhere shows after Refresh or reopening Settings.

## Rules

### R-VB603: What the leftover-sandbox list keeps

Beyond R-NQXPW: The list (`crates/gui/farhelm-gui/src/settings/tensorlake_sandboxes.rs`) keeps the last successful
discovery, the current cleanup snapshot, and a "checked HH:MM" time in the viewer's local time. A failed or slow
Delete's reason stays while the sandbox is listed, its running or failed cleanup included, and after a failed discovery.
The read that the Delete's own answer starts never ends it, so that it can be read. It goes once a later read's
discovery succeeds and the sandbox is neither in it nor in the cleanup snapshot, when the next Delete is asked, when the
key changes, or when Settings closes. While a confirmed Delete or Retry cleanup is out, its row's busy button shows
Deleting… until a read shows its cleanup running (Cleaning up…, R-JGA4K).

enforced_by:
test:crates/gui/farhelm-gui/src/settings/tensorlake_sandbox_tests.rs::a_running_cleanup_takes_over_while_retry_is_out,
test:crates/gui/farhelm-gui/src/settings/tensorlake_sandbox_tests.rs::rows_show_their_state_and_cleanup,
test:crates/gui/farhelm-gui/src/settings/tensorlake_sandbox_tests.rs::a_failed_deletes_reason_stays_until_a_later_read_shows_the_sandbox_gone,
test:crates/gui/farhelm-gui/src/settings/tensorlake_sandbox_tests.rs::a_saved_key_reads_the_list_which_says_when_it_found_none,
review

### R-J1A8Q: The list stays drawn with a saved key

Refines R-R0GSG.

enforced_by:
test:crates/gui/farhelm-gui/src/settings/tensorlake_sandbox_tests.rs::a_saved_key_reads_the_list_which_says_when_it_found_none

### R-R2Y93: A key Test does not reread the leftover-sandbox list

enforced_by: review
