//! `GET`/`PUT /api/preferences` — the one client preference the helm
//! remembers for every client (R-0SDB4): the chosen list order,
//! last-selected session and bounded visit history, compact-row choice, and the remembered
//! permissions choice of successful structured launches, per-agent trust-hint dismissals,
//! host confirmation choices, terminal web-link ownership, quick-launch template,
//! number-key bindings, welcome dismissal, upgrade highlights, tunnel consent, desktop download-opening
//! types, voice dictation choices, and contact reused after successful feedback. It also holds the
//! settings the old app kept per device: appearance, sidebar width, host rail
//! expansion, the three status-sound switches and terminal text size. The
//! maintainer decided on 2026-11-13 that these are shared helm preferences in
//! the new desktop app, starting unset (nothing is carried over from the old
//! app's per-device storage), so the old "remembered per device" wording
//! became shared-preference rules (R-4CR8M and R-XJ4F9 among them).
//! The helm updates eligible remote hosts by default. A saved `false` stops new
//! automatic starts, and committing any change to the choice wakes the listener.
//! The idle timeout for billed environments has a separate Off value
//! (zero). An unset timeout means 30 minutes. Its edits also wake the helm.
//!
//! The helm holds this rather than each client, and that is the whole
//! design: no client persists its own copy, so the window opens in the same
//! order and on the same session after a relaunch, and the value lives in
//! `helm.db` instead of in whichever client last wrote it. The window is
//! pushed the row over the UI channel; every writer sends a sparse patch on
//! change; a field a patch leaves out is untouched, and an explicit `null`
//! clears one. Selection writes also prepend that full reference to the
//! helm-owned history; null clears both. Clients never send a history field
//! or a second visit request. Tunnel consent is also an active-resource
//! boundary: only true enables new listeners, and an acknowledged
//! false/null write closes listeners and their accepted relays. That
//! transaction survives a disconnected HTTP caller.
//!
//! The remembered permission is an exception to "every client writes its own
//! choice": no shipped client ever PUTs it. It is written only by the helm
//! itself, as a side effect of a successful user-initiated structured
//! launch (`store::HelmStore::record_create_history_with_destination`), which is
//! what makes it a fact every client and the spawn path agree on rather
//! than a choice any one client claims happened. The route still accepts
//! it on `PUT` for wire uniformity with the client-declared fields (and so a
//! test fixture can plant a value directly). The permissions word is validated.
//! The retired workspace-trust field still decodes for older clients but is
//! ignored: only managed-checkout Settings can supply a new launch's trust.
//!
//! ## What the handlers check, and what they leave alone
//!
//! `list_sort` is validated against the same vocabulary `GET
//! /api/sessions?sort=` accepts ([`store::parse_sort_key`]), for the same
//! reason that route refuses an unknown word: a preference the list read
//! would then 400 on is a list that fails to load until somebody finds
//! the stored word, and refusing it at the write is the cheap place.
//! `remembered_permissions` gets the identical treatment against its own
//! smaller vocabulary ([`store::is_known_remembered_permissions_word`]).
//! Terminal link ownership similarly has three known words; unknown writes
//! refuse the patch, while null restores default interception. Appearance
//! works the same way with its own three words. Sidebar width and terminal
//! text size are refused outside their ranges
//! ([`farhelm_proto::ui_channel::SIDEBAR_WIDTH_RANGE`] and
//! [`farhelm_proto::ui_channel::TERMINAL_TEXT_SIZE_RANGE`]) instead of being
//! clamped, so a client sending a wrong value sees its save fail.
//! `last_selected` is NOT checked against the fleet — a session can be
//! deleted after the write, so the reader has to tolerate a stale id
//! regardless (the UI skips absent history entries when choosing), and
//! a check here would only turn a race into a spurious refusal — but it IS
//! checked as a full [`farhelm_proto::SessionRef`]. A bare ID has no host
//! entry provenance and cannot be a selection in the public list. Syntax
//! validation also bounds the shared value without requiring a session to
//! exist at the instant this client writes it.
//! Feedback contact uses the feedback submission's code-point cap. Refusals
//! must never echo it, since clients log preference-write errors.
//!
//! The route sits inside the ordinary protected group with nothing special
//! about it. The helm refuses any request that carries an `Origin` header,
//! so no browser page can reach it.

use crate::store::{self, PreferencePatch};
use crate::{AppState, SupervisorError, http_error};
use axum::extract::State;
use axum::response::IntoResponse;
use farhelm_proto::feedback::FEEDBACK_CONTACT_MAX_CHARS;
use farhelm_proto::ui_channel::{SIDEBAR_WIDTH_RANGE, TERMINAL_TEXT_SIZE_RANGE};
use farhelm_proto::voice::{VoiceInputDeviceUid, VoicePreamble, VoiceShortcut};
use farhelm_proto::{ErrorKind, SessionRef};
use std::sync::Arc;

/// `GET /api/preferences` — current preferences, with unset and retired fields omitted.
///
/// Unset choices use the client defaults. An empty row is valid, while a new
/// release installation already has its upgrade highlights baseline.
pub(crate) async fn get_preferences(State(state): State<Arc<AppState>>) -> impl IntoResponse {
    match state.store.preferences().await {
        Ok(preferences) => axum::Json(preferences).into_response(),
        Err(error) => http_error(error),
    }
}

