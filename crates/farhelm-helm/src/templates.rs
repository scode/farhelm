//! The helm's launch templates API (R-HQ281). `GET /api/templates` lists
//! the catalog. PUT and DELETE take the name in the path or, for names
//! with separators, in the query (R-B39R9). `POST /api/template-rename`
//! takes both names in the body and is exclusive to the GUI.
//!
//! Templates belong to the helm, one catalog for every host it manages. The
//! helm checks a template's shape when storing it, including refusing a
//! retired agent type and a command template declaring an agent type no
//! command may declare (R-MDN9D). Older definitions are listed as stored
//! so the user can fix or delete them. Whether the other fields apply is decided
//! when it is applied, against the launcher as it is then
//! (`farhelm_proto::launcher::apply_template`). PUT and DELETE share
//! [`store_template`] and [`remove_template`] with the agent verbs. An agent's write
//! waits for the user's approval first, because a template can carry a
//! command line every host the helm manages may later run (R-XNJQT).

use std::sync::Arc;

use axum::extract::{Path as AxPath, Query, State};
use axum::response::{IntoResponse, Response};
use farhelm_proto::ErrorKind;
use farhelm_proto::launcher::{
    LaunchTemplate, RenameTemplateRequest, TemplateFields, check_new_template_name,
    check_template_shape,
};

use crate::{AppState, SupervisorError, http_error, store::RenameLaunchTemplateOutcome};

/// What `GET /api/templates` answers with.
#[derive(Debug, serde::Serialize)]
pub(crate) struct TemplatesView {
    pub(crate) templates: Vec<LaunchTemplate>,
}

/// `GET /api/templates` — every template, by name.
pub(crate) async fn list_templates(State(state): State<Arc<AppState>>) -> impl IntoResponse {
    match state.store.launch_templates().await {
        Ok(templates) => axum::Json(TemplatesView { templates }).into_response(),
        Err(error) => http_error(error),
    }
}

/// The template a write names in its query instead of its path. No new name
/// can hold a separator (R-G1759), but one an older helm stored or a
/// configuration import brought still has to be saved, renamed and deleted.
#[derive(Debug, serde::Deserialize)]
pub(crate) struct TemplateName {
    name: String,
}

/// `PUT /api/templates/{name}` — create the template named in the URL, or
/// replace it wholesale ([`put_named`]).
pub(crate) async fn put_template(
    State(state): State<Arc<AppState>>,
    AxPath(name): AxPath<String>,
    axum::Json(fields): axum::Json<TemplateFields>,
) -> Response {
    put_named(&state, name, fields).await
}

/// `PUT /api/templates?name=` — [`put_template`] for a stored name holding a
/// separator.
pub(crate) async fn put_template_by_query(
    State(state): State<Arc<AppState>>,
    Query(TemplateName { name }): Query<TemplateName>,
    axum::Json(fields): axum::Json<TemplateFields>,
) -> Response {
    put_named(&state, name, fields).await
}

/// Save the template a `PUT` names, by either form of the route.
///
/// The URL is the name's only authority, so a body cannot redirect a write
/// to another template. Last write wins (R-RDBA3).
async fn put_named(state: &Arc<AppState>, name: String, fields: TemplateFields) -> Response {
    match store_template(state, LaunchTemplate { name, fields }, Precondition::None).await {
        Ok(Some(template)) => axum::Json(template).into_response(),
        Ok(None) => unreachable!("an unconditional PUT has no precondition to fail"),
        Err(error) => http_error(error),
    }
}

/// Rename only an existing template and never replace another (R-HQ281).
/// Only the destination is a new name (R-Y9CTY). This HTTP-only path
/// relies on the router to own both commit and notification through
/// disconnects (R-S6GA7, R-448M9).
pub(crate) async fn rename_template(
    State(state): State<Arc<AppState>>,
    axum::Json(RenameTemplateRequest { from, to, fields }): axum::Json<RenameTemplateRequest>,
) -> Response {
    let refuse =
        |kind, message: &str| http_error(SupervisorError::helm(kind, message.into()).into());
    if from == to {
        return refuse(
            ErrorKind::InvalidRequest,
            "The new template name must be different from the current name.",
        );
    }
    if let Err(message) = check_new_template_name(&to) {
        return refuse(ErrorKind::InvalidRequest, &message);
    }
    let mut template = LaunchTemplate { name: to, fields };
    if let Err(error) = normalize_and_check_template(&mut template) {
        return http_error(error);
    }
    match state
        .store
        .rename_launch_template(from, template.name.clone(), template.fields.clone())
        .await
    {
        Ok(RenameLaunchTemplateOutcome::Renamed) => {
            state.manager.events().bump();
            axum::Json(template).into_response()
        }
        Ok(RenameLaunchTemplateOutcome::SourceNotFound) => refuse(
            ErrorKind::NotFound,
            "The original template no longer exists.",
        ),
        Ok(RenameLaunchTemplateOutcome::TargetExists) => refuse(
            ErrorKind::Conflict,
            "Another template already uses that name.",
        ),
        Err(error) => http_error(error),
    }
}

