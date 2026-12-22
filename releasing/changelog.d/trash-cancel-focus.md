---
kind: fixed
---

On macOS, canceling a "Delete all" question in the Trash dialog now returns keyboard focus right away to the button that had it. Before, if that was a single checkout's Delete button, focus landed elsewhere and jumped onto Delete a moment later, so pressing Enter could permanently delete that checkout.

The same applies to Retry and to a host's "Delete all on" button that was being refreshed while the question was open. A checkout's Delete or Retry also ignores a press made before the button has been shown as available. It was mostly a macOS problem because a click there does not move keyboard focus to the button. The plan's release note says "No release note needed."; this fragment exists because the change is a user-visible fix.