/// `PUT /api/preferences` — merge a sparse patch into the row.
///
/// Sparse, so a client only ever sends the field the user changed and
/// never overwrites the other with its own possibly stale copy (see
/// [`store::HelmStore::update_preferences`] for why that matters with the
/// row shared). Three states per field, as [`PreferencePatch`] spells out:
/// absent leaves it alone, an explicit `null` clears it, and a value replaces
/// it. `last_whats_new_release` replaces a saved value only when it advances
/// the version. An unknown field is refused through serde's `deny_unknown_fields`
/// (axum's `Json` extractor answers a data error with 422, like every other
/// JSON route here), which is what keeps a typo in a client from being an
/// accepted no-op; a sort word this helm does not serve, or a
/// `last_selected` that is not a full session reference, a feedback contact
/// beyond its code-point cap, an unknown appearance word, a sidebar width,
/// idle timeout or terminal text size outside its range, a malformed upgrade release version,
/// an invalid voice preference, or an unmatchable download-opening list is a 400. The list is
/// normalized before the sparse write, so the next read names exactly the
/// types the helm checks. 204 on success; the maintained visit history is
/// available on the next GET rather than a second client write.
pub(crate) async fn put_preferences(
    State(state): State<Arc<AppState>>,
    axum::Json(mut patch): axum::Json<PreferencePatch>,
) -> impl IntoResponse {
    let agent_hint_changed = patch.claude_trust_hint_dismissed.is_some()
        || patch.codex_trust_hint_dismissed.is_some()
        || patch.muse_trust_hint_dismissed.is_some()
        || patch.pi_trust_hint_dismissed.is_some()
        || patch.antigravity_trust_hint_dismissed.is_some()
        || patch.grok_trust_hint_dismissed.is_some()
        || patch.grok_hook_hint_dismissed.is_some()
        || patch.antigravity_hook_hint_dismissed.is_some();
    let tunnel_consent_changed = patch.tunnel_consent.is_some();
    let auto_update_changed = patch.auto_update_remote_hosts.is_some();
    let idle_timeout = patch.idle_auto_suspend_minutes;
    let auto_update_disabled = patch.auto_update_remote_hosts == Some(Some(false));
    if let Some(Some(version)) = &patch.last_whats_new_release
        && semver::Version::parse(version).is_err()
    {
        return http_error(anyhow::Error::new(SupervisorError::helm(
            ErrorKind::InvalidRequest,
            "last_whats_new_release must be a semantic version".into(),
        )));
    }
    // The desktop checks device availability when recording. A microphone
    // can be unplugged without invalidating the user's choice of that UID.
    if let Some(Some(value)) = &patch.voice_shortcut
        && let Err(message) = VoiceShortcut::parse(value)
    {
        return http_error(anyhow::Error::new(SupervisorError::helm(
            ErrorKind::InvalidRequest,
            message.into(),
        )));
    }
    if let Some(Some(value)) = &patch.voice_preamble
        && let Err(message) = VoicePreamble::parse(value)
    {
        return http_error(anyhow::Error::new(SupervisorError::helm(
            ErrorKind::InvalidRequest,
            message.into(),
        )));
    }
    if let Some(Some(value)) = &patch.voice_input_device_uid
        && let Err(message) = VoiceInputDeviceUid::parse(value)
    {
        return http_error(anyhow::Error::new(SupervisorError::helm(
            ErrorKind::InvalidRequest,
            message.into(),
        )));
    }
    if let Some(Some(raw)) = &patch.open_extensions {
        let list = match farhelm_proto::open_extensions::OpenExtensions::parse(raw) {
            Ok(list) => list,
            Err(message) => {
                return http_error(anyhow::Error::new(SupervisorError::helm(
                    ErrorKind::InvalidRequest,
                    message,
                )));
            }
        };
        // Store one spelling so every client's next read shows what the
        // helm will actually enforce, including an intentional empty list.
        patch.open_extensions = Some(Some(list.normalized()));
    }
    if let Some(Some(bindings)) = &patch.template_shortcuts {
        let mut names = std::collections::BTreeSet::new();
        // A whole-map replacement has ten possible entries, each naming a
        // template. Existence is deliberately independent of this shape check:
        // the template may be deleted or renamed before the next press.
        let valid = bindings.iter().all(|(key, name)| {
            key.len() == 1
                && key.as_bytes()[0].is_ascii_digit()
                && names.insert(name)
                && farhelm_proto::launcher::check_template_shape(
                    &farhelm_proto::launcher::LaunchTemplate {
                        name: name.clone(),
                        fields: Default::default(),
                    },
                )
                .is_ok()
        });
        if !valid {
            return http_error(anyhow::Error::new(SupervisorError::helm(
                ErrorKind::InvalidRequest,
                "template_shortcuts needs digit keys and distinct valid template names".into(),
            )));
        }
    }
    // Like last_selected, a template name can become stale after a write. The
    // reader handles that race; cap its size without inventing an existence or
    // eligibility gate that would disagree with the template editor.
    if let Some(Some(name)) = &patch.quick_launch_template
        && name.len() > farhelm_proto::launcher::TEMPLATE_NAME_CAP
    {
        return http_error(anyhow::Error::new(SupervisorError::helm(
            ErrorKind::InvalidRequest,
            "quick_launch_template exceeds the template name limit".into(),
        )));
    }
    if let Some(Some(sort)) = &patch.list_sort
        && store::parse_sort_key(sort).is_none()
    {
        return http_error(anyhow::Error::new(SupervisorError::helm(
            ErrorKind::InvalidRequest,
            format!(
                "{sort:?} is not a session list order; this helm serves created, activity, and \
                 title"
            ),
        )));
    }
    if let Some(Some(word)) = &patch.remembered_permissions
        && !store::is_known_remembered_permissions_word(word)
    {
        return http_error(anyhow::Error::new(SupervisorError::helm(
            ErrorKind::InvalidRequest,
            format!(
                "{word:?} is not a remembered structured-launch permissions mode; this helm \
                 serves {}",
                farhelm_proto::LaunchPermission::ALL
                    .into_iter()
                    .filter(|permission| *permission != farhelm_proto::LaunchPermission::Custom)
                    .map(farhelm_proto::LaunchPermission::wire_word)
                    .collect::<Vec<_>>()
                    .join(", ")
            ),
        )));
    }
    if let Some(Some(selected)) = &patch.last_selected
        && selected.parse::<SessionRef>().is_err()
    {
        return http_error(anyhow::Error::new(SupervisorError::helm(
            ErrorKind::InvalidRequest,
            "last_selected must be a full session ID; reload the session list".into(),
        )));
    }
    if let Some(Some(contact)) = &patch.feedback_contact
        && contact.chars().count() > FEEDBACK_CONTACT_MAX_CHARS
    {
        return http_error(anyhow::Error::new(SupervisorError::helm(
            ErrorKind::InvalidRequest,
            // The UI logs preference refusals. Never put the contact into one.
            format!("feedback_contact exceeds {FEEDBACK_CONTACT_MAX_CHARS} characters"),
        )));
    }
    if let Some(Some(mode)) = &patch.terminal_link_click
        && !store::is_known_terminal_link_click_word(mode)
    {
        return http_error(anyhow::Error::new(SupervisorError::helm(
            ErrorKind::InvalidRequest,
            "terminal_link_click must be intercept, both, or program".into(),
        )));
    }
    if let Some(Some(word)) = &patch.appearance
        && !store::is_known_appearance_word(word)
    {
        return http_error(anyhow::Error::new(SupervisorError::helm(
            ErrorKind::InvalidRequest,
            "appearance must be system, dark, or light".into(),
        )));
    }
    if let Some(Some(minutes)) = patch.idle_auto_suspend_minutes
        && store::idle_auto_suspend_minutes(minutes).is_none()
    {
        let range = farhelm_proto::IDLE_AUTO_SUSPEND_MINUTES_RANGE;
        return http_error(anyhow::Error::new(SupervisorError::helm(
            ErrorKind::InvalidRequest,
            format!(
                "idle_auto_suspend_minutes must be 0 or between {} and {}",
                range.start(),
                range.end()
            ),
        )));
    }
    // Refuse rather than clamp: a client that sends a width or size outside
    // the range has a bug, and storing a nearby value would hide it.
    if let Some(Some(width)) = patch.sidebar_width
        && !SIDEBAR_WIDTH_RANGE.contains(&width)
    {
        return http_error(anyhow::Error::new(SupervisorError::helm(
            ErrorKind::InvalidRequest,
            format!(
                "sidebar_width must be between {} and {} logical pixels",
                SIDEBAR_WIDTH_RANGE.start(),
                SIDEBAR_WIDTH_RANGE.end()
            ),
        )));
    }
    if let Some(Some(size)) = patch.terminal_text_size
        && !TERMINAL_TEXT_SIZE_RANGE.contains(&size)
    {
        return http_error(anyhow::Error::new(SupervisorError::helm(
            ErrorKind::InvalidRequest,
            format!(
                "terminal_text_size must be between {} and {} points",
                TERMINAL_TEXT_SIZE_RANGE.start(),
                TERMINAL_TEXT_SIZE_RANGE.end()
            ),
        )));
    }
    // SQLite can commit after an HTTP caller disappears. Keep consent cleanup
    // and notifications of policy or hint changes on the task owning the write.
    let result = if tunnel_consent_changed {
        // This is narrower than HTTP ownership and deliberately turns a task
        // panic into the existing error response. The router cannot replace
        // that mapping or the consent gate's write/close/announcement lifetime.
        let state = Arc::clone(&state);
        tokio::spawn(async move {
            let _mutation = state.tunnels.mutation.lock().await;
            let disabling = patch.tunnel_consent != Some(Some(true));
            let policy = if auto_update_changed {
                Some(state.provisioning.automatic_update_admission.lock().await)
            } else {
                None
            };
            state.store.update_preferences(patch).await?;
            if let Some(minutes) = idle_timeout {
                state.idle_policy.saved(minutes);
            }
            if auto_update_disabled {
                state.provisioning.cancel_automatic_sign_ins();
            }
            // Release after the durable policy commit. Listener admission must
            // not hold up tunnel shutdown, or wait behind it while holding this.
            drop(policy);
            if disabling {
                state.tunnels.close_all_locked().await;
            }
            state.manager.events().bump();
            // The hint announcement used to follow the completed consent task,
            // after this gate was released. Keep that ordering while owning it.
            drop(_mutation);
            if agent_hint_changed {
                state.manager.events().bump();
            }
            Ok::<(), anyhow::Error>(())
        })
        .await
        .map_err(anyhow::Error::from)
        .and_then(|result| result)
    } else if agent_hint_changed
        || auto_update_changed
        || idle_timeout.is_some()
        || patch.allow_claude_direct.is_some()
    {
        // Keep the write-plus-hint sub-operation owned independently of its
        // response conversion, like consent above. The helm's automatic
        // update and idle suspend listeners need the wake after commit even
        // if the caller has gone away.
        let state = Arc::clone(&state);
        crate::run_owned(async move {
            let policy = if auto_update_changed {
                Some(state.provisioning.automatic_update_admission.lock().await)
            } else {
                None
            };
            state.store.update_preferences(patch).await?;
            if let Some(minutes) = idle_timeout {
                state.idle_policy.saved(minutes);
            }
            if auto_update_disabled {
                state.provisioning.cancel_automatic_sign_ins();
            }
            drop(policy);
            state.manager.events().bump();
            Ok::<(), anyhow::Error>(())
        })
        .await
    } else {
        // Every other field still has to reach a connected GUI, which learns
        // of changes only through the feed. The store cannot say whether the
        // patch changed anything, so this bumps on every successful write: a
        // user's own save is rare, never periodic, and the UI channel's diff
        // pushes nothing when the preferences read back unchanged.
        let result = state.store.update_preferences(patch).await;
        if result.is_ok() {
            state.manager.events().bump();
        }
        result
    };
    match result {
        Ok(()) => axum::http::StatusCode::NO_CONTENT.into_response(),
        Err(error) => http_error(error),
    }
}

