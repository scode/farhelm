//! The save routes must see a claim regardless of which cleanup took it.
//! Drive the cleanup futures directly so cancellation drops the work itself.
//! Dropping the HTTP reply wouldn't exercise this case (R-S6GA7).

use super::*;
use crate::tensorlake::hosts::test_support::plant;
use farhelm_proto::tensorlake::{OrphanCleanup, OrphanDiscovery};
use tokio::time::timeout;

const ID: &str = "leftsandbox0000000001";
const NAME: &str = "farhelm-host-k7q2-dev-m3x9";
const KEY: &str = "tl_test_key";
const DELETED: &str = "deleted this snapshot";
const UNCERTAIN: &str = "couldn't confirm";
const PATHS: [Cleanup; 3] = [Cleanup::Host, Cleanup::Leftover, Cleanup::Builder];

/// Each entry point has its own evidence that a retry is still needed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Cleanup {
    Host,
    Leftover,
    Builder,
}

impl Cleanup {
    /// Give the same running sandbox exactly the ownership this path needs.
    /// The separate editable recipe also stands in for an unreadable row
    /// without spoiling the builder's own record.
    async fn fixture(self) -> DeleteFixture {
        let f = DeleteFixture::idle().await;
        let store = &f.harness.store;
        store
            .save_tensorlake_config(SaveSettings {
                api_key: Some(KEY.into()),
                ..Default::default()
            })
            .await
            .ok()
            .unwrap();
        tests_support::create(store, RECIPE).await;
        tests_support::create(store, "editable").await;
        seed_sandbox(&mut f.api.model(), ID, NAME, "running");
        match self {
            Self::Host => {
                plant(store, "dev", NAME, RECIPE, Some(ID)).await;
            }
            Self::Leftover => {
                let list = f.harness.state.tensorlake.orphan_sandboxes().await;
                assert!(matches!(list.discovery, OrphanDiscovery::Ok { sandboxes }
                    if sandboxes.len() == 1 && sandboxes[0].id == ID));
            }
            Self::Builder => {
                store
                    .update_tensorlake_recipe_state(RECIPE, |_, state| {
                        state.builder_sandbox_id = Some(ID.into());
                        state.record_as_made_with(&crate::tensorlake::reach::fingerprint_of(KEY));
                    })
                    .await
                    .unwrap()
                    .unwrap();
            }
        }
        f
    }

    /// Use the provider's proof to finish a successful host removal. The
    /// other two paths settle their own records before returning.
    async fn run(self, f: &DeleteFixture) -> anyhow::Result<()> {
        let service = &f.harness.state.tensorlake;
        let store = &f.harness.store;
        match self {
            Self::Host => {
                let row = store
                    .list_hosts()
                    .await?
                    .into_iter()
                    .find(|r| r.tensorlake.is_some())
                    .unwrap();
                let proof = service.delete_sandbox(&row).await?;
                store.remove_host_row(row.id, Some(&proof)).await?;
                Ok(())
            }
            Self::Leftover => service.delete_orphan(ID).await,
            Self::Builder => service
                .builds()
                .sweep_owned_sandbox_with_limit(
                    RECIPE,
                    &ApiKey::new(KEY.into()),
                    ID,
                    Some(DELETE_SWEEP_WAIT),
                )
                .await
                .map_err(|why| anyhow::anyhow!("{why}")),
        }
    }

    /// After termination the retry handle can be the only way to rediscover
    /// the snapshots. A successful leftover cleanup must also leave discovery.
    async fn check_retry(self, f: &DeleteFixture, pending: bool) {
        assert_eq!(
            f.api.model().get(ID).unwrap().status,
            SandboxStatus::Terminated
        );
        let store = &f.harness.store;
        let listed = match self {
            Self::Host => store.list_hosts().await.unwrap().iter().any(|row| {
                row.tensorlake
                    .as_ref()
                    .is_some_and(|binding| binding.sandbox_id.as_deref() == Some(ID))
            }),
            Self::Leftover => {
                let list = f.harness.state.tensorlake.orphan_sandboxes().await;
                assert_eq!(list.discovery, OrphanDiscovery::Ok { sandboxes: vec![] });
                match list.cleanups.as_slice() {
                    [] => false,
                    [row]
                        if row.id == ID
                            && matches!(row.cleanup, Some(OrphanCleanup::Failed { .. })) =>
                    {
                        true
                    }
                    other => panic!("unexpected cleanups: {other:?}"),
                }
            }
            Self::Builder => {
                store
                    .tensorlake_recipe_state(RECIPE)
                    .await
                    .unwrap()
                    .unwrap()
                    .builder_sandbox_id
                    .as_deref()
                    == Some(ID)
            }
        };
        assert_eq!(listed, pending, "{self:?}");
    }

