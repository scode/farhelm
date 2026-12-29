//! Machine-read tokens the helm's HTTP API hands its client.
//!
//! The helm's error bodies are prose shown verbatim, and its replies are JSON
//! the UI decodes into its own types, so some of the places where the UI
//! BRANCHES on something the helm sends are bare strings: a marker in an
//! error body, a header, a code in an error envelope, one label in the host
//! list. Each one used to be spelled separately in both crates with nothing
//! tying the two together: the helm's tests pinned its side, the UI's unit tests pinned its
//! own copy, and the browser suite that would have noticed a mismatch was not
//! part of CI. A rename on one side would therefore have compiled, passed, and quietly
//! switched the UI's decision to its fallback. Defining them once here makes
//! that rename a single edit.
//!
//! Not covered: whole enums the UI mirrors by hand from the helm's JSON (host
//! phases, provisioning step statuses and the like). Those are typed fields
//! of reply shapes the UI declares on its own, a wider arrangement than a
//! handful of tokens.
//!
//! These are wire contracts, not implementation details: changing one here is
//! a change to what the API promises. That is why tests that pin the exact
//! bytes keep spelling them out rather than importing these constants, so an
//! accidental edit here fails a test instead of silently moving both sides.

/// Response header marking a refused request as a failed precondition the
/// client should answer by re-reading, not by showing a permanent error.
///
/// The helm sets it on a 409 whose request named a connection the host is no
/// longer on (farhelm-helm's `precondition` module has the full contract), with
/// the value [`PRECONDITION_INCARNATION`]. A 409 WITHOUT it is some other
/// conflict and must not be answered by re-reading.
///
/// A header rather than a marker in the body because the body can carry a
/// remote supervisor's text verbatim, and a supervisor must not be able to
/// make the client act. Only the helm's own response code sets headers, so
/// this signal is the helm's alone.
pub const PRECONDITION_HEADER: &str = "x-farhelm-precondition";

/// The one value of [`PRECONDITION_HEADER`]: the request was prepared against
/// a connection that has since been replaced.
pub const PRECONDITION_INCARNATION: &str = "incarnation";

/// Response header that marks a failed create as provably never accepted.
///
/// Carried only when the helm can prove the create was not accepted: it failed
/// locally before any create frame was dispatched, or the supervisor refused
/// it durably ([`crate::ErrorKind::CheckoutConflict`]). That settles the
/// request's intent key, so the client may drop the attempt; a new one takes
/// another explicit submission. Its absence means "unresolved": the create may
/// have landed, and a retry must replay the same key. The only value it ever
/// carries is [`CREATE_OUTCOME_DEFINITELY_UNACCEPTED`].
pub const CREATE_OUTCOME_HEADER: &str = "x-farhelm-create-outcome";

/// The one value of [`CREATE_OUTCOME_HEADER`].
pub const CREATE_OUTCOME_DEFINITELY_UNACCEPTED: &str = "definitely-unaccepted";

/// Response header that marks a failed attachment upload as provably never
/// published.
///
/// The helm sets it only from its own typed knowledge, never from a
/// supervisor's words; R-YFS7C lists the cases. A client that reads it may tell
/// the user that nothing was stored, whatever the status. Without it a 5xx
/// means "unresolved": the file may be on the host although no path came back
/// (R-632BV). The only value it carries is
/// [`UPLOAD_OUTCOME_DEFINITELY_UNPUBLISHED`].
pub const UPLOAD_OUTCOME_HEADER: &str = "x-farhelm-upload-outcome";

/// The one value of [`UPLOAD_OUTCOME_HEADER`].
pub const UPLOAD_OUTCOME_DEFINITELY_UNPUBLISHED: &str = "definitely-unpublished";