/// What a template write or delete requires of the template it replaces.
pub(crate) enum Precondition {
    /// Last write wins for the GUI's PUT and DELETE (R-RDBA3).
    None,
    /// The template of that name must still be exactly this (`None`: no
    /// template has the name). An agent's write verbs, which the user
    /// approved against what the card showed; checked in the same store
    /// transaction as the write, so another writer cannot land in between.
    Unchanged(Option<Box<TemplateFields>>),
    /// The agent's card also showed a shortcut move; the template and every
    /// binding must still match that card before one transaction changes both.
    UnchangedWithBindings {
        template: Option<Box<TemplateFields>>,
        expected: crate::store::TemplateBindings,
        desired: crate::store::TemplateBindings,
    },
}

/// PUT, rename and agent writes all store and return the same checked
/// shape (R-MDN9D, R-2ZF2Q, R-E1FN4). Only normalize the new fields.
/// An approval still compares against the raw stored definition.
fn normalize_and_check_template(template: &mut LaunchTemplate) -> anyhow::Result<()> {
    template.fields.workspace_trust = None;
    check_template_shape(template).map_err(|message| {
        anyhow::Error::new(crate::SupervisorError::helm(
            farhelm_proto::ErrorKind::InvalidRequest,
            message,
        ))
    })?;
    // Validate before erasing an explicit Base: a kind without a name must be
    // refused, while valid base templates retain the old stored JSON shape.
    template.fields.name_kind = template
        .fields
        .name_kind
        .filter(|kind| *kind == farhelm_proto::launcher::TemplateNameKind::Fixed);
    Ok(())
}

/// Create or replace for PUT and agent writes (R-QWZHF). Return the saved
/// definition, or `None` only if the agent's precondition no longer holds.
/// The write and its notification share a task even outside HTTP (R-PPPBX).
pub(crate) async fn store_template(
    state: &Arc<AppState>,
    mut template: LaunchTemplate,
    precondition: Precondition,
) -> anyhow::Result<Option<LaunchTemplate>> {
    normalize_and_check_template(&mut template)?;
    // Agent-relay callers do not pass through HTTP ownership. This shared
    // write-plus-announcement also preserves its JoinError-to-error mapping;
    // the router's panic-resuming task cannot replace it.
    let task_state = Arc::clone(state);
    tokio::spawn(async move {
        let saved = template.clone();
        let wrote = match precondition {
            Precondition::None => {
                task_state.store.put_launch_template(template).await?;
                true
            }
            Precondition::Unchanged(expected) => {
                task_state
                    .store
                    .put_launch_template_if(template, expected.map(|fields| *fields))
                    .await?
            }
            Precondition::UnchangedWithBindings {
                template: expected,
                expected: bindings,
                desired,
            } => {
                task_state
                    .store
                    .put_launch_template_with_bindings_if(
                        template,
                        expected.map(|fields| *fields),
                        bindings,
                        desired,
                    )
                    .await?
            }
        };
        if wrote {
            task_state.manager.events().bump();
        }
        Ok::<_, anyhow::Error>(wrote.then_some(saved))
    })
    .await
    .map_err(|error| anyhow::Error::new(error).context("template write task panicked"))?
}

/// `DELETE /api/templates/{name}` — remove a template ([`delete_named`]).
pub(crate) async fn delete_template(
    State(state): State<Arc<AppState>>,
    AxPath(name): AxPath<String>,
) -> Response {
    delete_named(&state, name).await
}

/// `DELETE /api/templates?name=` — [`delete_template`] for a stored name
/// holding a separator.
pub(crate) async fn delete_template_by_query(
    State(state): State<Arc<AppState>>,
    Query(TemplateName { name }): Query<TemplateName>,
) -> Response {
    delete_named(&state, name).await
}