    /// Return the live deletion parked inside the provider. Poll it again to
    /// exercise the real deadline, or drop it to simulate task cancellation.
    async fn blocked<'a>(
        self,
        f: &'a DeleteFixture,
        id: &str,
    ) -> std::pin::Pin<Box<impl Future<Output = anyhow::Result<()>> + 'a>> {
        f.api.hold_delete.send_replace(true);
        let mut sweep = Box::pin(self.run(f));
        tokio::select! {
            result = &mut sweep => panic!("{self:?} ended before deleting {id}: {result:?}"),
            reached = timeout(FINISH_WINDOW, f.api.deleting.notified()) =>
                reached.unwrap_or_else(|_| panic!("{self:?} never deleted {id}: {:?}", f.api.ops())),
        }
        assert_eq!(
            f.api.ops().last().unwrap(),
            &format!("delete_snapshot {id}")
        );
        sweep
    }
}

impl DeleteFixture {
    /// Use the provider model's IDs so the recipe validator accepts them.
    fn plant_snapshot(&self) -> String {
        self.api.model().plant_snapshot(ID)
    }

    /// Check both HTTP writers against one claim, including what a client
    /// sees and what a failed request left in the catalog.
    async fn check_saves(&self, id: &str, refusal: Option<&str>) {
        let mut save = tests_support::save();
        save.base = RecipeBase::TensorlakeSnapshot {
            snapshot_id: id.into(),
        };
        let create = serde_json::json!({"name": "new", "recipe": save});
        for (method, path, body) in [
            ("POST", "/api/tensorlake/recipes", create.to_string()),
            (
                "PUT",
                "/api/tensorlake/recipes/editable",
                serde_json::to_string(&save).unwrap(),
            ),
        ] {
            let (status, body, _) =
                timeout(Duration::from_secs(5), self.send(method, path, Some(body)))
                    .await
                    .unwrap_or_else(|_| panic!("{method} stalled: {:?}", self.api.ops()))
                    .unwrap();
            if let Some(reason) = refusal {
                assert_eq!(status, StatusCode::CONFLICT, "{method}: {body}");
                assert!(body.contains(reason), "{method}: {body}");
            } else {
                assert_eq!(status, StatusCode::OK, "{method}: {body}");
            }
        }
        let store = &self.harness.store;
        assert_eq!(
            store
                .tensorlake_recipe_spec("new")
                .await
                .unwrap()
                .map(|s| s.base),
            refusal.is_none().then(|| save.base.clone())
        );
        assert_eq!(
            store
                .tensorlake_recipe_spec("editable")
                .await
                .unwrap()
                .unwrap()
                .base,
            if refusal.is_some() {
                RecipeBase::ManagedUbuntu
            } else {
                save.base
            }
        );
    }
}

/// A sweep used to read all bases once. Hold its first deletion open and
/// save the second snapshot as a base. It must still be possible to save it
/// and the sweep must then spare it. The first is already off limits.
#[farhelm_testtrace::test(start_paused = true)]
async fn each_snapshot_takes_its_turn_with_recipe_saves() {
    for path in PATHS {
        let f = path.fixture().await;
        let first = f.plant_snapshot();
        let next = f.plant_snapshot();
        let sweep = path.blocked(&f, &first).await;
        f.check_saves(&first, Some("is deleting this snapshot"))
            .await;
        f.check_saves(&next, None).await;
        f.api.hold_delete.send_replace(false);
        sweep.await.unwrap();
        path.check_retry(&f, false).await;
        assert_eq!(f.api.model().snapshots.len(), 1);
        assert_eq!(f.api.model().snapshots[0].id, next);
        assert_eq!(f.api.count("delete_snapshot"), 1);
    }
}

/// Once a request is sent, losing the answer says nothing about whether
/// Tensorlake acted. Neither timeout nor dropping the sweep may allow a
/// save, and the refusal must distinguish uncertainty from ongoing work.
#[farhelm_testtrace::test(start_paused = true)]
async fn interrupted_snapshot_deletions_refuse_saves_as_unconfirmed() {
    for path in PATHS {
        for cancel in [false, true] {
            let f = path.fixture().await;
            let id = f.plant_snapshot();
            let sweep = path.blocked(&f, &id).await;
            if cancel {
                drop(sweep);
            } else {
                let error = timeout(FINISH_WINDOW, sweep)
                    .await
                    .unwrap()
                    .unwrap_err()
                    .to_string();
                assert!(
                    error.contains("did not answer within")
                        || error.contains("did not finish in time"),
                    "{error}"
                );
                path.check_retry(&f, true).await;
            }
            f.check_saves(&id, Some(UNCERTAIN)).await;
        }
    }
}

