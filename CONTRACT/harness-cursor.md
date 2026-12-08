+++
kind = "harness"
scope = "Cursor: cursor-agent program, models, YOLO/Custom only, runs as Generic with no tracking or Resume"
+++

# Cursor

Cursor's launch choices and what Farhelm does not integrate for it. Cursor named starts and plain Restart are in the
sessions-restart part (R-XAP08).

## Summary

- R-WQSFF: Cursor is an agent type launched as `cursor-agent`, distinct from other tools that install `agent`.
- R-1F3HD: Cursor's model is optional; `auto`, `composer-2.5` and literal custom model IDs are supported. There is no
  effort selector.
- R-0TFT7: Cursor offers YOLO (default) and Custom permissions; YOLO adds `--force` and preserves explicit Cursor
  denies.
- R-9BQA6: Cursor uses generic activity status and has no conversation tracking, automatic Resume, configuration
  editing, hooks or instruction injection.
- R-HPYP7: The launcher states that Cursor tracking and Resume are unsupported; a Cursor session cannot be restarted,
  Replace starts it over, and Clone preserves its launch intent.
- R-K14V2: Cursor and OpenCode launches have no stored resume command and get no Restart with; Muse launches created
  before conversation tracking lack one until recreated.

## Rules

### R-WQSFF: The `cursor-agent` program

The command name `cursor-agent` is distinct from other tools that install a command called `agent`.

enforced_by: test:crates/farhelm-helm/src/launches.rs::cursor_launches_preserve_intent_without_conversation_integration

### R-1F3HD: Cursor models

enforced_by: test:crates/farhelm-helm/src/launches.rs::cursor_launches_preserve_intent_without_conversation_integration,
review

### R-0TFT7: Cursor permissions

enforced_by: test:crates/farhelm-helm/src/launches.rs::cursor_launches_preserve_intent_without_conversation_integration,
test:crates/farhelm-helm/src/launches.rs::a_saved_cursor_template_can_reset_to_explicit_yolo, review

### R-9BQA6: What Cursor does not integrate

enforced_by:
test:crates/farhelm-supervisor/src/agent_kind/mod.rs::helm_shaped_launches_get_the_restart_the_helm_composed_for,
test:crates/farhelm-helm/src/launches.rs::cursor_launches_preserve_intent_without_conversation_integration, review

### R-HPYP7: No Restart for Cursor

enforced_by:
test:crates/farhelm-supervisor/src/agent_kind/mod.rs::helm_shaped_launches_get_the_restart_the_helm_composed_for,
test:crates/farhelm-helm/src/launches.rs::cursor_launches_preserve_intent_without_conversation_integration, review

### R-K14V2: No stored resume command

Without a stored resume command these launches do not gain Restart with through the stored-resume-command path.

Accepted gap: Muse launches created before conversation tracking keep their missing resume command until recreated
(R-SWTV0).

enforced_by:
test:crates/farhelm-supervisor/src/agent_kind/mod.rs::helm_shaped_launches_get_the_restart_the_helm_composed_for,
test:crates/farhelm-helm/src/launches.rs::cursor_launches_preserve_intent_without_conversation_integration,
test:crates/farhelm-helm/src/launches.rs::older_muse_launches_keep_named_start_without_backfilling_resume, review