/// Remove the template a `DELETE` names, by either form of the route. No
/// session records which templates made it (R-BHA7C), so nothing else
/// changes. A template that does not exist is the helm's not-found refusal.
async fn delete_named(state: &Arc<AppState>, name: String) -> Response {
    match remove_template(state, name, Precondition::None).await {
        Ok(true) => axum::Json(serde_json::json!({})).into_response(),
        Ok(false) => http_error(anyhow::Error::new(crate::SupervisorError::helm(
            farhelm_proto::ErrorKind::NotFound,
            "no template has that name".to_string(),
        ))),
        Err(error) => http_error(error),
    }
}

/// Remove the template named `name` and announce it; the shared delete path
/// for the GUI and `farhelm agent template delete`. Reports whether it
/// deleted, which is `false` when no template has the name or (under
/// [`Precondition::Unchanged`]) it is no longer the one expected; each
/// caller words its own refusal.
pub(crate) async fn remove_template(
    state: &Arc<AppState>,
    name: String,
    precondition: Precondition,
) -> anyhow::Result<bool> {
    // Keep the same independently owned operation for HTTP and agent callers,
    // including the task-panic error below rather than the router's unwind.
    let task_state = Arc::clone(state);
    tokio::spawn(async move {
        let deleted = match precondition {
            Precondition::None => task_state.store.delete_launch_template(name).await?,
            // An expectation of "absent" has nothing to delete.
            Precondition::Unchanged(None) => false,
            Precondition::Unchanged(Some(expected)) => {
                task_state
                    .store
                    .delete_launch_template_if(name, *expected)
                    .await?
            }
            Precondition::UnchangedWithBindings { .. } => {
                anyhow::bail!("binding expectations belong to template writes, not deletes")
            }
        };
        if deleted {
            task_state.manager.events().bump();
        }
        Ok::<_, anyhow::Error>(deleted)
    })
    .await
    .map_err(|error| anyhow::Error::new(error).context("template delete task panicked"))?
}

#[cfg(test)]
mod tests {
    use crate::rest_harness;
    use tower::ServiceExt;

    /// An old client can still submit a Cursor choice on either tab. Refusing
    /// that save must leave the definition and its shortcuts available for
    /// repair. Deleting an incompatible template must clear its bindings as usual.
    #[farhelm_testtrace::test]
    async fn saved_cursor_templates_stay_readable_until_repaired_or_deleted() {
        check_retired_templates("cursor", "Cursor").await;
    }

    /// A change of Grok version needs an explicit selection even when the
    /// command happens to work on both versions. Keep shortcuts intact on a
    /// refused save and remove only the deleted template's bindings.
    #[farhelm_testtrace::test]
    async fn saved_grok_templates_stay_readable_until_repaired_or_deleted() {
        check_retired_templates("grok", "Grok (old)").await;
    }