#[cfg(test)]
mod tests {
    use crate::rest_harness;
    use crate::store::Preferences;
    use axum::http::StatusCode;
    use tower::ServiceExt;

    /// A timeout edit must wake the helm even when it turns the timer off.
    /// Exercise custom durations, both endpoints, sparse updates and reset.
    /// Reject an invalid duration before writing any field in the patch.
    #[farhelm_testtrace::test]
    async fn idle_timeout_is_sparse_validated_and_announced() {
        let harness = rest_harness::idle_helm().await;
        let mut events = harness.manager.events().subscribe();
        assert_eq!(read(&harness).await.idle_auto_suspend_minutes, None);
        for value in [Some(5), Some(1440), Some(43), None, Some(0)] {
            let before = *events.borrow_and_update();
            let patch = serde_json::json!({"idle_auto_suspend_minutes": value});
            let reply = harness.router().oneshot(put(patch)).await.unwrap();
            assert_eq!(reply.status(), StatusCode::NO_CONTENT);
            assert!(*events.borrow() > before);
            assert_eq!(read(&harness).await.idle_auto_suspend_minutes, value);
        }
        // Losing Off on an unrelated patch would re-enable auto-suspend.
        let reply = harness
            .router()
            .oneshot(put(serde_json::json!({"compact": true})))
            .await
            .unwrap();
        assert_eq!(reply.status(), StatusCode::NO_CONTENT);
        assert_eq!(read(&harness).await.idle_auto_suspend_minutes, Some(0));
        let saved = read(&harness).await;
        assert_eq!(saved.compact, Some(true));
        for invalid in [-1, 1, 4, 1441, i64::MAX] {
            let patch = serde_json::json!({"idle_auto_suspend_minutes": invalid, "compact": false});
            let reply = harness.router().oneshot(put(patch)).await.unwrap();
            assert_eq!(reply.status(), StatusCode::BAD_REQUEST);
            assert_eq!(read(&harness).await, saved);
        }
    }

    /// Authorization is a shared typed preference, not a best-effort local
    /// switch: invalid writes are atomic, and committed changes publish a wake.
    #[farhelm_testtrace::test]
    async fn automatic_host_update_preference_is_sparse_and_announced() {
        let harness = rest_harness::idle_helm().await;
        assert_eq!(read(&harness).await.auto_update_remote_hosts, None);
        let mut events = harness.manager.events().subscribe();
        let before = *events.borrow_and_update();
        for value in [
            serde_json::json!(true),
            serde_json::json!(false),
            serde_json::Value::Null,
        ] {
            assert_eq!(
                harness
                    .router()
                    .oneshot(put(serde_json::json!({"auto_update_remote_hosts":value})))
                    .await
                    .unwrap()
                    .status(),
                StatusCode::NO_CONTENT
            );
            assert_eq!(
                read(&harness).await.auto_update_remote_hosts,
                value.as_bool()
            );
        }
        assert!(
            *events.borrow() >= before + 3,
            "every committed policy change wakes the helm-owned listener"
        );
        assert_eq!(
            harness
                .router()
                .oneshot(put(
                    serde_json::json!({"auto_update_remote_hosts":"true", "compact":true})
                ))
                .await
                .unwrap()
                .status(),
            StatusCode::UNPROCESSABLE_ENTITY
        );
        assert_eq!(read(&harness).await.compact, None);
    }

    /// Hint writes and their feed notification are one accepted action. Test
    /// both a hint-only patch and the existing consent-owned path, whose second
    /// bump used to live on the cancellable HTTP waiter.
    #[farhelm_testtrace::test]
    async fn cancelled_hint_saves_still_publish_the_committed_dismissal() {
        use std::future::Future;
        for consent in [false, true] {
            let helm = rest_harness::idle_helm().await;
            assert_eq!(
                helm.store
                    .preferences()
                    .await
                    .unwrap()
                    .codex_trust_hint_dismissed,
                None,
                "fixture premise: this patch changes the hint dismissal"
            );
            let mut events = helm.state.manager.events().subscribe();
            let revision = *events.borrow_and_update();
            let lock_states = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
            let observed = std::sync::Arc::clone(&lock_states);
            let state = std::sync::Arc::downgrade(&helm.state);
            // Observe within each bump, before a later task can make a longer
            // gate lifetime indistinguishable from the old release ordering.
            helm.state.manager.events().observe_bumps(move || {
                let state = state.upgrade().expect("the publisher still owns the helm");
                observed
                    .lock()
                    .unwrap()
                    .push(state.tunnels.mutation.try_lock().is_ok());
            });
            let patch = if consent {
                serde_json::json!({"codex_trust_hint_dismissed":true,"tunnel_consent":false})
            } else {
                serde_json::json!({"codex_trust_hint_dismissed":true})
            };
            let db = helm.store.connection_for_test();
            let mut caller = Box::pin(super::put_preferences(
                axum::extract::State(std::sync::Arc::clone(&helm.state)),
                axum::Json(serde_json::from_value(patch).unwrap()),
            ));
            {
                let _held = db.lock();
                let mut context = std::task::Context::from_waker(std::task::Waker::noop());
                // Validation is synchronous, so Pending means the write has
                // crossed its ownership boundary and cannot finish under this lock.
                assert!(caller.as_mut().poll(&mut context).is_pending());
                drop(caller);
            }
            // Keep the mixed patch's two existing publications even when watch
            // coalesces them before this reader gets scheduled.
            let expected = revision + if consent { 2 } else { 1 };
            tokio::time::timeout(std::time::Duration::from_secs(5), async {
                while *events.borrow_and_update() < expected {
                    events.changed().await.unwrap();
                }
            })
            .await
            .expect("the entire hint notification tail survives cancellation");
            assert_eq!(
                helm.store
                    .preferences()
                    .await
                    .unwrap()
                    .codex_trust_hint_dismissed,
                Some(true)
            );
            assert_eq!(*events.borrow(), expected);
            assert_eq!(
                *lock_states.lock().unwrap(),
                if consent {
                    vec![false, true]
                } else {
                    vec![true]
                },
                "consent announces under its gate; hint announces after release"
            );
        }
    }

    /// Two windows can save different preferences at once. Neither write
    /// can overwrite the other, and revocation must wake connected windows.
    #[farhelm_testtrace::test]
    async fn claude_direct_consent_is_sparse_and_announced() {
        let harness = rest_harness::idle_helm().await;
        let mut events = harness.manager.events().subscribe();
        assert_eq!(read(&harness).await.allow_claude_direct, None);
        let (enable, compact) = tokio::join!(
            harness
                .router()
                .oneshot(put(serde_json::json!({"allow_claude_direct":true}))),
            harness
                .router()
                .oneshot(put(serde_json::json!({"compact":true})))
        );
        assert_eq!(enable.unwrap().status(), StatusCode::NO_CONTENT);
        assert_eq!(compact.unwrap().status(), StatusCode::NO_CONTENT);
        let prefs = read(&harness).await;
        assert_eq!(prefs.allow_claude_direct, Some(true));
        assert_eq!(prefs.compact, Some(true));
        for value in [Some(false), Some(true), None] {
            let before = *events.borrow_and_update();
            let patch = serde_json::json!({"allow_claude_direct":value});
            let reply = harness.router().oneshot(put(patch)).await.unwrap();
            assert_eq!(reply.status(), StatusCode::NO_CONTENT);
            assert!(*events.borrow() > before);
            let prefs = read(&harness).await;
            assert_eq!(prefs.allow_claude_direct, value);
            assert_eq!(prefs.compact, Some(true));
        }
    }

