# A model retry after applying a template can hide the loss of a separate permission choice

Reviewed commit: 1b949d508155d7d98eecada515f85df7a0d30950

## TLDR

Changing agents with a template can silently drop custom permissions if the model previously typed also forces a change
of effort. Only the effort message survives.

## Details

Review launch-6/l8 at 1b949d508155d7d98eecada515f85df7a0d30950

Source resolves the retry path. Under crates/gui/farhelm-gui/src, consider Codex with Custom flags and typed
gemini-4-carbon. launcher/model.rs:195-216 and launcher/view/model_field.rs:646-666 retain this other agent's ID as
unresolved. A template selecting Antigravity and Xhigh with no model can apply since the default offers the union but
Carbon omits Xhigh (crates/farhelm-helm/src/launches.rs:107-139 and crates/farhelm-proto/src/launcher.rs:110-132).
launcher/draft.rs:1015-1025 drops the flags and :2076-2099 explains the permission loss. launcher/view.rs:1607-1629 sets
the batch notice, then retries the retained text. view/model_field.rs:434-436,710-719 and draft.rs:984-992,1228-1236 now
clear Xhigh. The new effort notice wins the or, losing the permission sentence before presentation. R-N3XR3 requires
reporting surviving losses. Compute the final notice after retry or preserve unrelated sentences. Check the combined
result through the launcher rather than only templates/apply.rs.

Suggested bucket: other, missing explanation of a switch back to default permissions, no established increase in
permission. Confidence: confirmed conditional route by source, no execution. Discovery 2 verified
launcher/view/model_field.rs:317-328,591-601 retains refused text through blur and sync. launcher/view/search.rs:628-632
takes a template directly to apply_batch. templates/apply.rs:335-342 leaves model_set false for the agent and effort
template. crates/farhelm-proto/src/launcher.rs:171-178,621-635 clears Custom on switching and accepts the default-model
effort. No intervening selection or timing assumption is required.

Possible coverage: none