/// Response header marking a refused launch as a YOLO launch on a host the
/// user has not set to start YOLO launches without asking, which the client may retry
/// only after an explicit confirmation, with the request's
/// `confirm_yolo` set.
///
/// A header rather than a marker in the body for the reason
/// [`PRECONDITION_HEADER`] is one: only the helm's own response code sets
/// headers, so a supervisor's text cannot make the client ask. The refused
/// launch was never dispatched, so the response also carries
/// [`CREATE_OUTCOME_HEADER`]. The only value it carries is
/// [`YOLO_CONFIRMATION_REQUIRED`].
pub const YOLO_CONFIRMATION_HEADER: &str = "x-farhelm-yolo-confirmation";
/// The one value of [`YOLO_CONFIRMATION_HEADER`].
pub const YOLO_CONFIRMATION_REQUIRED: &str = "confirmation-required";
/// Marks an uninstall planning refusal whose safe next action is to remove
/// the host from Farhelm's list. Only the helm sets this header; a remote
/// diagnostic in the response body cannot offer a destructive UI action.
pub const UNINSTALL_REMEDY_HEADER: &str = "x-farhelm-uninstall-remedy";
/// The one value of [`UNINSTALL_REMEDY_HEADER`].
pub const UNINSTALL_REMEDY_REMOVE: &str = "remove-host";
/// Marks a refused host removal whose reason is the containers or recipe images
/// that need the host. The client may then ask whether the host can be forgotten
/// with them (`POST /api/hosts/{id}/forget-check`). Only the user's Remove gets
/// it, and only from the helm's own typed refusal, so no agent and no text from
/// a host can lead to that question.
pub const REMOVE_REMEDY_HEADER: &str = "x-farhelm-remove-remedy";
/// The one value of [`REMOVE_REMEDY_HEADER`].
pub const REMOVE_REMEDY_CHECK_FORGET: &str = "check-forget";
/// Only the helm's own reply deadline can say that an SSH Remove or
/// confirmed Forget continues. A timeout from the work itself is a failure.
pub const REMOVAL_TIMEOUT_HEADER: &str = "x-farhelm-removal-timeout";
/// The one value of [`REMOVAL_TIMEOUT_HEADER`].
pub const REMOVAL_REPLY_BOUND: &str = "helm-reply-bound";
/// Marks a Suspend or Resume refused only because another operation on that
/// host (setup, an update, removal, an edit, another Suspend or Resume) still
/// holds it. A launch waking its host retries on this marker alone (R-A4G88),
/// so a 409 without it ends the launch, even where waiting would help. Only
/// the helm sets this header, from its own typed refusal, so neither a
/// provider's text nor a supervisor's reply can make a client wait. The only
/// value it carries is [`HOST_BUSY_OPERATION`].
pub const HOST_BUSY_HEADER: &str = "x-farhelm-host-busy";
/// The one value of [`HOST_BUSY_HEADER`].
pub const HOST_BUSY_OPERATION: &str = "operation-in-progress";
/// Marks an environment session Delete on which nothing was decided because
/// the environment's own Farhelm could not be asked (the sandbox or container
/// is suspended, paused or unreachable, or runs a Farhelm this helm cannot
/// talk to) or did not answer in time. The marker asks a client to offer the
/// warned whole-environment Delete, never to destroy anything on its own. The
/// desktop app does not handle it yet. Only the helm sets this header, from its own typed refusal. The only value
/// it carries is [`ENVIRONMENT_UNASKED`].
pub const ENVIRONMENT_UNASKED_HEADER: &str = "x-farhelm-environment-unasked";
/// The one value of [`ENVIRONMENT_UNASKED_HEADER`].
pub const ENVIRONMENT_UNASKED: &str = "nothing-decided";
/// A guarded Delete could not verify what still runs (R-R013M).
pub const DELETE_CONFIRM_UNCONDITIONAL_HEADER: &str = "x-farhelm-delete-confirm-unconditional";
/// Delete found an unreadable launch record (R-R013M).
pub const DELETE_CONFIRM_FORCE_HEADER: &str = "x-farhelm-delete-confirm-force";
/// The shared value of the two confirmation headers (R-R013M).
pub const DELETE_CONFIRMATION_REQUIRED: &str = "confirmation-required";
/// A recipe Delete found an absent image tag from an unanswered capture.
pub const RECIPE_CAPTURE_CONFIRMATION_HEADER: &str = "x-farhelm-recipe-capture-confirmation";
/// The recipe Delete may forget that capture only with explicit consent.
pub const RECIPE_CAPTURE_CONFIRMATION_REQUIRED: &str = "confirmation-required";
/// Marks the 409 of a host or recipe Delete that no saved Tensorlake key can
/// confirm, so that the app may offer to forget the entry (R-V61JM, R-ZSN74).
/// A host's reply has the reason as plain text, a recipe's has a
/// [`crate::tensorlake::UnconfirmedCleanup`].
pub const TENSORLAKE_FORGET_HEADER: &str = "x-farhelm-tensorlake-forget";
/// The one value of [`TENSORLAKE_FORGET_HEADER`].
pub const TENSORLAKE_FORGET_OFFERED: &str = "deletion-unconfirmed";
/// Marks a recipe Delete refused because hosts use the recipe. The body is a
/// [`crate::recipes::RecipeInUse`] that lists all of them. The marker tells
/// this 409 apart from the route's others (R-S8BCN).
pub const RECIPE_IN_USE_HEADER: &str = "x-farhelm-recipe-in-use";
/// The one value of [`RECIPE_IN_USE_HEADER`].
pub const RECIPE_IN_USE: &str = "hosts-listed";
/// Identifies the 504 from Stop and suspend's helm reply deadline. The work
/// may still finish after this reply, so clients can show a notice and let
/// the pushed host state settle it.
pub const STOP_AND_SUSPEND_TIMEOUT_HEADER: &str = "x-farhelm-stop-and-suspend-timeout";
/// The only value of [`STOP_AND_SUSPEND_TIMEOUT_HEADER`].
pub const STOP_AND_SUSPEND_REPLY_BOUND: &str = "helm-reply-bound";