    /// A shared hint dismissal obeys the sparse patch contract: unrelated
    /// writes retain it, invalid types refuse atomically, and null restores it.
    #[farhelm_testtrace::test]
    async fn claude_trust_hint_sparse_patch_contract() {
        let harness = rest_harness::idle_helm().await;
        assert_eq!(read(&harness).await.claude_trust_hint_dismissed, None);
        for value in [true, false, true] {
            let response = harness
                .router()
                .oneshot(put(
                    serde_json::json!({"claude_trust_hint_dismissed":value}),
                ))
                .await
                .unwrap();
            assert_eq!(response.status(), StatusCode::NO_CONTENT);
            assert_eq!(
                read(&harness).await.claude_trust_hint_dismissed,
                Some(value)
            );
        }
        assert_eq!(
            harness
                .router()
                .oneshot(put(serde_json::json!({"compact":true})))
                .await
                .unwrap()
                .status(),
            StatusCode::NO_CONTENT
        );
        assert_eq!(read(&harness).await.claude_trust_hint_dismissed, Some(true));
        for value in [serde_json::json!("false"), serde_json::json!(0)] {
            let response = harness
                .router()
                .oneshot(put(
                    serde_json::json!({"claude_trust_hint_dismissed":value,"compact":false}),
                ))
                .await
                .unwrap();
            assert_eq!(response.status(), StatusCode::UNPROCESSABLE_ENTITY);
            assert_eq!(read(&harness).await.compact, Some(true));
        }
        assert_eq!(
            harness
                .router()
                .oneshot(put(serde_json::json!({"claude_trust_hint_dismissed":null})))
                .await
                .unwrap()
                .status(),
            StatusCode::NO_CONTENT
        );
        assert_eq!(read(&harness).await.claude_trust_hint_dismissed, None);
    }

    /// A protected preference read through the same router clients use.
    fn get() -> axum::http::Request<axum::body::Body> {
        axum::http::Request::builder()
            .method("GET")
            .uri("/api/preferences")
            .header("host", "127.0.0.1:7433")
            .body(axum::body::Body::empty())
            .unwrap()
    }

    /// Serialize a sparse patch so extraction exercises null versus absence.
    fn put(body: serde_json::Value) -> axum::http::Request<axum::body::Body> {
        axum::http::Request::builder()
            .method("PUT")
            .uri("/api/preferences")
            .header("host", "127.0.0.1:7433")
            .header("content-type", "application/json")
            .body(axum::body::Body::from(body.to_string()))
            .unwrap()
    }

    /// Read bounded reply bytes to distinguish omitted fields from JSON null.
    async fn read_raw(harness: &rest_harness::Harness) -> Vec<u8> {
        let response = harness.router().oneshot(get()).await.unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        axum::body::to_bytes(response.into_body(), 4096)
            .await
            .unwrap()
            .to_vec()
    }

    /// Decode the shared row without bypassing the HTTP read contract.
    async fn read(harness: &rest_harness::Harness) -> Preferences {
        serde_json::from_slice(&read_raw(harness).await)
            .expect("the preference reply decodes as the shared type")
    }

    /// The reply as untyped JSON, where an unset field is a missing key
    /// rather than a `None` that a null would also decode to.
    async fn wire(harness: &rest_harness::Harness) -> serde_json::Value {
        serde_json::from_slice(&read_raw(harness).await).expect("the preference reply is JSON")
    }

    /// The three controls save independently. Each must preserve the other
    /// two, accept an explicit reset, and refuse an entire patch on bad input.
    /// A syntactically valid UID needs no matching hardware on the helm.
    #[farhelm_testtrace::test]
    async fn voice_preferences_validate_and_clear_independently() {
        use serde_json::json;
        let harness = rest_harness::idle_helm().await;
        let mut expected = wire(&harness).await;
        let fields = [
            ("voice_shortcut", "f8", "x"),
            ("voice_preamble", "Listen to this:", "unsafe\ntext"),
            ("voice_input_device_uid", "disconnected-mic", "bad\tuid"),
        ];
        for (key, value, _) in fields {
            assert!(expected.get(key).is_none());
            let response = harness
                .router()
                .oneshot(put(json!({(key):value})))
                .await
                .unwrap();
            assert_eq!(response.status(), StatusCode::NO_CONTENT);
            expected[key] = json!(value);
            assert_eq!(wire(&harness).await, expected);
        }
        for (key, _, invalid) in fields {
            let response = harness
                .router()
                .oneshot(put(json!({(key):invalid, "compact":true})))
                .await
                .unwrap();
            assert_eq!(response.status(), StatusCode::BAD_REQUEST);
            assert_eq!(wire(&harness).await, expected);
        }
        for (key, _, _) in fields {
            let response = harness
                .router()
                .oneshot(put(json!({(key):null})))
                .await
                .unwrap();
            assert_eq!(response.status(), StatusCode::NO_CONTENT);
            expected.as_object_mut().unwrap().remove(key);
            assert_eq!(wire(&harness).await, expected);
        }
    }