/// A conflict can mean a competing deletion. A later rejection cannot
/// undo that possibility. A 404 under the listing key settles absence.
#[farhelm_testtrace::test(start_paused = true)]
async fn snapshot_delete_answers_decide_which_bases_can_be_saved() {
    for path in PATHS {
        for (answers, refusal) in [
            (&[200][..], Some(DELETED)),
            (&[404], Some(DELETED)),
            (&[401], None),
            (&[422], None),
            (&[409, 401, 422], Some(UNCERTAIN)),
        ] {
            let f = path.fixture().await;
            let id = f.plant_snapshot();
            let entry = format!("delete_snapshot {id}");
            for (attempt, &status) in answers.iter().enumerate() {
                if status != 200 {
                    f.api
                        .fail_once(&entry, TensorlakeError::from_status(status, String::new()));
                }
                let result = path.run(&f).await;
                assert_eq!(
                    f.api.count("delete_snapshot"),
                    attempt + 1,
                    "{path:?} {answers:?}"
                );
                assert!(f.api.ops().contains(&entry));
                let gone = matches!(status, 200 | 404);
                assert_eq!(result.is_ok(), gone, "{path:?} {status}: {result:?}");
                path.check_retry(&f, !gone).await;
                f.check_saves(&id, refusal).await;
            }
        }
    }
}

/// One broken row should only block work that needs that column. Include
/// a foreign snapshot so an empty sweep has to filter by sandbox first.
#[farhelm_testtrace::test(start_paused = true)]
async fn cleanup_reads_only_the_recipe_columns_its_snapshots_need() {
    for path in PATHS {
        for settings in [true, false] {
            for has_snapshot in [true, false] {
                let f = path.fixture().await;
                let store = &f.harness.store;
                if settings {
                    tests_support::replace_spec(store, "editable", "{}").await;
                    assert!(store.tensorlake_recipe_spec("editable").await.is_err());
                } else {
                    tests_support::break_build_state(store, "editable").await;
                }
                let foreign = f.api.model().plant_snapshot("other");
                if has_snapshot {
                    f.plant_snapshot();
                    f.plant_snapshot();
                }
                let blocked = has_snapshot && (settings || path == Cleanup::Builder);
                let result = path.run(&f).await;
                assert_eq!(result.is_err(), blocked, "{path:?} {result:?}");
                path.check_retry(&f, blocked).await;
                assert_eq!(f.api.count("list_snapshots"), 1);
                assert_eq!(
                    f.api.count("delete_snapshot"),
                    if has_snapshot && !blocked { 2 } else { 0 }
                );
                let model = f.api.model();
                assert_eq!(model.snapshots[0].id, foreign);
                assert_eq!(model.snapshots.len(), if blocked { 3 } else { 1 });
            }
        }
    }
}

/// A recipe can become unreadable after a deletion has started. The
/// sweep must stop at the next snapshot and report the partial deletion.
#[farhelm_testtrace::test(start_paused = true)]
async fn unreadable_settings_after_the_first_delete_stop_the_rest() {
    for path in PATHS {
        let f = path.fixture().await;
        let first = f.plant_snapshot();
        let second = f.plant_snapshot();
        let sweep = path.blocked(&f, &first).await;
        tests_support::replace_spec(&f.harness.store, "editable", "{}").await;
        f.api.hold_delete.send_replace(false);
        let error = sweep.await.unwrap_err().to_string();
        if path != Cleanup::Builder {
            path.check_retry(&f, true).await;
            // The retry sees only the second snapshot. It mustn't tell
            // the user that the first one was spared.
            let retry = path.run(&f).await.unwrap_err().to_string();
            for message in [error, retry] {
                assert!(
                    message.contains("left the remaining snapshots alone"),
                    "{message}"
                );
                assert!(message.contains("editable"), "{message}");
            }
        }
        path.check_retry(&f, true).await;
        assert_eq!(f.api.count("delete_snapshot"), 1);
        assert_eq!(f.api.model().snapshots[0].id, second);
    }
}