/// Stop finished cleanly and the subsequent Suspend failed. The status
/// belongs to Suspend and can itself be a timeout.
pub const STOP_AND_SUSPEND_SUSPEND_FAILED_HEADER: &str =
    "x-farhelm-stop-and-suspend-suspend-failed";
/// The only value of [`STOP_AND_SUSPEND_SUSPEND_FAILED_HEADER`].
pub const STOP_AND_SUSPEND_SUSPEND_FAILED: &str = "stop-complete";

/// Stop returned a cleanup notice, so the helm never asked for Suspend.
pub const STOP_AND_SUSPEND_CLEANUP_INCOMPLETE_HEADER: &str =
    "x-farhelm-stop-and-suspend-cleanup-incomplete";
/// The only value of [`STOP_AND_SUSPEND_CLEANUP_INCOMPLETE_HEADER`].
pub const STOP_AND_SUSPEND_CLEANUP_INCOMPLETE: &str = "suspension-skipped";

/// Marks a failed Replace whose new session exists: what failed came after its
/// create, which is removing the source or copying its group, pin or mute.
///
/// A client must then not say that nothing started, since launching again would
/// put a second replacement beside the first. Only the helm's own typed error
/// sets it. Its absence proves nothing: the reply bound covers the create and
/// the removal together, so a slow removal ends in the ordinary timeout reply
/// although the new session exists (R-WBB7X).
pub const REPLACEMENT_HEADER: &str = "x-farhelm-replacement";
/// The one value of [`REPLACEMENT_HEADER`].
pub const REPLACEMENT_EXISTS: &str = "exists";
/// Marks a 504 while the helm keeps waiting for a session action (R-JEEEJ).
/// A timeout reported by the supervisor or a lost create answer can have
/// the same status, but the helm has finished waiting in those cases.
pub const HOST_REPLY_BOUND_HEADER: &str = "x-farhelm-reply-bound";
/// The only value of [`HOST_REPLY_BOUND_HEADER`].
pub const HOST_REPLY_BOUND: &str = "helm-reply-bound";

/// Both Restart actions can end with a 500 after dispatch if the host's
/// answer is lost or unusable. The helm has finished waiting in this case
/// (R-JEEEJ). Repeating the request could restart the agent twice.
pub const RESTART_OUTCOME_HEADER: &str = "x-farhelm-restart";
/// The only value of [`RESTART_OUTCOME_HEADER`].
pub const RESTART_UNCONFIRMED: &str = "unconfirmed";

/// Restart with… could not find the requested custom agent in the helm's catalog.
/// A missing session also gives a 404, but adding a registration cannot fix that.
pub const RESTART_REGISTRATION_HEADER: &str = "x-farhelm-restart-registration";
/// The only value of [`RESTART_REGISTRATION_HEADER`].
pub const RESTART_REGISTRATION_MISSING: &str = "missing";

/// The host-list `cause` for a local row whose supervisor is not running.
///
/// This tag selects the local remedy (R-8E43S).
pub const LOCAL_SUPERVISOR_NOT_RUNNING: &str = "local-supervisor-not-running";

/// Direct SSH found Farhelm stopped, missing or not executable on an entry
/// Update accepts. The UI can offer Update without parsing error text.
pub const REMOTE_SUPERVISOR_STOPPED: &str = "remote-supervisor-stopped";

/// The `code` of the JSON body the helm's device-authentication boundary
/// answers an unauthenticated request with.
///
/// Only that middleware emits it. A remote supervisor's error text reaches the
/// client verbatim and could spell this JSON, but the helm never answers a
/// supervisor's refusal with 401 (farhelm-helm's `http_error` translates its
/// `Unauthorized` to 502), and the UI only reads this code off a 401.
pub const AUTH_REQUIRED_CODE: &str = "device_auth_required";

/// Response header carrying the helm's build version on every reply.
///
/// The removed browser UI compared it with its own build to notice version
/// skew. No Farhelm client reads it today, since the desktop app embeds its
/// own helm; the release workflow's check of a published binary reads it from
/// the helm that binary starts. Lowercase because the helm
/// builds the header name with `HeaderName::from_static`, which rejects
/// uppercase.
pub const BUILD_STAMP_HEADER: &str = "x-farhelm-build";
