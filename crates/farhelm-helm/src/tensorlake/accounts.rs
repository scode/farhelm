//! Two Tensorlake accounts behind one API, for tests about a replaced key.
//!
//! A single fake answers every key alike, so it cannot show the mistake these
//! tests are about: "not found" from an account that never had the sandbox.
//! Here each key leads to the fake of its own account, several keys can lead
//! to the same one, and a key of neither is refused with 403, as a revoked key
//! is.

use super::api::{
    ApiKey, CreateSandbox, CreatedSandbox, CreatedSnapshot, SandboxInfo, SandboxPage, SnapshotInfo,
    SnapshotList, SnapshotType, TensorlakeApi, TensorlakeError,
};
use std::sync::Arc;

struct Account {
    keys: Vec<&'static str>,
    api: Arc<dyn TensorlakeApi>,
    /// The key the account's own fake is asked with, whichever led here.
    inner: &'static str,
}

/// See the module docs.
#[derive(Default)]
pub(crate) struct Accounts(Vec<Account>);

impl Accounts {
    /// Add the account that `keys` lead to. Its fake is always asked with
    /// `inner`, because a fake may assert the one key it knows.
    pub(crate) fn with(
        mut self,
        keys: &[&'static str],
        inner: &'static str,
        api: Arc<dyn TensorlakeApi>,
    ) -> Self {
        let keys = keys.to_vec();
        self.0.push(Account { keys, api, inner });
        self
    }

    fn account(&self, key: &ApiKey) -> Result<(&dyn TensorlakeApi, ApiKey), TensorlakeError> {
        self.0
            .iter()
            .find(|account| account.keys.contains(&key.expose()))
            .map(|account| (&*account.api, ApiKey::new(account.inner.into())))
            .ok_or_else(|| TensorlakeError::Auth {
                status: 403,
                message: String::new(),
            })
    }
}

#[async_trait::async_trait]
impl TensorlakeApi for Accounts {
    async fn list_sandboxes(
        &self,
        key: &ApiKey,
        cursor: Option<&str>,
    ) -> Result<SandboxPage, TensorlakeError> {
        let (api, key) = self.account(key)?;
        api.list_sandboxes(&key, cursor).await
    }
    async fn get_sandbox(&self, key: &ApiKey, name: &str) -> Result<SandboxInfo, TensorlakeError> {
        let (api, key) = self.account(key)?;
        api.get_sandbox(&key, name).await
    }
    async fn create_sandbox(
        &self,
        key: &ApiKey,
        request: &CreateSandbox,
    ) -> Result<CreatedSandbox, TensorlakeError> {
        let (api, key) = self.account(key)?;
        api.create_sandbox(&key, request).await
    }
    async fn suspend_sandbox(&self, key: &ApiKey, name: &str) -> Result<(), TensorlakeError> {
        let (api, key) = self.account(key)?;
        api.suspend_sandbox(&key, name).await
    }
    async fn resume_sandbox(&self, key: &ApiKey, name: &str) -> Result<(), TensorlakeError> {
        let (api, key) = self.account(key)?;
        api.resume_sandbox(&key, name).await
    }
    async fn terminate_sandbox(&self, key: &ApiKey, name: &str) -> Result<(), TensorlakeError> {
        let (api, key) = self.account(key)?;
        api.terminate_sandbox(&key, name).await
    }
    async fn create_snapshot(
        &self,
        key: &ApiKey,
        sandbox: &str,
        kind: SnapshotType,
    ) -> Result<CreatedSnapshot, TensorlakeError> {
        let (api, key) = self.account(key)?;
        api.create_snapshot(&key, sandbox, kind).await
    }
    async fn get_snapshot(&self, key: &ApiKey, id: &str) -> Result<SnapshotInfo, TensorlakeError> {
        let (api, key) = self.account(key)?;
        api.get_snapshot(&key, id).await
    }
    async fn list_snapshots(&self, key: &ApiKey) -> Result<SnapshotList, TensorlakeError> {
        let (api, key) = self.account(key)?;
        api.list_snapshots(&key).await
    }
    async fn delete_snapshot(&self, key: &ApiKey, id: &str) -> Result<(), TensorlakeError> {
        let (api, key) = self.account(key)?;
        api.delete_snapshot(&key, id).await
    }
}

/// Save `key` as the user would, or clear the saved one.
pub(crate) async fn save_key(store: &crate::store::HelmStore, key: Option<&str>) {
    store
        .save_tensorlake_config(farhelm_proto::tensorlake::SaveSettings {
            api_key: key.map(Into::into),
            clear_api_key: key.is_none(),
            create_without_asking: None,
        })
        .await
        .map_err(|_| "save failed")
        .expect("save the API key");
}

/// Make the saved account unreadable, which is not the same as no key.
pub(crate) async fn break_account(store: &crate::store::HelmStore) {
    store
        .conn()
        .call("break the account fixture", |conn| {
            conn.execute("UPDATE tensorlake_account SET config = '{'", [])?;
            Ok(())
        })
        .await
        .unwrap();
    assert!(store.tensorlake_config().await.is_err(), "premise");
}