    /// Seed both launch kinds below the write check so the test exercises
    /// the same read and repair paths as an upgraded helm.
    async fn check_retired_templates(word: &str, label: &str) {
        use crate::store::TemplateBindings;
        use axum::http::StatusCode;
        use serde_json::json;

        let harness = rest_harness::idle_helm().await;
        let agent = json!({"kind":"agent", "agent":word, "permissions":null});
        let command = json!({
            "kind":"command", "agent":word, "command":"tool {farhelm_args}", "yolo":false
        });
        let stored = json!([
            {"name":"launch", "fields":agent},
            {"name":"tool", "fields":command},
        ]);
        for template in stored.as_array().unwrap() {
            harness
                .store
                .put_launch_template(serde_json::from_value(template.clone()).unwrap())
                .await
                .unwrap();
        }
        harness
            .store
            .update_preferences(
                serde_json::from_value(json!({
                    "quick_launch_template":"tool", "template_shortcuts":{"1":"launch","2":"tool"}
                }))
                .unwrap(),
            )
            .await
            .unwrap();
        let bindings =
            TemplateBindings::from_preferences(&harness.store.preferences().await.unwrap());
        assert_eq!(bindings.quick_launch.as_deref(), Some("tool"));
        assert_eq!(bindings.keys["1"], "launch");
        assert_eq!(bindings.keys["2"], "tool");
        let (status, listed) = request(&harness, "GET", "/api/templates", None).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(listed["templates"], stored);

        for (path, mut edit) in [
            ("/api/templates/launch", agent),
            ("/api/templates/tool", command),
        ] {
            edit["name"] = json!("edited");
            let (status, body) = request(&harness, "PUT", path, Some(edit)).await;
            assert_eq!(status, StatusCode::BAD_REQUEST, "{body}");
            let reason = body.to_string();
            assert!(
                reason.contains(label) && reason.contains("agent type"),
                "{reason}"
            );
        }
        let (_, after) = request(&harness, "GET", "/api/templates", None).await;
        assert_eq!(after, listed);
        assert_eq!(
            TemplateBindings::from_preferences(&harness.store.preferences().await.unwrap()),
            bindings
        );

        let repaired = json!({"kind":"agent", "agent":"claude", "permissions":null});
        let (status, body) = request(
            &harness,
            "PUT",
            "/api/templates/launch",
            Some(repaired.clone()),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{body}");
        assert_eq!(body["fields"], repaired);
        let (status, body) = request(&harness, "DELETE", "/api/templates/tool", None).await;
        assert_eq!(status, StatusCode::OK, "{body}");
        let (_, after) = request(&harness, "GET", "/api/templates", None).await;
        assert_eq!(
            after["templates"],
            json!([{"name":"launch","fields":repaired}])
        );
        let remaining = harness.store.preferences().await.unwrap();
        assert_eq!(remaining.quick_launch_template, None);
        assert_eq!(
            remaining.template_shortcuts,
            std::collections::BTreeMap::from([("1".into(), "launch".into())])
        );
    }

    /// Base keeps the pre-feature stored shape, including after an explicit
    /// agent edit back from Fixed. The PUT reply must match storage so the
    /// editor does not report a just-saved definition as unsaved.
    #[farhelm_testtrace::test]
    async fn template_name_base_is_absent_in_reply_and_storage() {
        let harness = rest_harness::idle_helm().await;
        for kind in [Some("fixed"), Some("base"), None] {
            let mut fields = serde_json::json!({"name":"review"});
            if let Some(kind) = kind {
                fields["name_kind"] = serde_json::json!(kind);
            }
            let (status, body) =
                request(&harness, "PUT", "/api/templates/review", Some(fields)).await;
            assert_eq!(status, axum::http::StatusCode::OK, "{body}");
            let expected = if kind == Some("fixed") {
                serde_json::json!({"name":"review", "name_kind":"fixed"})
            } else {
                serde_json::json!({"name":"review"})
            };
            assert_eq!(body["fields"], expected);
            let stored = harness.store.launch_templates().await.unwrap();
            assert_eq!(serde_json::to_value(&stored[0].fields).unwrap(), expected);
        }
        for kind in ["base", "fixed"] {
            let (status, _) = request(
                &harness,
                "PUT",
                "/api/templates/orphan",
                Some(serde_json::json!({"name_kind":kind})),
            )
            .await;
            assert_eq!(status, axum::http::StatusCode::BAD_REQUEST);
        }
    }

    /// Partial templates may supply either command before the rest of the
    /// launch is known. A refused placement must not replace a saved template.
    #[farhelm_testtrace::test]
    async fn template_put_refuses_bad_placeholder_placement_without_writing() {
        use axum::http::StatusCode;
        use serde_json::json;

        let harness = rest_harness::idle_helm().await;
        let path = "/api/templates/partial";
        let fields =
            json!({"command": "tool {farhelm_args}", "resume_command": "tool {conversation}"});
        let (status, saved) = request(&harness, "PUT", path, Some(fields.clone())).await;
        assert_eq!(status, StatusCode::OK, "{saved}");
        assert_eq!(saved["fields"], fields);
        let saved =
            serde_json::from_value::<farhelm_proto::launcher::LaunchTemplate>(saved).unwrap();
        assert_eq!(
            harness.store.launch_templates().await.unwrap().as_slice(),
            std::slice::from_ref(&saved)
        );

        for (key, label) in [
            ("command", "launch command"),
            ("resume_command", "resume command"),
        ] {
            for invalid in ["tool '{cwd}'", "tool --dir={cwd}"] {
                let mut rejected = fields.clone();
                rejected[key] = json!(invalid);
                let (status, body) = request(&harness, "PUT", path, Some(rejected)).await;
                assert_eq!(status, StatusCode::BAD_REQUEST, "{body}");
                assert!(body.to_string().contains(label), "{body}");
                assert_eq!(
                    harness.store.launch_templates().await.unwrap().as_slice(),
                    std::slice::from_ref(&saved)
                );
            }
        }
    }

    /// Why: a command template declaring a shell or a directly integrated agent can never be applied, and the helm
    /// used to store one anyway, so every later use failed (R-MDN9D). Upgraded helms still hold such rows, which must
    /// stay readable so the editor can repair or delete them (R-7J8AC). Specified: `GET /api/templates` returns a
    /// stored Command template declaring Antigravity (Farhelm) as stored; a `PUT` saving that shape, or one whose
    /// command field alone makes it a command template with a shell, is refused with application's reason and writes
    /// nothing; a `PUT` that changes the agent to one a command may declare repairs it.
    #[farhelm_testtrace::test]
    async fn template_put_refuses_an_undeclarable_command_agent_without_writing() {
        use axum::http::StatusCode;
        use serde_json::json;

        let harness = rest_harness::idle_helm().await;
        let path = "/api/templates/acp";
        let legacy: farhelm_proto::launcher::LaunchTemplate = serde_json::from_value(json!({
            "name": "acp",
            "fields": {"kind": "command", "agent": "antigravity-acp", "command": "agy {farhelm_args}", "yolo": true},
        }))
        .unwrap();
        harness
            .store
            .put_launch_template(legacy.clone())
            .await
            .unwrap();
        let (status, body) = request(&harness, "GET", "/api/templates", None).await;
        assert_eq!(status, StatusCode::OK, "{body}");
        assert_eq!(body["templates"], json!([legacy]));

        for (fields, reason) in [
            (
                json!({"kind": "command", "agent": "antigravity-acp", "command": "agy {farhelm_args}", "yolo": true}),
                "Antigravity (Farhelm) runs only as an agent launch. Choose it on the Agent tab.",
            ),
            (
                json!({"agent": "bash", "command": "bash"}),
                "Bash and Zsh are shell session types. Choose one on the Agent tab.",
            ),
        ] {
            let (status, body) = request(&harness, "PUT", path, Some(fields)).await;
            assert_eq!(status, StatusCode::BAD_REQUEST, "{body}");
            assert!(body.to_string().contains(reason), "{body}");
            assert_eq!(
                harness.store.launch_templates().await.unwrap().as_slice(),
                std::slice::from_ref(&legacy)
            );
        }

        let repaired = json!({"kind": "command", "agent": "antigravity", "command": "agy {farhelm_args}", "yolo": true});
        let (status, body) = request(&harness, "PUT", path, Some(repaired.clone())).await;
        assert_eq!(status, StatusCode::OK, "{body}");
        assert_eq!(body["fields"], repaired);
    }

    /// The save rule applies to new writes. A row saved before it must still
    /// reach the editor with enough information to repair or delete it.
    #[farhelm_testtrace::test]
    async fn template_get_returns_a_legacy_quoted_placeholder_as_stored() {
        let harness = rest_harness::idle_helm().await;
        let legacy = farhelm_proto::launcher::LaunchTemplate {
            name: "legacy".into(),
            fields: farhelm_proto::launcher::TemplateFields {
                command: Some("tool '{cwd}'".into()),
                ..Default::default()
            },
        };
        harness
            .store
            .put_launch_template(legacy.clone())
            .await
            .unwrap();
        let (status, body) = request(&harness, "GET", "/api/templates", None).await;
        assert_eq!(status, axum::http::StatusCode::OK, "{body}");
        assert_eq!(body["templates"], serde_json::json!([legacy]));
    }

    /// A GUI or old client's whole-template PUT still accepts true, false and
    /// null, but neither its reply nor persisted definition may revive trust.
    #[farhelm_testtrace::test]
    async fn template_saves_drop_legacy_trust_from_reply_and_storage() {
        let harness = rest_harness::idle_helm().await;
        for trust in [
            serde_json::json!(true),
            serde_json::json!(false),
            serde_json::Value::Null,
        ] {
            let fields = serde_json::json!({"kind":"command","command":"echo review","yolo":false,"workspace_trust":trust});
            let parsed: farhelm_proto::launcher::TemplateFields =
                serde_json::from_value(fields.clone()).unwrap();
            assert_eq!(parsed.workspace_trust, Some(trust.as_bool()));
            let (status, body) =
                request(&harness, "PUT", "/api/templates/old-client", Some(fields)).await;
            assert_eq!(status, axum::http::StatusCode::OK, "{body}");
            let expected =
                serde_json::json!({"kind":"command","command":"echo review","yolo":false});
            assert_eq!(body["fields"], expected);
            let stored = harness.store.launch_templates().await.unwrap();
            assert_eq!(serde_json::to_value(&stored[0].fields).unwrap(), expected);
        }
    }

    /// Approval preconditions describe raw historical data. Normalizing that
    /// expectation would either refuse a legitimate edit or overlook a change
    /// made while approval waited; only the replacement loses retired trust.
    #[farhelm_testtrace::test]
    async fn conditional_template_save_keeps_raw_legacy_precondition() {
        use farhelm_proto::launcher::{LaunchTemplate, TemplateFields};
        let harness = rest_harness::idle_helm().await;
        for trust in [
            serde_json::json!(true),
            serde_json::json!(false),
            serde_json::Value::Null,
        ] {
            let old: TemplateFields = serde_json::from_value(
                serde_json::json!({"command":"echo old","yolo":false,"workspace_trust":trust}),
            )
            .unwrap();
            harness
                .store
                .put_launch_template(LaunchTemplate {
                    name: "legacy".into(),
                    fields: old.clone(),
                })
                .await
                .unwrap();
            assert_eq!(
                harness.store.launch_templates().await.unwrap()[0].fields,
                old,
                "premise: stored legacy definition still carries trust"
            );
            let replacement = LaunchTemplate {
                name: "legacy".into(),
                fields: TemplateFields {
                    name: Some("review".into()),
                    ..old.clone()
                },
            };
            let mut stale = old.clone();
            stale.workspace_trust = None;
            assert!(
                super::store_template(
                    &harness.state,
                    replacement.clone(),
                    super::Precondition::Unchanged(Some(Box::new(stale)))
                )
                .await
                .unwrap()
                .is_none(),
                "a precondition differing only in retired trust is still stale"
            );
            assert_eq!(
                harness.store.launch_templates().await.unwrap()[0].fields,
                old
            );
            let saved = super::store_template(
                &harness.state,
                replacement,
                super::Precondition::Unchanged(Some(Box::new(old))),
            )
            .await
            .unwrap()
            .expect("the original approval still matches");
            let stored = harness.store.launch_templates().await.unwrap();
            assert_eq!(stored[0], saved);
            assert_eq!(stored[0].fields.workspace_trust, None);
            assert_eq!(stored[0].fields.name.as_deref(), Some("review"));
            assert_eq!(stored[0].fields.command.as_deref(), Some("echo old"));
        }
    }

    /// A rename saves the draft, including explicit resets, with the same
    /// normalization as PUT. Old names need no path encoding (R-HQ281).
    #[farhelm_testtrace::test]
    async fn template_rename_saves_the_normalized_draft_even_from_a_legacy_name() {
        use axum::http::StatusCode;
        use serde_json::json;

        let harness = rest_harness::idle_helm().await;
        for from in ["ordinary", "web/api", "web\\api", "web api"] {
            let old = super::LaunchTemplate {
                name: from.into(),
                fields: Default::default(),
            };
            harness
                .store
                .put_launch_template(old.clone())
                .await
                .unwrap();
            assert_eq!(harness.store.launch_templates().await.unwrap(), [old]);
            let body = json!({
                "from": from,
                "to": "web-api",
                "fields": {
                    "name": "review",
                    "name_kind": "base",
                    "workspace_trust": true,
                    "model": null
                }
            });
            let (status, saved) =
                request(&harness, "POST", "/api/template-rename", Some(body)).await;
            assert_eq!(status, StatusCode::OK, "{saved}");
            assert_eq!(
                saved,
                json!({"name":"web-api","fields":{"name":"review","model":null}})
            );
            let (_, listed) = request(&harness, "GET", "/api/templates", None).await;
            assert_eq!(listed["templates"], json!([saved]));
            assert!(
                harness
                    .store
                    .delete_launch_template("web-api".into())
                    .await
                    .unwrap()
            );
        }
    }

    /// The GUI can have stale data or send invalid fields. Refuse the
    /// entire rename before it changes either name (R-HQ281, R-Y9CTY).
    #[farhelm_testtrace::test]
    async fn template_rename_refuses_invalid_requests_and_stale_names() {
        use axum::http::StatusCode;
        use serde_json::json;

        let harness = rest_harness::idle_helm().await;
        for name in ["old", "other"] {
            let (status, _) = request(
                &harness,
                "PUT",
                &format!("/api/templates/{name}"),
                Some(json!({"prompt":name})),
            )
            .await;
            assert_eq!(status, StatusCode::OK);
        }
        let rows = harness.store.launch_templates().await.unwrap();
        assert_eq!(
            rows.iter().map(|t| t.name.as_str()).collect::<Vec<_>>(),
            ["old", "other"]
        );
        for (from, to, fields, expected) in [
            ("old", "old", json!({}), StatusCode::BAD_REQUEST),
            ("old", "bad name", json!({}), StatusCode::BAD_REQUEST),
            ("old", "web/api", json!({}), StatusCode::BAD_REQUEST),
            ("old", "web\\api", json!({}), StatusCode::BAD_REQUEST),
            (
                "old",
                "new",
                json!({"name_kind":"base"}),
                StatusCode::BAD_REQUEST,
            ),
            (
                "old",
                "new",
                json!({"command":"tool '{cwd}'"}),
                StatusCode::BAD_REQUEST,
            ),
            (
                "old",
                "new",
                json!({"agent":"cursor"}),
                StatusCode::BAD_REQUEST,
            ),
            ("missing", "new", json!({}), StatusCode::NOT_FOUND),
            ("old", "other", json!({}), StatusCode::CONFLICT),
        ] {
            let body = json!({"from":from,"to":to,"fields":fields});
            let (status, reason) =
                request(&harness, "POST", "/api/template-rename", Some(body.clone())).await;
            assert_eq!(status, expected, "{body} returned {reason}");
            if status == StatusCode::NOT_FOUND {
                assert_eq!(reason, "The original template no longer exists.");
            } else if status == StatusCode::CONFLICT {
                assert_eq!(reason, "Another template already uses that name.");
            }
            assert_eq!(harness.store.launch_templates().await.unwrap(), rows);
        }
        let unknown = json!({"from":"old","to":"new","fields":{}, "unexpected":true});
        let (status, reason) =
            request(&harness, "POST", "/api/template-rename", Some(unknown)).await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{reason}");
        assert_eq!(harness.store.launch_templates().await.unwrap(), rows);
    }

    /// A literal action under /api/templates would shadow an ordinary
    /// template named "rename" and turn its PUT and DELETE into 405s.
    #[farhelm_testtrace::test]
    async fn template_rename_leaves_the_name_rename_usable() {
        use axum::http::StatusCode;
        let harness = rest_harness::idle_helm().await;
        let path = "/api/templates/rename";
        let (status, saved) = request(&harness, "PUT", path, Some(serde_json::json!({}))).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(saved["name"], "rename");
        assert_eq!(
            harness.store.launch_templates().await.unwrap()[0].name,
            "rename"
        );
        let (status, _) = request(&harness, "DELETE", path, None).await;
        assert_eq!(status, StatusCode::OK);
        assert!(harness.store.launch_templates().await.unwrap().is_empty());
    }

    /// One request against the real router: its status and JSON body.
    async fn request(
        harness: &rest_harness::Harness,
        method: &str,
        uri: &str,
        body: Option<serde_json::Value>,
    ) -> (axum::http::StatusCode, serde_json::Value) {
        let builder = axum::http::Request::builder()
            .method(method)
            .uri(uri)
            .header("host", "127.0.0.1:7433")
            .header("content-type", "application/json");
        let request = builder
            .body(axum::body::Body::from(
                body.map(|body| body.to_string()).unwrap_or_default(),
            ))
            .unwrap();
        let response = harness.router().oneshot(request).await.unwrap();
        let status = response.status();
        let bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
            .await
            .unwrap();
        let value = serde_json::from_slice(&bytes)
            .unwrap_or_else(|_| serde_json::Value::String(String::from_utf8_lossy(&bytes).into()));
        (status, value)
    }

    /// Spec: templates are created and replaced by name with PUT (last write
    /// wins), listed by name, and deleted by name, a missing one answering
    /// 404; the stored fields come back exactly, `null` included.
    ///
    /// Why: this is the whole storage contract R-G1759 and R-RDBA3 give templates
    /// (unique names, last-write-wins edits), and the absent-versus-`null`
    /// distinction is what lets a template reset a choice, so it must
    /// survive the round trip through the database.
    #[farhelm_testtrace::test]
    async fn templates_are_put_listed_and_deleted_by_name() {
        check_put_list_delete("my-codex", "/api/templates/my-codex").await;
    }

    /// Why: a template stored under a name holding a separator could be
    /// neither changed nor deleted from the app, because the UI channel
    /// refuses such a name in a path. Specified: with the name in the query,
    /// both writes behave as they do with it in the path (R-HQ281), and one
    /// without a name is refused.
    #[farhelm_testtrace::test]
    async fn a_name_with_a_separator_is_put_listed_and_deleted_by_query() {
        check_put_list_delete("web/api", "/api/templates?name=web%2Fapi").await;
        check_put_list_delete("web\\api", "/api/templates?name=web%5Capi").await;

        let harness = rest_harness::idle_helm().await;
        for (method, body) in [("PUT", Some(serde_json::json!({}))), ("DELETE", None)] {
            let (status, body) = request(&harness, method, "/api/templates", body).await;
            assert_eq!(status, axum::http::StatusCode::BAD_REQUEST, "{body}");
        }
    }

    /// Put the template `name` at `path` twice, list it, delete it twice.
    async fn check_put_list_delete(name: &str, path: &str) {
        let harness = rest_harness::idle_helm().await;
        let fields = serde_json::json!({"kind": "agent", "agent": "codex", "model": null});
        let (status, body) = request(&harness, "PUT", path, Some(fields.clone())).await;
        assert_eq!(status, axum::http::StatusCode::OK, "{body}");
        assert_eq!(body, serde_json::json!({"name": name, "fields": fields}));
        let (status, _) = request(
            &harness,
            "PUT",
            path,
            Some(serde_json::json!({"effort": "high"})),
        )
        .await;
        assert_eq!(status, axum::http::StatusCode::OK);
        let (status, body) = request(&harness, "GET", "/api/templates", None).await;
        assert_eq!(status, axum::http::StatusCode::OK);
        assert_eq!(
            body["templates"],
            serde_json::json!([{"name": name, "fields": {"effort": "high"}}]),
            "a second PUT replaces the template wholesale"
        );
        let (status, _) = request(&harness, "DELETE", path, None).await;
        assert_eq!(status, axum::http::StatusCode::OK);
        let (status, _) = request(&harness, "DELETE", path, None).await;
        assert_eq!(status, axum::http::StatusCode::NOT_FOUND);
        let (_, body) = request(&harness, "GET", "/api/templates", None).await;
        assert_eq!(body["templates"], serde_json::json!([]));
    }

    /// Spec: a write with an unusable name or an unknown field is refused and
    /// stores nothing.
    ///
    /// Why: names are matched exactly by `tl:` and `--template`, so one with
    /// surrounding spaces could never be typed back; and an unknown field (a
    /// misspelling) silently dropped would store a template that does less
    /// than its author wrote.
    #[farhelm_testtrace::test]
    async fn a_template_write_with_a_bad_name_or_field_is_refused() {
        let harness = rest_harness::idle_helm().await;
        let (status, body) = request(
            &harness,
            "PUT",
            "/api/templates/%20padded",
            Some(serde_json::json!({})),
        )
        .await;
        assert_eq!(status, axum::http::StatusCode::BAD_REQUEST, "{body}");
        let (status, _) = request(
            &harness,
            "PUT",
            "/api/templates/misspelled",
            Some(serde_json::json!({"modle": "x"})),
        )
        .await;
        assert!(status.is_client_error(), "{status}");
        let (_, body) = request(&harness, "GET", "/api/templates", None).await;
        assert_eq!(body["templates"], serde_json::json!([]));
    }

    /// The shared save boundary must refuse unsafe command bytes before any
    /// persistence. Both fields are checked through the real HTTP route, and
    /// refusal leaves the catalog empty rather than storing a partial edit.
    #[farhelm_testtrace::test]
    async fn template_writes_refuse_hidden_command_characters_without_storing() {
        let harness = rest_harness::idle_helm().await;
        let (_, before) = request(&harness, "GET", "/api/templates", None).await;
        assert_eq!(before["templates"], serde_json::json!([]));
        for (key, label) in [
            ("command", "launch command"),
            ("resume_command", "resume command"),
        ] {
            for command in ["echo 'first\nsecond'", "tool \u{200B}hidden"] {
                let (status, body) = request(
                    &harness,
                    "PUT",
                    "/api/templates/unsafe",
                    Some(serde_json::json!({key: command})),
                )
                .await;
                assert_eq!(status, axum::http::StatusCode::BAD_REQUEST, "{body}");
                assert!(body.as_str().unwrap().contains(label), "{body}");
            }
        }
        let (_, after) = request(&harness, "GET", "/api/templates", None).await;
        assert_eq!(after["templates"], before["templates"]);
    }
}