    /// Seen is a typed, shared field: omission cannot undo a stored
    /// dismissal, null restores unseen, and invalid types refuse the whole patch.
    #[farhelm_testtrace::test]
    async fn welcome_seen_sparse_patch_and_type_contract() {
        let harness = rest_harness::idle_helm().await;
        assert_eq!(read(&harness).await.welcome_seen, None);
        for value in [true, false] {
            let response = harness
                .router()
                .oneshot(put(serde_json::json!({"welcome_seen": value})))
                .await
                .unwrap();
            assert_eq!(response.status(), StatusCode::NO_CONTENT);
            assert_eq!(read(&harness).await.welcome_seen, Some(value));
        }
        let response = harness
            .router()
            .oneshot(put(serde_json::json!({"welcome_seen": true})))
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::NO_CONTENT);
        let response = harness
            .router()
            .oneshot(put(serde_json::json!({"compact": true})))
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::NO_CONTENT);
        for invalid in [serde_json::json!("true"), serde_json::json!(1)] {
            let response = harness
                .router()
                .oneshot(put(
                    serde_json::json!({"welcome_seen": invalid, "compact": false}),
                ))
                .await
                .unwrap();
            assert_eq!(response.status(), StatusCode::UNPROCESSABLE_ENTITY);
            let saved = read(&harness).await;
            assert_eq!(saved.welcome_seen, Some(true));
            assert_eq!(saved.compact, Some(true));
        }
        let response = harness
            .router()
            .oneshot(put(serde_json::json!({"welcome_seen": null})))
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::NO_CONTENT);
        assert_eq!(read(&harness).await.welcome_seen, None);
    }

    /// A dismissal advances the shared baseline even across independent
    /// preference writes. An older window cannot reopen already seen notes.
    #[farhelm_testtrace::test]
    async fn upgrade_notes_preferences_merge_without_rolling_back() {
        let harness = rest_harness::idle_helm().await;
        assert_eq!(read(&harness).await.last_whats_new_release, None);
        for patch in [
            serde_json::json!({"last_whats_new_release": "0.100.0", "show_whats_new": false}),
            serde_json::json!({"last_whats_new_release": "0.99.0", "welcome_seen": true}),
            serde_json::json!({"show_whats_new": null}),
        ] {
            let response = harness.router().oneshot(put(patch)).await.unwrap();
            assert_eq!(response.status(), StatusCode::NO_CONTENT);
        }
        let response = harness
            .router()
            .oneshot(put(
                serde_json::json!({"last_whats_new_release": "latest", "welcome_seen": false}),
            ))
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::BAD_REQUEST);
        let saved = read(&harness).await;
        assert_eq!(saved.last_whats_new_release.as_deref(), Some("0.100.0"));
        assert_eq!(saved.show_whats_new, None);
        assert_eq!(saved.welcome_seen, Some(true));
        let response = harness
            .router()
            .oneshot(put(
                serde_json::json!({"last_whats_new_release": null, "show_whats_new": false}),
            ))
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::NO_CONTENT);
        let saved = read(&harness).await;
        assert_eq!(saved.last_whats_new_release, None);
        assert_eq!(saved.show_whats_new, Some(false));
        assert_eq!(saved.welcome_seen, Some(true));
    }

    /// Number bindings replace one shared map and never merge per key. Invalid
    /// maps refuse the whole sparse patch; missing templates remain valid names
    /// because deletion and cross-window rename can make any binding stale.
    #[farhelm_testtrace::test]
    async fn template_shortcuts_validate_replace_and_clear() {
        let harness = rest_harness::idle_helm().await;
        assert_eq!(read_raw(&harness).await, b"{}");
        let bindings = serde_json::json!({ "1": "missing", "0": "other" });
        let response = harness
            .router()
            .oneshot(put(serde_json::json!({
                "template_shortcuts": bindings, "quick_launch_template": "missing"
            })))
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::NO_CONTENT);
        let saved = read(&harness).await;
        assert_eq!(
            serde_json::to_value(&saved.template_shortcuts).unwrap(),
            bindings
        );
        assert_eq!(saved.quick_launch_template.as_deref(), Some("missing"));
        for invalid in [
            serde_json::json!({ "10": "a" }),
            serde_json::json!({ "x": "a" }),
            serde_json::json!({ "": "a" }),
            serde_json::json!({ "１": "a" }),
            serde_json::json!({ "1": "a", "2": "a" }),
            serde_json::json!({ "1": "" }),
            serde_json::json!({ "1": "." }),
            serde_json::json!({ "1": ".." }),
            serde_json::json!({ "1": " a" }),
            serde_json::json!({ "1": "a\n" }),
            serde_json::json!({ "1": "a".repeat(farhelm_proto::launcher::TEMPLATE_NAME_CAP + 1) }),
        ] {
            let response = harness
                .router()
                .oneshot(put(serde_json::json!({
                    "template_shortcuts": invalid, "compact": true
                })))
                .await
                .unwrap();
            assert_eq!(response.status(), StatusCode::BAD_REQUEST, "{invalid}");
            assert_eq!(read(&harness).await, saved, "refusal preserves every field");
        }
        let response = harness
            .router()
            .oneshot(put(serde_json::json!({
                "template_shortcuts": { "2": "replacement" }
            })))
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::NO_CONTENT);
        assert_eq!(
            read(&harness).await.template_shortcuts,
            std::collections::BTreeMap::from([("2".into(), "replacement".into())])
        );
        let response = harness
            .router()
            .oneshot(put(serde_json::json!({ "compact": true })))
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::NO_CONTENT);
        assert_eq!(
            read(&harness).await.template_shortcuts.len(),
            1,
            "omission preserves bindings"
        );
        for clear in [serde_json::json!(null), serde_json::json!({})] {
            let response = harness
                .router()
                .oneshot(put(serde_json::json!({
                    "template_shortcuts": clear
                })))
                .await
                .unwrap();
            assert_eq!(response.status(), StatusCode::NO_CONTENT);
            let saved = read(&harness).await;
            assert!(saved.template_shortcuts.is_empty());
            assert_eq!(saved.compact, Some(true));
            assert_eq!(saved.quick_launch_template.as_deref(), Some("missing"));
        }
    }

    /// All link choices travel through the protected sparse route. Invalid
    /// words must refuse the entire patch, while null restores the default
    /// without clearing a separately chosen compact-list preference.
    #[farhelm_testtrace::test]
    async fn terminal_link_click_validates_and_clears_independently() {
        let harness = rest_harness::idle_helm().await;
        assert_eq!(read_raw(&harness).await, b"{}");
        for mode in ["intercept", "both", "program"] {
            let response = harness
                .router()
                .oneshot(put(serde_json::json!({
                    "terminal_link_click": mode, "compact": true
                })))
                .await
                .unwrap();
            assert_eq!(response.status(), StatusCode::NO_CONTENT);
            let stored = read(&harness).await;
            assert_eq!(stored.terminal_link_click.as_deref(), Some(mode));
            assert_eq!(stored.compact, Some(true));
        }
        let response = harness
            .router()
            .oneshot(put(serde_json::json!({
                "terminal_link_click": "unknown", "compact": false
            })))
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::BAD_REQUEST);
        let stored = read(&harness).await;
        assert_eq!(stored.terminal_link_click.as_deref(), Some("program"));
        assert_eq!(stored.compact, Some(true));
        let response = harness
            .router()
            .oneshot(put(serde_json::json!({
                "terminal_link_click": null
            })))
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::NO_CONTENT);
        assert_eq!(
            read(&harness).await,
            Preferences {
                compact: Some(true),
                ..Preferences::default()
            }
        );
    }

    /// The helm, rather than only the client's Settings, validates the opening
    /// policy. A refused list must leave every field in that sparse patch
    /// unchanged; clearing the list is different from restoring its default.
    #[farhelm_testtrace::test]
    async fn open_extensions_normalizes_refuses_and_preserves_empty() {
        let harness = rest_harness::idle_helm().await;
        assert_eq!(read(&harness).await.open_extensions, None);
        let response = harness
            .router()
            .oneshot(put(serde_json::json!({
                "open_extensions": " .JSON, md, json, HTML, ", "compact": true
            })))
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::NO_CONTENT);
        let stored = read(&harness).await;
        assert_eq!(stored.open_extensions.as_deref(), Some("json, md, html"));
        assert_eq!(stored.compact, Some(true));

        let response = harness
            .router()
            .oneshot(put(serde_json::json!({
                "open_extensions": "tar.gz", "compact": false
            })))
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::BAD_REQUEST);
        let body = axum::body::to_bytes(response.into_body(), 4096)
            .await
            .unwrap();
        assert!(String::from_utf8_lossy(&body).contains("open_extensions"));
        let stored = read(&harness).await;
        assert_eq!(stored.open_extensions.as_deref(), Some("json, md, html"));
        assert_eq!(stored.compact, Some(true));

        assert_eq!(
            harness
                .router()
                .oneshot(put(serde_json::json!({"open_extensions": ""})))
                .await
                .unwrap()
                .status(),
            StatusCode::NO_CONTENT
        );
        assert_eq!(read(&harness).await.open_extensions.as_deref(), Some(""));
        assert_eq!(
            harness
                .router()
                .oneshot(put(serde_json::json!({"open_extensions": null})))
                .await
                .unwrap()
                .status(),
            StatusCode::NO_CONTENT
        );
        assert_eq!(read(&harness).await.open_extensions, None);
    }

    /// Contact memory uses the feedback cap in code points, never echoes a
    /// refused value, and clears independently of other shared preferences.
    /// Exercise the public routes so null and absence pass through extraction.
    #[farhelm_testtrace::test]
    async fn feedback_contact_is_bounded_private_and_clearable() {
        let harness = rest_harness::idle_helm().await;
        assert_eq!(read_raw(&harness).await, b"{}");
        let at_limit = "界".repeat(farhelm_proto::feedback::FEEDBACK_CONTACT_MAX_CHARS);
        let response = harness
            .router()
            .oneshot(put(serde_json::json!({
                "feedback_contact": at_limit, "compact": true
            })))
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::NO_CONTENT);
        assert_eq!(
            read(&harness).await.feedback_contact.as_deref(),
            Some(at_limit.as_str())
        );

        let secret = format!("private-contact-marker{}", "界".repeat(179));
        assert!(secret.chars().count() > farhelm_proto::feedback::FEEDBACK_CONTACT_MAX_CHARS);
        let response = harness
            .router()
            .oneshot(put(serde_json::json!({
                "feedback_contact": secret, "compact": false
            })))
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::BAD_REQUEST);
        let body = axum::body::to_bytes(response.into_body(), 4096)
            .await
            .unwrap();
        let body = String::from_utf8(body.to_vec()).unwrap();
        assert!(body.contains("feedback_contact exceeds 200 characters"));
        assert!(!body.contains("private-contact-marker"));
        assert_eq!(
            read(&harness).await.feedback_contact.as_deref(),
            Some(at_limit.as_str())
        );
        assert_eq!(
            read(&harness).await.compact,
            Some(true),
            "refusal is atomic"
        );

        let response = harness
            .router()
            .oneshot(put(serde_json::json!({"list_sort": "title"})))
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::NO_CONTENT);
        assert_eq!(
            read(&harness).await.feedback_contact.as_deref(),
            Some(at_limit.as_str())
        );
        let response = harness
            .router()
            .oneshot(put(serde_json::json!({"feedback_contact": null})))
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::NO_CONTENT);
        let remembered = read(&harness).await;
        assert_eq!(remembered.feedback_contact, None);
        assert_eq!(remembered.list_sort.as_deref(), Some("title"));
        assert_eq!(remembered.compact, Some(true));
    }

    /// Only a real boolean opts out of session questions. The route must keep
    /// host authority independent and distinguish explicit false, null and omission.
    #[farhelm_testtrace::test]
    async fn session_confirmations_are_a_sparse_boolean_preference() {
        let harness = rest_harness::idle_helm().await;
        assert_eq!(read_raw(&harness).await, b"{}");
        for value in [
            serde_json::json!(true),
            serde_json::json!(false),
            serde_json::Value::Null,
        ] {
            let reply = harness
                .router()
                .oneshot(put(serde_json::json!({
                    "skip_session_confirmations": value,
                })))
                .await
                .unwrap();
            assert_eq!(reply.status(), StatusCode::NO_CONTENT);
            let reply = harness
                .router()
                .oneshot(put(serde_json::json!({
                    "skip_host_setup_confirmation": true,
                })))
                .await
                .unwrap();
            assert_eq!(reply.status(), StatusCode::NO_CONTENT);
            let snapshot = read(&harness).await;
            assert_eq!(snapshot.skip_session_confirmations, value.as_bool());
            assert_eq!(snapshot.skip_host_setup_confirmation, Some(true));
            assert_eq!(snapshot.skip_host_remove_confirmation, None);
            let wire: serde_json::Value =
                serde_json::from_slice(&read_raw(&harness).await).unwrap();
            if value.is_null() {
                assert!(wire.get("skip_session_confirmations").is_none());
            } else {
                assert_eq!(wire["skip_session_confirmations"], value);
            }
        }
        let before = read(&harness).await;
        for invalid in [serde_json::json!("true"), serde_json::json!(1)] {
            let reply = harness
                .router()
                .oneshot(put(serde_json::json!({
                    "skip_session_confirmations": invalid,
                })))
                .await
                .unwrap();
            assert!(reply.status().is_client_error());
            assert_eq!(read(&harness).await, before);
        }
    }

    /// Naming is a positive nullable choice: clearing restores the client's
    /// default, while omission must not undo a stored explicit opt-out.
    /// Refusing non-booleans also prevents a malformed write from changing peers.
    #[farhelm_testtrace::test]
    async fn quick_launch_naming_is_a_sparse_boolean_preference() {
        let harness = rest_harness::idle_helm().await;
        assert_eq!(read_raw(&harness).await, b"{}");
        for value in [
            serde_json::json!(true),
            serde_json::json!(false),
            serde_json::Value::Null,
        ] {
            let reply = harness
                .router()
                .oneshot(put(serde_json::json!({
                    "name_session_on_quick_launch": value,
                })))
                .await
                .unwrap();
            assert_eq!(reply.status(), StatusCode::NO_CONTENT);
            let reply = harness
                .router()
                .oneshot(put(serde_json::json!({
                    "skip_session_confirmations": true,
                })))
                .await
                .unwrap();
            assert_eq!(reply.status(), StatusCode::NO_CONTENT);
            let snapshot = read(&harness).await;
            assert_eq!(snapshot.name_session_on_quick_launch, value.as_bool());
            assert_eq!(snapshot.skip_session_confirmations, Some(true));
            let wire: serde_json::Value =
                serde_json::from_slice(&read_raw(&harness).await).unwrap();
            if value.is_null() {
                assert!(wire.get("name_session_on_quick_launch").is_none());
            } else {
                assert_eq!(wire["name_session_on_quick_launch"], value);
            }
        }
        let before = read(&harness).await;
        for invalid in [serde_json::json!("true"), serde_json::json!(1)] {
            let reply = harness
                .router()
                .oneshot(put(serde_json::json!({
                    "name_session_on_quick_launch": invalid,
                    "compact": true,
                })))
                .await
                .unwrap();
            assert!(reply.status().is_client_error());
            assert_eq!(read(&harness).await, before);
        }
    }

    /// The settings the old app kept per device are shared preferences now,
    /// so every client relies on this route for them: a save must land only
    /// its own field, a clear must restore the client default, and a value
    /// the app cannot show must never reach the shared row.
    ///
    /// Through the public routes, for each of the seven fields: a value is
    /// read back as written, a patch of a different field leaves it alone,
    /// and an explicit null clears it to unset (omitted from the reply). The
    /// range ends are accepted. An unknown appearance word, a width or a
    /// size just outside its range (400), and a wrongly typed value (422)
    /// are refused, and a refusal changes nothing else in its patch.
    #[farhelm_testtrace::test]
    async fn former_device_settings_are_sparse_validated_preferences() {
        let harness = rest_harness::idle_helm().await;
        assert_eq!(read_raw(&harness).await, b"{}");
        let fields = [
            ("appearance", serde_json::json!("dark")),
            ("sidebar_width", serde_json::json!(480)),
            ("host_rail_open", serde_json::json!(true)),
            ("sound_waiting", serde_json::json!(false)),
            ("sound_approval", serde_json::json!(false)),
            ("sound_turn_finished", serde_json::json!(true)),
            ("sound_ssh_sign_in", serde_json::json!(false)),
            ("terminal_text_size", serde_json::json!(18)),
        ];
        for (name, value) in &fields {
            let reply = harness
                .router()
                .oneshot(put(serde_json::json!({ *name: value })))
                .await
                .unwrap();
            assert_eq!(reply.status(), StatusCode::NO_CONTENT, "{name}");
            assert_eq!(&wire(&harness).await[*name], value, "{name}");
        }
        // Every field is stored at once, and a patch naming another field
        // leaves all of them alone.
        let reply = harness
            .router()
            .oneshot(put(serde_json::json!({ "compact": true })))
            .await
            .unwrap();
        assert_eq!(reply.status(), StatusCode::NO_CONTENT);
        let stored = read(&harness).await;
        assert_eq!(
            stored,
            Preferences {
                compact: Some(true),
                appearance: Some("dark".into()),
                sidebar_width: Some(480),
                host_rail_open: Some(true),
                sound_waiting: Some(false),
                sound_approval: Some(false),
                sound_turn_finished: Some(true),
                sound_ssh_sign_in: Some(false),
                terminal_text_size: Some(18),
                ..Preferences::default()
            }
        );

        for (name, value) in [
            ("appearance", serde_json::json!("system")),
            ("appearance", serde_json::json!("light")),
            ("sidebar_width", serde_json::json!(296)),
            ("sidebar_width", serde_json::json!(656)),
            ("terminal_text_size", serde_json::json!(9)),
            ("terminal_text_size", serde_json::json!(28)),
        ] {
            let reply = harness
                .router()
                .oneshot(put(serde_json::json!({ name: value })))
                .await
                .unwrap();
            assert_eq!(reply.status(), StatusCode::NO_CONTENT, "{name} {value}");
            assert_eq!(wire(&harness).await[name], value, "{name}");
        }
        let accepted = read(&harness).await;

        for (name, value, status) in [
            (
                "appearance",
                serde_json::json!("sepia"),
                StatusCode::BAD_REQUEST,
            ),
            (
                "appearance",
                serde_json::json!("Dark"),
                StatusCode::BAD_REQUEST,
            ),
            (
                "sidebar_width",
                serde_json::json!(295),
                StatusCode::BAD_REQUEST,
            ),
            (
                "sidebar_width",
                serde_json::json!(657),
                StatusCode::BAD_REQUEST,
            ),
            (
                "sidebar_width",
                serde_json::json!(0),
                StatusCode::BAD_REQUEST,
            ),
            (
                "terminal_text_size",
                serde_json::json!(8),
                StatusCode::BAD_REQUEST,
            ),
            (
                "terminal_text_size",
                serde_json::json!(29),
                StatusCode::BAD_REQUEST,
            ),
            (
                "sidebar_width",
                serde_json::json!(-1),
                StatusCode::UNPROCESSABLE_ENTITY,
            ),
            (
                "sidebar_width",
                serde_json::json!(400.5),
                StatusCode::UNPROCESSABLE_ENTITY,
            ),
            (
                "terminal_text_size",
                serde_json::json!("14"),
                StatusCode::UNPROCESSABLE_ENTITY,
            ),
            (
                "appearance",
                serde_json::json!(1),
                StatusCode::UNPROCESSABLE_ENTITY,
            ),
            (
                "host_rail_open",
                serde_json::json!("true"),
                StatusCode::UNPROCESSABLE_ENTITY,
            ),
            (
                "sound_waiting",
                serde_json::json!(1),
                StatusCode::UNPROCESSABLE_ENTITY,
            ),
            (
                "sound_approval",
                serde_json::json!(0),
                StatusCode::UNPROCESSABLE_ENTITY,
            ),
            (
                "sound_turn_finished",
                serde_json::json!("off"),
                StatusCode::UNPROCESSABLE_ENTITY,
            ),
        ] {
            let reply = harness
                .router()
                .oneshot(put(serde_json::json!({ name: value, "compact": false })))
                .await
                .unwrap();
            assert_eq!(reply.status(), status, "{name} {value}");
            if status == StatusCode::BAD_REQUEST {
                let body = axum::body::to_bytes(reply.into_body(), 4096).await.unwrap();
                assert!(
                    String::from_utf8_lossy(&body).contains(name),
                    "the refusal names the field"
                );
            }
            assert_eq!(
                read(&harness).await,
                accepted,
                "refusal is atomic: {name} {value}"
            );
        }

        for (name, _) in &fields {
            let reply = harness
                .router()
                .oneshot(put(serde_json::json!({ *name: null })))
                .await
                .unwrap();
            assert_eq!(reply.status(), StatusCode::NO_CONTENT, "{name}");
            assert!(wire(&harness).await.get(*name).is_none(), "{name} cleared");
        }
        assert_eq!(
            read(&harness).await,
            Preferences {
                compact: Some(true),
                ..Preferences::default()
            },
            "clearing the seven fields leaves an unrelated preference alone"
        );
    }

    /// Compact may be the first preference a fresh client changes. Exercise
    /// insertion into an absent singleton row, not only the update path after
    /// sort or selection created it, and leave those unrelated choices unset.
    #[farhelm_testtrace::test]
    async fn compact_alone_creates_the_shared_preference_row() {
        let harness = rest_harness::idle_helm().await;
        assert_eq!(read_raw(&harness).await, b"{}");
        let response = harness
            .router()
            .oneshot(put(serde_json::json!({ "compact": true })))
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::NO_CONTENT);
        assert_eq!(
            read(&harness).await,
            Preferences {
                compact: Some(true),
                ..Preferences::default()
            }
        );
    }

    /// A remembered selection binds an entry without requiring it to remain
    /// registered. Refused bare or malformed IDs must leave every field of the
    /// patch untouched, including history. Null clears selection and visits
    /// together while leaving unrelated settings alone.
    #[farhelm_testtrace::test]
    async fn selection_requires_full_syntax_but_allows_stale_references() {
        let harness = rest_harness::idle_helm().await;
        assert_eq!(read_raw(&harness).await, b"{}");
        let stale = "0f8c2b1e-6d0e-4c51-9a8e-1e2f3a4b5c6d:missing:session";
        let reply = harness
            .router()
            .oneshot(put(serde_json::json!({
                "last_selected": stale, "compact": true,
            })))
            .await
            .unwrap();
        assert_eq!(reply.status(), StatusCode::NO_CONTENT);
        assert_eq!(read(&harness).await.last_selected.as_deref(), Some(stale));
        assert_eq!(read(&harness).await.visit_history, vec![stale]);
        let before = read(&harness).await;
        let reply = harness
            .router()
            .oneshot(put(serde_json::json!({
                "visit_history": [], "compact": false,
            })))
            .await
            .unwrap();
        assert_eq!(reply.status(), StatusCode::UNPROCESSABLE_ENTITY);
        assert_eq!(read(&harness).await, before, "history is helm-maintained");
        for invalid in [
            "missing:session",
            "0F8C2B1E-6D0E-4C51-9A8E-1E2F3A4B5C6D:session",
            "0f8c2b1e-6d0e-4c51-9a8e-1e2f3a4b5c6d:..",
        ] {
            let reply = harness
                .router()
                .oneshot(put(serde_json::json!({
                    "last_selected": invalid, "compact": false,
                })))
                .await
                .unwrap();
            assert_eq!(reply.status(), StatusCode::BAD_REQUEST);
            let body = axum::body::to_bytes(reply.into_body(), 4096).await.unwrap();
            assert!(!String::from_utf8(body.to_vec()).unwrap().contains(invalid));
            assert_eq!(read(&harness).await, before, "refusal is atomic");
        }
        let reply = harness
            .router()
            .oneshot(put(serde_json::json!({
                "last_selected": null,
            })))
            .await
            .unwrap();
        assert_eq!(reply.status(), StatusCode::NO_CONTENT);
        assert_eq!(read(&harness).await.last_selected, None);
        assert!(read(&harness).await.visit_history.is_empty());
        assert_eq!(read(&harness).await.compact, Some(true));
    }

    /// The route pair is the whole contract every client is written
    /// against: a fresh helm answers an empty object, a sparse `PUT` lands
    /// only the field it names, a later `GET` reads the merged row back, a
    /// sort word the list would refuse is refused here with a 400 and
    /// leaves the row untouched, an explicit `null` clears one field, and
    /// the route is protected like every other read — an unauthenticated
    /// request gets the structured 401.
    ///
    /// One test rather than five because the assertions build on one
    /// another's state, and the sequence IS the specification: it is what
    /// successive writes do to the same row in turn.
    #[farhelm_testtrace::test]
    async fn the_preference_routes_read_and_merge_one_shared_row() {
        let harness = rest_harness::idle_helm().await;
        // The raw bytes, not just the decoded value: `{"list_sort":null}`
        // decodes identically, but the documented wire contract — and what
        // `skip_serializing_if` exists to keep — is that unset fields are
        // OMITTED, and only a byte assertion notices that changing.
        assert_eq!(
            read_raw(&harness).await,
            b"{}",
            "a fresh helm has nothing remembered and says so with an empty object"
        );

        let response = harness
            .router()
            .oneshot(put(serde_json::json!({ "list_sort": "title" })))
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::NO_CONTENT);
        let response = harness
            .router()
            .oneshot(put(serde_json::json!({ "last_selected": "0f8c2b1e-6d0e-4c51-9a8e-1e2f3a4b5c6d:session-7" })))
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::NO_CONTENT);
        let response = harness
            .router()
            .oneshot(put(serde_json::json!({ "compact": true })))
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::NO_CONTENT);
        let response = harness
            .router()
            .oneshot(put(
                serde_json::json!({ "skip_host_remove_confirmation": true }),
            ))
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::NO_CONTENT);
        let response = harness
            .router()
            .oneshot(put(
                serde_json::json!({ "skip_host_setup_confirmation": true }),
            ))
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::NO_CONTENT);
        assert_eq!(
            read(&harness).await,
            Preferences {
                list_sort: Some("title".to_string()),
                last_selected: Some("0f8c2b1e-6d0e-4c51-9a8e-1e2f3a4b5c6d:session-7".to_string()),
                visit_history: vec!["0f8c2b1e-6d0e-4c51-9a8e-1e2f3a4b5c6d:session-7".into()],
                compact: Some(true),
                remembered_permissions: None,
                remembered_wrapper_prefixes: Default::default(),
                remembered_custom_wrapper_prefixes: Default::default(),
                remembered_workspace_trust: None,
                skip_host_remove_confirmation: Some(true),
                skip_host_setup_confirmation: Some(true),
                feedback_contact: None,
                terminal_link_click: None,
                skip_session_confirmations: None,
                name_session_on_quick_launch: None,
                color_terminal_frames: None,
                open_extensions: None,
                quick_launch_template: None,
                template_shortcuts: Default::default(),
                welcome_seen: None,
                last_whats_new_release: None,
                show_whats_new: None,
                check_announcements: None,
                idle_auto_suspend_minutes: None,
                voice_shortcut: None,
                voice_preamble: None,
                voice_input_device_uid: None,
                claude_trust_hint_dismissed: None,
                allow_claude_direct: None,
                codex_trust_hint_dismissed: None,
                muse_trust_hint_dismissed: None,
                pi_trust_hint_dismissed: None,
                antigravity_trust_hint_dismissed: None,
                grok_trust_hint_dismissed: None,
                grok_hook_hint_dismissed: None,
                antigravity_hook_hint_dismissed: None,
                tunnel_consent: None,
                auto_update_remote_hosts: None,
                last_places: Vec::new(),
                environment_history_reset: None,
                appearance: None,
                sidebar_width: None,
                host_rail_open: None,
                sound_waiting: None,
                sound_approval: None,
                sound_turn_finished: None,
                sound_ssh_sign_in: None,
                terminal_text_size: None,
            },
            "each sparse patch lands its own field and keeps the others"
        );

        let response = harness
            .router()
            .oneshot(put(serde_json::json!({ "list_sort": "most-recent" })))
            .await
            .unwrap();
        assert_eq!(
            response.status(),
            StatusCode::BAD_REQUEST,
            "a word the listing route would refuse is refused at the write"
        );
        let response = harness
            .router()
            .oneshot(put(serde_json::json!({ "colour": "blue" })))
            .await
            .unwrap();
        assert!(
            response.status().is_client_error(),
            "an unknown field is a client mistake, not an accepted no-op: {}",
            response.status()
        );
        assert_eq!(
            read(&harness).await.list_sort.as_deref(),
            Some("title"),
            "a refused patch leaves the row as it was"
        );
        let response = harness
            .router()
            .oneshot(put(serde_json::json!({ "compact": "yes" })))
            .await
            .unwrap();
        assert!(
            response.status().is_client_error(),
            "a compact preference is a typed boolean, not a truthy string"
        );
        assert_eq!(read(&harness).await.compact, Some(true));

        // `remembered_permissions` is validated the same way `list_sort` is,
        // against its own smaller vocabulary: a word this helm does not
        // serve is a 400 that leaves the row untouched, and every released
        // word is accepted like any other field.
        let response = harness
            .router()
            .oneshot(put(
                serde_json::json!({ "remembered_permissions": "always" }),
            ))
            .await
            .unwrap();
        assert_eq!(
            response.status(),
            StatusCode::BAD_REQUEST,
            "a permissions word this helm does not serve is refused at the write"
        );
        // The refusal names every word it would have accepted; it used to
        // name only `yolo` after the vocabulary had grown beyond it.
        let body = axum::body::to_bytes(response.into_body(), 1024)
            .await
            .unwrap();
        let body = String::from_utf8(body.to_vec()).unwrap();
        assert!(
            body.contains("this helm serves guarded, yolo, approve, smart_approve, chat"),
            "{body}"
        );
        assert_eq!(
            read(&harness).await.remembered_permissions,
            None,
            "a refused permissions patch leaves the row unchanged"
        );
        for word in ["guarded", "approve", "smart_approve", "chat", "yolo"] {
            let response = harness
                .router()
                .oneshot(put(serde_json::json!({ "remembered_permissions": word })))
                .await
                .unwrap();
            assert_eq!(response.status(), StatusCode::NO_CONTENT, "{word}");
            assert_eq!(
                read(&harness).await.remembered_permissions.as_deref(),
                Some(word),
                "every released permission word is accepted"
            );
        }

        let response = harness
            .router()
            .oneshot(put(serde_json::json!({ "last_selected": null })))
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::NO_CONTENT);
        assert_eq!(
            read(&harness).await,
            Preferences {
                list_sort: Some("title".to_string()),
                last_selected: None,
                visit_history: Vec::new(),
                compact: Some(true),
                remembered_permissions: Some("yolo".to_string()),
                remembered_wrapper_prefixes: Default::default(),
                remembered_custom_wrapper_prefixes: Default::default(),
                remembered_workspace_trust: None,
                skip_host_remove_confirmation: Some(true),
                skip_host_setup_confirmation: Some(true),
                feedback_contact: None,
                terminal_link_click: None,
                skip_session_confirmations: None,
                name_session_on_quick_launch: None,
                color_terminal_frames: None,
                open_extensions: None,
                quick_launch_template: None,
                template_shortcuts: Default::default(),
                welcome_seen: None,
                last_whats_new_release: None,
                show_whats_new: None,
                check_announcements: None,
                idle_auto_suspend_minutes: None,
                voice_shortcut: None,
                voice_preamble: None,
                voice_input_device_uid: None,
                claude_trust_hint_dismissed: None,
                allow_claude_direct: None,
                codex_trust_hint_dismissed: None,
                muse_trust_hint_dismissed: None,
                pi_trust_hint_dismissed: None,
                antigravity_trust_hint_dismissed: None,
                grok_trust_hint_dismissed: None,
                grok_hook_hint_dismissed: None,
                antigravity_hook_hint_dismissed: None,
                tunnel_consent: None,
                auto_update_remote_hosts: None,
                last_places: Vec::new(),
                environment_history_reset: None,
                appearance: None,
                sidebar_width: None,
                host_rail_open: None,
                sound_waiting: None,
                sound_approval: None,
                sound_turn_finished: None,
                sound_ssh_sign_in: None,
                terminal_text_size: None,
            },
            "an explicit null clears selection and visits without changing settings"
        );

        // A syntactically valid reference can be stale, including an entry
        // this helm never registered. The shared selection has no existence gate.
        let at_limit = format!(
            "0f8c2b1e-6d0e-4c51-9a8e-1e2f3a4b5c6d:{}",
            "s".repeat(farhelm_proto::MAX_BARE_SESSION_ID_BYTES)
        );
        let response = harness
            .router()
            .oneshot(put(serde_json::json!({ "last_selected": at_limit })))
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::NO_CONTENT);
        let over_limit = format!("{at_limit}s");
        let response = harness
            .router()
            .oneshot(put(serde_json::json!({ "last_selected": over_limit })))
            .await
            .unwrap();
        assert_eq!(
            response.status(),
            StatusCode::BAD_REQUEST,
            "a value no session id can reach must not be parked in the shared row"
        );
        assert_eq!(
            read(&harness).await.last_selected.as_deref(),
            Some(at_limit.as_str()),
            "the refused oversize patch left the stored value alone"
        );

        let response = harness
            .router()
            .oneshot(put(serde_json::json!({ "remembered_permissions": null })))
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::NO_CONTENT);
        assert_eq!(
            read(&harness).await.remembered_permissions,
            None,
            "null clears the remembered permissions mode like any other field"
        );
        assert_eq!(
            read(&harness).await.last_selected.as_deref(),
            Some(at_limit.as_str()),
            "clearing remembered_permissions must not disturb an unrelated field"
        );

        let response = harness
            .unauthenticated_router()
            .oneshot(get())
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
        let body = axum::body::to_bytes(response.into_body(), 1024)
            .await
            .unwrap();
        assert_eq!(
            body,
            r#"{"error":"unauthenticated","code":"device_auth_required"}"#.as_bytes(),
            "the same structured refusal body every protected route answers with"
        );
    }
}
