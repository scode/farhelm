//! The one error type: a message for stderr and the exit status the contract gives it.

/// A failed or refused operation, or a usage error.
///
/// The code is the process exit status: 1 for "the operation failed or was refused" and 2 for "the arguments were
/// wrong". The one other status is 10, `settings wait` running out of time while still paused. Callers (the landing
/// monitor, the executors' instructions) branch on the status, never on the message, so the message is free to name
/// paths and git's own words.
#[derive(Debug)]
pub struct Failure {
    pub code: u8,
    pub message: String,
    /// Whether the same command may well succeed some minutes later, because the remote was busy or unreachable.
    pub temporary: bool,
}

impl Failure {
    /// Exit status 1: the operation failed or was refused.
    pub fn failed(message: impl Into<String>) -> Self {
        Self {
            code: 1,
            message: message.into(),
            temporary: false,
        }
    }

    /// Marks the failure as one that waiting may cure, if `temporary`.
    pub fn temporary(self, temporary: bool) -> Self {
        Self { temporary, ..self }
    }

    /// Exit status 2: the command line itself was wrong.
    pub fn usage(message: impl Into<String>) -> Self {
        Self {
            code: 2,
            message: message.into(),
            temporary: false,
        }
    }

    /// Replaces every occurrence of the configured remote in the message with `<records remote>`.
    ///
    /// Git quotes the remote URL in its errors and push reports, and an Artifacts URL carries the Cloudflare account
    /// id. Failure messages end up in agents' logs and reports, which may be published, so the URL never appears in
    /// one. A remote that is not a URL (a local bare repo in tests) is replaced the same way.
    ///
    /// The remote's host (between `://` and the next `/`) is replaced too, as `<records host>`: network errors name the
    /// bare host (`Could not resolve host: <account id>.artifacts.cloudflare.net`) without the rest of the URL.
    ///
    /// The account id is also replaced on its own, since a server's error text may name just that ([`redact`]).
    pub fn redact_remote(self, remote: &str) -> Self {
        Self {
            message: redact(&self.message, remote, None),
            ..self
        }
    }

    /// Prefixes the message with what the tool was doing, keeping everything else.
    pub fn context(self, doing: &str) -> Self {
        Self {
            message: format!("{doing}: {}", self.message),
            ..self
        }
    }
}

/// `text` without the remote's URL, its host, the account id in an Artifacts host, and `token` (whole, or only the part
/// before its `?expires=`, which is the secret).
///
/// Apply it before cutting text to a length: half a secret no longer matches and would stay in.
pub fn redact(text: &str, remote: &str, token: Option<&str>) -> String {
    let mut text = text.to_string();
    let mut hide = |secret: &str, name: &str| {
        if !secret.is_empty() {
            text = text.replace(secret, name);
        }
    };
    if let Some(token) = token {
        hide(token, "<token>");
        hide(token.split('?').next().unwrap_or_default(), "<token>");
    }
    hide(remote, "<records remote>");
    if let Some((_, rest)) = remote.split_once("://") {
        let host = rest.split('/').next().unwrap_or_default();
        hide(host, "<records host>");
        if let Some((account, _)) = host.split_once(".artifacts.") {
            hide(account, "<account id>");
        }
    }
    text
}

#[cfg(test)]
mod tests {
    use super::*;

    /// An Artifacts-style remote is replaced whole wherever git quotes it (with or without a trailing slash), and its
    /// host alone where a network error names only the host, since both carry the account id.
    #[test]
    fn redaction_covers_the_url_and_its_host() {
        let remote = "https://0123abcd.artifacts.cloudflare.net/git/records/agent-records.git";
        let failure = Failure::failed(format!(
            "fatal: unable to access '{remote}/': Could not resolve host: 0123abcd.artifacts.cloudflare.net; \
             also {remote}"
        ))
        .redact_remote(remote);
        assert!(!failure.message.contains("0123abcd"), "{}", failure.message);
        assert_eq!(
            failure.message,
            "fatal: unable to access '<records remote>/': Could not resolve host: <records host>; also <records remote>"
        );
        assert_eq!(failure.code, 1);
    }

    /// A server's text can name the account without the host, or echo the request's token with or without its suffix.
    #[test]
    fn redaction_covers_a_bare_account_id_and_the_token() {
        let text = redact(
            "account 0123abcd over quota; bad header: Bearer art_v1_s3cret?expires=17; art_v1_s3cret",
            "https://0123abcd.artifacts.cloudflare.net/git/r.git",
            Some("art_v1_s3cret?expires=17"),
        );
        assert_eq!(
            text,
            "account <account id> over quota; bad header: Bearer <token>; <token>"
        );
    }

    /// A local-path remote (tests, or a bare repo on disk) has no host and is replaced as a whole string.
    #[test]
    fn local_path_remotes_are_replaced_whole() {
        let failure = Failure::failed("fatal: '/srv/r.git' does not appear to be a git repository")
            .redact_remote("/srv/r.git");
        assert_eq!(
            failure.message,
            "fatal: '<records remote>' does not appear to be a git repository"
        );
    }
}
