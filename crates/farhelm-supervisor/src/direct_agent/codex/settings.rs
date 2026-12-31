//! Codex has no immediate RPC for the slash menu's model and effort choices.
//! The next user turn carries them. Its acceptance and the report of the
//! resulting thread settings can arrive in either order. Only together do
//! they establish the pair plain Restart should keep. Stable connections
//! needn't announce a change, so read the root's metadata on acceptance
//! unless a settings notification already supplied the answer.
//!
//! Model discovery is local to this provider and run. It supplies the slash
//! menu and attachment capabilities, never the helm's launch catalog.
//!
//! Context follows the effective model, including a turn-only reroute.
//! Keep it alongside the settings so the viewer sees a model change and
//! the loss of the old reading in the same metadata replacement.

use farhelm_proto::direct_agent::{
    ConfigCategory, ConfigChoice, ConfigOption, ContextSource, ContextUsage, DIRECT_AGENT_MAX_LIST,
    DirectAgentOutput, MidTurnBehavior, ModeInfo, NoticeKind, SelectionPhase, SessionMeta,
    UnverifiedSelection,
};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use super::{Call, CodexDriver, MAX_PENDING, root_id};

use crate::{
    direct_agent::{
        driver::{Effects, LaunchPlan},
        transcript::{context_fits, fits_stream_id},
    },
    store::DirectConfigOverrides,
};

// A server can return an endless sequence of nonempty cursors, even with
// no models. Limit both the number of requests and the checkpoint space
// taken by the fields we keep.
const MAX_PAGES: usize = 16;
const MAX_CATALOG_BYTES: usize = 128 * 1024;

/// Only the model's wire name can select it on a thread. The catalog row
/// ID and display label can both differ from that name.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Model {
    model: String,
    label: String,
    efforts: Vec<String>,
    default_effort: Option<String>,
    audio: bool,
    image: bool,
}

impl Model {
    /// Unknown modalities give no authority to submit files. A default effort
    /// is usable as an override only if the same row offers it as a choice.
    fn read(row: &Value) -> Option<Self> {
        let model = identifier(&row["model"])?;
        let supported = row["supportedReasoningEfforts"].as_array()?;
        if supported.len() > DIRECT_AGENT_MAX_LIST {
            return None;
        }
        let efforts = supported
            .iter()
            .map(|effort| identifier(&effort["reasoningEffort"]))
            .collect::<Option<Vec<_>>>()?;
        let modalities = row["inputModalities"].as_array();
        let supports =
            |kind: &str| modalities.is_some_and(|values| values.iter().any(|value| value == kind));
        Some(Self {
            label: identifier(&row["displayName"]).unwrap_or_else(|| model.clone()),
            model,
            default_effort: identifier(&row["defaultReasoningEffort"])
                .filter(|id| efforts.contains(id)),
            efforts,
            audio: supports("audio"),
            image: supports("image"),
        })
    }
}

/// Never shorten a choice. Its exact value goes back on the wire.
fn identifier(value: &Value) -> Option<String> {
    value
        .as_str()
        .filter(|id| fits_stream_id(id) && !id.trim().is_empty())
        .map(str::to_owned)
}

/// Legacy viewers compare IDs to decide whether a choice took effect.
/// Even the placeholder can be a real ID. With N choices and one attempt,
/// at least one of these N + 2 short labels cannot match either.
fn unknown_value(choices: &[ConfigChoice], attempted: Option<&str>) -> String {
    let mut label = "Unknown".to_owned();
    for n in 1..=choices.len() + 1 {
        if attempted != Some(label.as_str()) && choices.iter().all(|choice| choice.id != label) {
            break;
        }
        label = format!("Unknown ({n})");
    }
    label
}

/// Absent fields in a request leave that part of the choice to Codex.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Pair {
    model: Option<String>,
    effort: Option<String>,
}

impl Pair {
    /// The opening response uses reasoningEffort. A settings notification
    /// uses effort. A reported null is a valid default for either.
    fn reported(value: &Value, field: &str) -> Option<Self> {
        Some(Self {
            model: Some(identifier(&value["model"])?),
            effort: match value.get(field)? {
                Value::Null => None,
                other => Some(identifier(other)?),
            },
        })
    }

    /// A provider fills in omitted settings. Only explicit requests can
    /// disagree with the report.
    fn confirmed_by(&self, report: &Self) -> bool {
        (self.model.is_none() || self.model == report.model)
            && (self.effort.is_none() || self.effort == report.effort)
    }

    fn valid(&self) -> bool {
        self.model.as_deref().is_none_or(fits_stream_id)
            && self.effort.as_deref().is_none_or(fits_stream_id)
    }
}

/// At most one turn/start is outstanding. A newer choice made while it
/// runs belongs to the next start and must survive this one's rejection.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Sent {
    requested: Pair,
    accepted: bool,
    report_at: Option<u64>,
    /// Only this exact answer might reflect the old thread defaults.
    /// A missing baseline gives no reason to retry a mismatch.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    before: Option<Pair>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    check: Option<Check>,
}

impl Sent {
    /// Whether this only changes the effort of `active`, the model Codex
    /// last reported. A reading then fits both the old and the new pair.
    fn keeps(&self, active: &Option<String>) -> bool {
        self.requested.model == *active
            && self
                .before
                .as_ref()
                .is_some_and(|before| before.model == *active)
    }
}

/// Only an accepted local start can own a check. Completion can retire
/// its turn while the RPC is outstanding. Keep the local turn number
/// and root until settlement so adoption can check both identities.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
enum Check {
    Reading {
        id: u64,
        root: String,
        turn: u64,
        may_retry: bool,
        /// Once a new start has to wait after completion, cap its wait
        /// independently of the RPC's ordinary 60 second deadline.
        deadline_ms: Option<u64>,
    },
    /// The first read reported the old pair. No RPC is outstanding
    /// until this same turn completes.
    RetryAtCompletion { root: String, turn: u64 },
    /// A format 11 supervisor waited only for a notification. Replay
    /// may still deliver it before the first admitted live step.
    Legacy,
}

/// A malformed reroute still invalidates the previous model's media
/// capabilities. Never look up a display fallback as a real model ID.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(super) enum Reroute {
    Known(String),
    Unknown,
}

impl Reroute {
    /// Keep only the bounded destination, even if this turn has to
    /// wait for a reply on its predecessor before it can be shown.
    pub(super) fn reported(params: &Value) -> Self {
        identifier(&params["toModel"]).map_or(Self::Unknown, Self::Known)
    }

    /// A restored turn can't supply a model ID the live parser would reject.
    pub(super) fn valid(&self) -> bool {
        match self {
            Self::Known(id) => fits_stream_id(id) && !id.trim().is_empty(),
            Self::Unknown => true,
        }
    }
}

/// Codex reports signed counts. Use the stream's range checks too,
/// both on live input and when reading an optional checkpoint field.
fn context_pair(used: &Value, size: &Value) -> Option<ContextUsage> {
    ContextUsage::new(
        used.as_i64()?.try_into().ok()?,
        size.as_i64()?.try_into().ok()?,
    )
}

/// Freeze the pair and estimate tag independently of the viewer protocol.
/// A damaged reading costs only the meter, never the session. Zero
/// usage can't have come from a call with positive input.
pub(super) mod saved_context {
    use super::*;

    /// Keep the format 13 shape for ordinary readings, including
    /// after the operation which produced an estimate has retired.
    pub(in crate::direct_agent::codex) fn serialize<S: serde::Serializer>(
        context: &Option<ContextUsage>,
        serializer: S,
    ) -> Result<S::Ok, S::Error> {
        context
            .map(|pair| {
                let mut value = json!({"used":pair.used,"size":pair.size});
                if pair.source == ContextSource::CodexEstimate {
                    value["source"] = json!("codex_estimate");
                }
                value
            })
            .serialize(serializer)
    }

    /// Accept only the exact object a format 13 or 17 writer can produce.
    /// In particular, don't decode positional arrays as field pairs.
    pub(in crate::direct_agent::codex) fn deserialize<'de, D: serde::Deserializer<'de>>(
        deserializer: D,
    ) -> Result<Option<ContextUsage>, D::Error> {
        let value = Value::deserialize(deserializer)?;
        Ok(value
            .as_object()
            .and_then(|fields| {
                let mut pair = context_pair(&value["used"], &value["size"])?;
                match fields.len() {
                    2 => {}
                    3 if value["source"] == "codex_estimate" => {
                        pair.source = ContextSource::CodexEstimate
                    }
                    _ => return None,
                }
                Some(pair)
            })
            .filter(|pair| pair.used > 0))
    }
}

/// The checkpoint retains all three stages of a pick. `pending` belongs
/// to the next start, `sent` to an unconfirmed start and `saved` to the
/// last confirmed switch. The reported thread settings can differ from
/// all three, e.g. when a provider clamps a requested effort.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Settings {
    /// Include the operation in every full replacement, even a settings
    /// notification interleaved with the compaction item.
    #[serde(default, skip_serializing_if = "super::compact::State::empty")]
    pub(super) compact: super::compact::State,
    models: Vec<Model>,
    pages: usize,
    cursor: Option<String>,
    guarded: Option<bool>,
    active: Pair,
    reroute: Option<Reroute>,
    /// Latest call on the effective model. An unsent pick has no
    /// bearing on this reading or the model that produced it.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        with = "saved_context"
    )]
    pub(super) context: Option<ContextUsage>,
    /// Output may have skipped a turn-only reroute. A thread settings
    /// report establishes the defaults but can't reconstruct that turn.
    /// Keep this separate from clock uncertainty: an intact replay can
    /// have no timestamps. It affects only the meter.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub(super) context_interrupted: bool,
    pending: Option<Pair>,
    sent: Option<Sent>,
    /// For display only. In particular, this says nothing about media
    /// support or what effort to carry to a different model.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    unverified: Option<Pair>,
    /// An effort change on a known model can be retried with that
    /// explicit model ID even after losing confirmation of the pair.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    retry_model: Option<String>,
    saved: Option<Pair>,
    accepted_at: u64,
}

impl Settings {
    /// Keep legacy openings byte-compatible. On newer hosts the
    /// responder can establish capability evidence before model discovery.
    pub(super) fn is_default(&self) -> bool {
        self == &Self::default()
    }

    /// A choice for the next turn can be discarded on a successful
    /// clear. A change already sent still belongs to this thread.
    pub(super) fn awaiting_confirmation(&self) -> bool {
        self.sent.is_some()
    }

    /// Compact has no way to apply an unsent model or effort.
    pub(super) fn has_choice(&self) -> bool {
        self.pending.is_some() || self.awaiting_confirmation() || self.unverified.is_some()
    }

    /// Keep partial pages private until the last cursor arrives. An ambiguous
    /// wire name would make a capability check depend on the order of pages.
    fn model(&self, name: Option<&str>) -> Option<&Model> {
        let name = name?;
        if self.cursor.is_some() {
            return None;
        }
        self.models.iter().find(|row| row.model == name)
    }

    /// The driver has already verified this provider on the gateway RPC.
    pub(super) fn list(&self, provider: &str) -> Value {
        json!({"modelProvider":provider,"limit":64,"includeHidden":false,"cursor":self.cursor})
    }

    /// True requests another page. A missing or unusable catalog mustn't
    /// prevent a default-only provider from opening the conversation.
    pub(super) fn page(&mut self, result: &Value, out: &mut Effects) -> bool {
        if self.read_page(result).is_none() {
            self.list_failed(out);
        }
        self.cursor.is_some()
    }

    /// Consume only fields that can affect a pick. The caller discards
    /// the entire catalog if even the final cursor isn't usable.
    fn read_page(&mut self, result: &Value) -> Option<()> {
        self.pages += 1;
        self.cursor = match result.get("nextCursor")? {
            Value::Null => None,
            Value::String(cursor)
                if self.pages < MAX_PAGES
                    && cursor.len() <= 4096
                    && !cursor.is_empty()
                    && Some(cursor) != self.cursor.as_ref() =>
            {
                Some(cursor.clone())
            }
            _ => return None,
        };
        for row in result["data"].as_array()? {
            if row["hidden"].as_bool()? {
                continue;
            }
            let row = Model::read(row)?;
            if self.models.len() >= DIRECT_AGENT_MAX_LIST
                || self.models.iter().any(|prior| prior.model == row.model)
            {
                return None;
            }
            self.models.push(row);
        }
        self.catalog_fits().then_some(())
    }

    /// Count the checkpoint encoding, including escaped display labels.
    fn catalog_fits(&self) -> bool {
        serde_json::to_vec(&self.models).is_ok_and(|bytes| bytes.len() <= MAX_CATALOG_BYTES)
    }

    /// Drop even good earlier pages. A later page could contradict them.
    pub(super) fn list_failed(&mut self, out: &mut Effects) {
        self.models.clear();
        self.cursor = None;
        self.pages = 0;
        out.notice(NoticeKind::Warning, "Codex couldn't list this provider's models. You can't switch models or effort or send audio. Check the provider on this host.".into());
    }

    /// Plain Restart replaces both launch selectors. A clear keeps the
    /// conversation's confirmed choices and never carries an unsent pick.
    fn requested(&self, plan: &LaunchPlan) -> Pair {
        if self.guarded.is_some() {
            // A missing report can leave no usable active setting.
            // A prior confirmed pick is still good evidence for a clear.
            if self.active.model.is_none()
                && let Some(saved) = &self.saved
            {
                return saved.clone();
            }
            return self.active.clone();
        }
        Pair {
            model: plan.model.clone(),
            effort: plan.effort.clone(),
        }
    }

    /// Launch selectors can be literal custom provider names. A saved
    /// menu choice, on the other hand, must still be offered under its
    /// exact name. Never guess the default model from a catalog when the
    /// host's own configuration could have picked another one.
    pub(super) fn opening(&self, plan: &LaunchPlan, params: &mut Value) {
        let request = self.requested(plan);
        let row = self.model(request.model.as_deref());
        if let Some(model) = request.model {
            if row.is_none()
                && self.pages > 0
                && (self.saved.is_some() || plan.exact_config_overrides)
            {
                return;
            }
            params["model"] = model.into();
        }
        if let Some(effort) = request.effort
            && row.is_none_or(|model| model.efforts.contains(&effort))
        {
            params["config"]["model_reasoning_effort"] = effort.into();
        }
    }

    /// Call only after validating the opening and committing the candidate
    /// thread. A failed clear must leave even an unsent choice untouched.
    pub(super) fn opened(
        &mut self,
        plan: &LaunchPlan,
        result: &Value,
        end_offset: u64,
        out: &mut Effects,
    ) {
        let request = self.requested(plan);
        if self.guarded.is_none() && plan.exact_config_overrides {
            self.saved = Some(request.clone());
        }
        self.guarded = Some(plan.guarded);
        self.pending = None;
        self.sent = None;
        self.unverified = None;
        self.retry_model = None;
        self.reroute = None;
        self.context = None;
        self.context_interrupted = false;
        if let Some(report) = Pair::reported(result, "reasoningEffort") {
            self.active = report;
            if !request.confirmed_by(&self.active) {
                self.warn_difference(out);
                if self.saved.is_some() {
                    self.save(end_offset);
                }
            }
        } else {
            self.active = Pair::default();
            out.notice(NoticeKind::Warning, "Codex didn't report usable model and effort settings. Check the provider on this host before sending files.".into());
        }
        self.publish(false, out);
    }

    /// A reroute affects only this turn. Keep the thread defaults and the
    /// user's next choice intact, even if the rerouted model isn't listed.
    pub(super) fn rerouted(&mut self, params: &Value, out: &mut Effects) {
        self.replace_reroute(Some(Reroute::reported(params)), out);
    }

    /// A late reply can identify a different turn from the one first
    /// observed. Replace the candidate's media capabilities before a
    /// held steer can reach the newly identified turn.
    pub(super) fn replace_reroute(&mut self, reroute: Option<Reroute>, out: &mut Effects) {
        self.set_reroute(reroute);
        if self.reroute.is_some() {
            out.notice(NoticeKind::Info, "Codex switched models for this turn. The next turn still uses the conversation settings.".into());
        }
        self.publish(true, out);
    }

    /// A new effort pick must be offered for this model, including when
    /// the change that selected it hasn't reached Codex yet.
    fn next(&self) -> &Pair {
        self.pending
            .as_ref()
            .or_else(|| self.sent.as_ref().map(|sent| &sent.requested))
            .unwrap_or(&self.active)
    }

    /// While a switch is unconfirmed the model serving a steer is unknown.
    /// Only a positive report can enable native media in that turn.
    fn destination(&self, steer: bool) -> Option<&Model> {
        if !steer {
            return self.model(self.next().model.as_deref());
        }
        if self.sent.is_some() && self.reroute.is_none() {
            return None;
        }
        self.model(self.current_model())
    }

    /// Codex can reroute a turn without changing the thread's model.
    fn current_model(&self) -> Option<&str> {
        match &self.reroute {
            Some(Reroute::Unknown) => None,
            Some(Reroute::Known(name)) => Some(name),
            None => self.active.model.as_deref(),
        }
    }

    /// Before format 13 a resumed goal could already be running at
    /// adoption. Only a recorded turn override rules out relying on
    /// defaults in that case. A gap may postdate even that override.
    pub(super) fn restore_legacy_context(&mut self, uncertain: bool, resumed_goal: bool) {
        self.context_interrupted = uncertain || (resumed_goal && self.reroute.is_none());
    }

    /// The model can be known without appearing in the catalog. A
    /// turn-only override needs an actual turn, including on adoption.
    /// Only a request that changes the model leaves it in doubt while
    /// we wait for Codex to confirm the pair.
    pub(super) fn context_model_known(&self, has_turn: bool) -> bool {
        !self.context_interrupted
            && self.guarded.is_some()
            && self
                .sent
                .as_ref()
                .is_none_or(|sent| sent.keeps(&self.active.model))
            && self.unverified.is_none()
            && (has_turn || self.reroute.is_none())
            && self.current_model().is_some_and(|id| !id.trim().is_empty())
    }

    /// Both entering a reroute and returning to the thread defaults
    /// can change which window the meter would describe.
    fn set_reroute(&mut self, reroute: Option<Reroute>) {
        if self.reroute.is_none() && reroute.is_none() {
            return;
        }
        let before = self.current_model().map(str::to_owned);
        self.reroute = reroute;
        if self.current_model() != before.as_deref() {
            self.context = None;
        }
    }

    /// A settings report changes the thread defaults. During a reroute
    /// those won't take effect until the turn ends.
    fn set_active(&mut self, pair: Pair) {
        if self.reroute.is_none() && pair.model != self.active.model {
            self.compact.invalidate();
            self.context = None;
        }
        self.active = pair;
    }

    /// Use only the latest call as a display proxy for occupancy
    /// (R-GB1W8). Codex can synthesize a window fill whose total is
    /// just the increment. A plausible pair without a consistent call
    /// breakdown therefore clears the meter. A broken pair tells us
    /// nothing. Cached input and reasoning are already counted.
    pub(super) fn usage(&mut self, usage: &Value, out: &mut Effects) {
        let last = &usage["last"];
        let Some(pair) = context_pair(&last["totalTokens"], &usage["modelContextWindow"]) else {
            return;
        };
        let normal = matches!(
            (last["inputTokens"].as_i64(), last["outputTokens"].as_i64()),
            (Some(input), Some(output)) if input > 0 && output >= 0
                && input.checked_add(output) == last["totalTokens"].as_i64()
        );
        self.set_context(normal.then_some(pair), true, out);
    }

    /// A usage-only change must never displace settings. Keep it for a
    /// later snapshot even when the full live update wouldn't fit.
    pub(super) fn set_context(
        &mut self,
        context: Option<ContextUsage>,
        steer: bool,
        out: &mut Effects,
    ) {
        if self.context != context {
            self.context = context;
            let meta = self.meta(steer);
            if context_fits(&meta) {
                out.event(DirectAgentOutput::SessionMetaUpdated(meta));
            }
        }
    }

    /// Check again on dispatch. A waiting recording can outlive the
    /// model selection under which the viewer admitted it.
    pub(super) fn supports_audio(&self, steer: bool) -> bool {
        self.destination(steer).is_some_and(|row| row.audio)
    }

    /// Whether the prompt may carry an image as native input. A path
    /// mentioned in the prompt text has no such requirement.
    pub(super) fn supports_image(&self, steer: bool) -> bool {
        self.destination(steer).is_some_and(|row| row.image)
    }

    /// Resolve effort against the selected model even before its first
    /// turn. Switching to a model that lacks the old effort takes its
    /// advertised default, which remains pending too.
    pub(super) fn select(
        &mut self,
        id: &str,
        value: &str,
        steer: bool,
        out: &mut Effects,
    ) -> Result<(), String> {
        let next = self.next();
        let choice = match id {
            "model" => {
                let row = self
                    .model(Some(value))
                    .ok_or("Codex doesn't offer that model. Choose a listed model.")?;
                if next.model.as_deref() == Some(value) {
                    // A null effort leaves the choice to Codex. Reselecting
                    // this model mustn't pin its advertised default.
                    next.clone()
                } else {
                    Pair {
                        model: Some(row.model.clone()),
                        effort: next
                            .effort
                            .clone()
                            .filter(|id| row.efforts.contains(id))
                            .or_else(|| row.default_effort.clone()),
                    }
                }
            }
            "effort" => {
                let model = self
                    .effort_model()
                    .ok_or("Choose a model with /model before changing the effort.")?;
                if !self
                    .model(Some(model))
                    .is_some_and(|row| row.efforts.iter().any(|id| id == value))
                {
                    return Err("Codex doesn't offer that effort for the next model. Choose a listed effort.".into());
                }
                Pair {
                    model: Some(model.to_owned()),
                    effort: Some(value.into()),
                }
            }
            _ => return Err("Codex only offers model and effort changes here.".into()),
        };
        self.pending = Some(choice);
        self.drop_redundant_choice();
        self.publish(steer, out);
        Ok(())
    }

    /// The effort menu and submission must agree on the model. Keep
    /// retry eligibility out of next() so a plain prompt still uses
    /// Codex's own defaults and gets no inferred media capabilities.
    fn effort_model(&self) -> Option<&str> {
        self.next().model.as_deref().or(self.retry_model.as_deref())
    }

    /// Codex reports effective changes. Sending the active pair again
    /// could leave us waiting for a report that never comes. A switch
    /// on the wire can still change that pair, so compare the newer
    /// pick only once the earlier request settles.
    fn drop_redundant_choice(&mut self) {
        if self.sent.is_none() && self.pending.as_ref() == Some(&self.active) {
            self.pending = None;
        }
    }

    /// Only the prompt leaving the queue can consume a choice. Neither a
    /// retraction, an unsolicited turn nor a steer enters this path.
    pub(super) fn start(&mut self, params: &mut Value) {
        self.context_interrupted = false;
        if let Some(requested) = self.pending.take() {
            // The request can take effect before its reply. No report
            // from the old model can resolve the uncertainty. A change
            // of effort alone keeps the model and its window.
            if requested.model != self.active.model {
                self.context = None;
            }
            params["model"] = json!(requested.model);
            if let Some(effort) = &requested.effort {
                params["effort"] = json!(effort);
            }
            self.sent = Some(Sent {
                requested,
                accepted: false,
                report_at: None,
                before: self.active.model.as_ref().map(|_| self.active.clone()),
                check: None,
            });
        }
    }

    /// A reply or a matching user-message echo proves Codex accepted
    /// the prompt. It says nothing about which settings took effect.
    pub(super) fn accepted(&mut self, out: &mut Effects) {
        if let Some(sent) = &mut self.sent {
            sent.accepted = true;
            self.confirm(out);
            self.publish(true, out);
        }
    }

    /// The driver filters children and validates containment before
    /// handing us the root's threadSettings. An unsolicited change
    /// updates the display but cannot create a Restart preference.
    pub(super) fn updated(
        &mut self,
        settings: &Value,
        end_offset: u64,
        steer: bool,
        out: &mut Effects,
    ) {
        if let Some(report) = Pair::reported(settings, "effort") {
            self.report(report, end_offset, out);
        } else {
            self.set_active(Pair::default());
            if let Some(sent) = &mut self.sent {
                sent.report_at = None;
            } else {
                out.notice(NoticeKind::Warning, "Codex didn't confirm the current model and effort. Check the provider on this host.".into());
            }
        }
        self.publish(steer, out);
    }

    /// Both sources of settings evidence use the same comparison and
    /// persistence rules. Only the notification can prove permissions.
    fn report(&mut self, report: Pair, end_offset: u64, out: &mut Effects) {
        self.set_active(report);
        self.unverified = None;
        self.retry_model = None;
        if let Some(sent) = &mut self.sent {
            sent.report_at = Some(end_offset);
            self.confirm(out);
        }
    }

    /// The output offset belongs to the report even if the acceptance
    /// came later. Replay must never promote an old choice past a newer
    /// one already in the database.
    fn confirm(&mut self, out: &mut Effects) {
        if let Some(sent) = &self.sent
            && sent.accepted
            && let Some(offset) = sent.report_at
        {
            if sent.requested.confirmed_by(&self.active) {
                self.save(offset);
            } else {
                self.warn_difference(out);
            }
            self.sent = None;
            self.drop_redundant_choice();
        }
    }

    fn warn_difference(&self, out: &mut Effects) {
        out.notice(NoticeKind::Warning, format!(
            "Codex didn't apply the requested settings. It reports model {} and effort {}. Use /model or /effort to choose again.",
            self.active.model.as_deref().unwrap_or("unknown"),
            self.active.effort.as_deref().unwrap_or("default"),
        ));
    }

    /// A rejected start leaves a newer choice pending unless the
    /// thread already uses it. A settings report alone can't save
    /// the rejected pair for Restart.
    pub(super) fn rejected(&mut self, out: &mut Effects) {
        if let Some(sent) = self.sent.take() {
            self.drop_redundant_choice();
            if sent.before.is_some() && self.active.model.is_none() {
                // A malformed report left the pair unknown and a
                // refused turn won't trigger a read to recover it.
                out.notice(NoticeKind::Warning, "Codex didn't confirm the current model and effort. Check the provider on this host.".into());
            }
            out.notice(
                NoticeKind::Warning,
                "The turn didn't start. Choose the model or effort again to retry the change."
                    .into(),
            );
        }
        // A later pick may have changed which model gets an immediate
        // send now that the provisional turn is gone.
        self.publish(false, out);
    }

    /// A reroute expires with the turn. Confirmation of the thread's
    /// defaults can outlive it, even with no next prompt waiting.
    pub(super) fn ended(&mut self, out: &mut Effects) {
        self.set_reroute(None);
        self.publish(false, out);
    }

    /// The strip outlives the editor. Withdraw both sent and unsent
    /// picks and the meter on exit or failure. With no pick to withdraw
    /// the replacement is subject to the ordinary usage-only size check.
    pub(super) fn abandon_switch(&mut self, out: &mut Effects) {
        let sent = self.sent.take();
        let pending = self.pending.take();
        if sent.is_some() || pending.is_some() {
            self.context = None;
            self.publish(false, out);
        } else {
            self.set_context(None, false, out);
        }
    }

    /// Retire both settings as a unit, even for an effort-only change.
    /// A new pick must go out even if it matches the last known pair.
    fn unverified(&mut self, steer: bool, out: &mut Effects) {
        if let Some(sent) = self.sent.take() {
            let known = sent
                .before
                .and_then(|p| p.model)
                .or(self.retry_model.take());
            self.retry_model = known.filter(|id| Some(id) == sent.requested.model.as_ref());
            self.context = None;
            self.active = Pair::default();
            self.unverified = Some(sent.requested);
            out.notice(NoticeKind::Warning, "Codex may have applied the change, but Farhelm couldn't confirm it. Restart keeps the last confirmed choice. Choose the model or effort again to retry.".into());
            self.publish(steer, out);
        }
    }

    /// Saving only the changed field would lose an effort reset that
    /// came with the new model.
    fn save(&mut self, end_offset: u64) {
        self.saved = Some(self.active.clone());
        self.accepted_at = end_offset;
    }

    /// None leaves the session's stored preferences alone. In particular
    /// opening a session on provider defaults doesn't pin those defaults.
    pub(super) fn settled(&self) -> Option<DirectConfigOverrides> {
        let saved = self.saved.as_ref()?;
        Some(DirectConfigOverrides {
            model: saved.model.clone(),
            effort: saved.effort.clone(),
            accepted_at: self.accepted_at,
        })
    }

    /// Restore checks both offsets against the journal. A report awaiting
    /// acceptance could otherwise put a future offset in the database.
    pub(super) fn latest_position(&self) -> u64 {
        let pending = self.sent.as_ref().and_then(|sent| sent.report_at);
        self.accepted_at.max(pending.unwrap_or_default())
    }

    /// Keep live updates identical to a viewer's reattachment snapshot.
    pub(super) fn publish(&self, steer: bool, out: &mut Effects) {
        out.event(DirectAgentOutput::SessionMetaUpdated(self.meta(steer)));
    }

    /// Show only effective settings as current. A null effort means
    /// Codex's default, even if a model happens to advertise a concrete
    /// default effort in its picker row.
    pub(super) fn meta(&self, steer: bool) -> SessionMeta {
        let mut meta = SessionMeta {
            compact_supported: self.compact.supported(),
            compact: self.compact.operation.clone(),
            context: self.context,
            mid_turn_behavior: MidTurnBehavior::Steer,
            audio_supported: self.supports_audio(steer),
            ..SessionMeta::default()
        };
        let Some(guarded) = self.guarded else {
            return meta;
        };
        let mode = if guarded { "Guarded" } else { "YOLO" };
        meta.current_mode = Some(mode.into());
        meta.modes.push(ModeInfo {
            id: mode.into(),
            name: mode.into(),
            description: None,
        });
        // Choose the pair and its phase together. A later pick can be waiting while the earlier one is on the wire.
        let pending = self
            .pending
            .as_ref()
            .map(|pick| (pick, SelectionPhase::NextStart))
            .or_else(|| {
                self.sent
                    .as_ref()
                    .map(|sent| (&sent.requested, SelectionPhase::Checking))
            });
        meta.selection_phase = pending.map(|(_, phase)| phase);
        let pending = pending.map(|(pair, _)| pair);
        meta.unverified = self.unverified.as_ref().and_then(|pair| {
            Some(UnverifiedSelection {
                model: pair.model.clone()?,
                effort: pair.effort.clone(),
            })
        });
        meta.config_options.push(ConfigOption {
            id: "model".into(),
            name: "Model".into(),
            category: ConfigCategory::Model,
            current: self.current_model().unwrap_or("Unknown").into(),
            pending: pending.and_then(|choice| choice.model.clone()),
            choices: self
                .models
                .iter()
                .map(|row| ConfigChoice {
                    id: row.model.clone(),
                    name: row.label.clone(),
                })
                .collect(),
        });
        let efforts = self
            .model(self.effort_model())
            .map(|row| row.efforts.as_slice())
            .unwrap_or_default();
        if self.active.effort.is_some() || !efforts.is_empty() {
            meta.config_options.push(ConfigOption {
                id: "effort".into(),
                name: "Effort".into(),
                category: ConfigCategory::Effort,
                current: self.active.effort.clone().unwrap_or_else(|| {
                    if self.active.model.is_some() {
                        "Default"
                    } else {
                        "Unknown"
                    }
                    .into()
                }),
                pending: pending.and_then(|choice| choice.effort.clone()),
                choices: efforts
                    .iter()
                    .map(|id| ConfigChoice {
                        id: id.clone(),
                        name: id.clone(),
                    })
                    .collect(),
            });
        }
        // A turn-only reroute can still authorize steering media.
        // It never confirms the settings for a new turn. An unusable
        // opening or reroute also needs a distinct placeholder, even
        // when the user hasn't requested any switch.
        let attempt = meta.unverified.as_ref();
        for option in &mut meta.config_options {
            let attempted = match option.category {
                ConfigCategory::Model if attempt.is_some() || self.current_model().is_none() => {
                    attempt.map(|p| p.model.as_str())
                }
                ConfigCategory::Effort
                    if self.active.model.is_none() && self.active.effort.is_none() =>
                {
                    attempt.and_then(|p| p.effort.as_deref())
                }
                _ => continue,
            };
            option.current = unknown_value(&option.choices, attempted);
        }
        meta
    }

    /// Checkpoint fields are private to the driver. Hold restored values
    /// to the same bounds as a server report before projecting them onto
    /// the shared stream or copying them into a new request.
    pub(super) fn validate(&self) -> Result<(), String> {
        let bad_pair = |value: &Pair| !value.valid();
        if self.pages > MAX_PAGES
            || self
                .cursor
                .as_ref()
                .is_some_and(|cursor| cursor.len() > 4096)
            || self.models.len() > DIRECT_AGENT_MAX_LIST
            || !self.catalog_fits()
            || self.models.iter().any(|row| {
                !fits_stream_id(&row.model)
                    || !fits_stream_id(&row.label)
                    || row.efforts.len() > DIRECT_AGENT_MAX_LIST
                    || row.efforts.iter().any(|id| !fits_stream_id(id))
                    || row
                        .default_effort
                        .as_ref()
                        .is_some_and(|id| !row.efforts.contains(id))
            })
            || self
                .reroute
                .as_ref()
                .is_some_and(|reroute| !reroute.valid())
            || bad_pair(&self.active)
            || self.pending.as_ref().is_some_and(bad_pair)
            || self.saved.as_ref().is_some_and(bad_pair)
            || self.sent.as_ref().is_some_and(|sent| {
                bad_pair(&sent.requested)
                    || sent.requested.model.is_none()
                    || sent
                        .before
                        .as_ref()
                        .is_some_and(|before| before.model.is_none() || bad_pair(before))
            })
            || self
                .unverified
                .as_ref()
                .is_some_and(|p| p.model.is_none() || bad_pair(p) || self.active != Pair::default())
            || self.retry_model.as_ref().is_some_and(|id| {
                self.unverified.as_ref().and_then(|p| p.model.as_ref()) != Some(id)
            })
            || (self.saved.is_none() && self.accepted_at != 0)
        {
            return Err("The saved Codex model settings are invalid.".into());
        }
        Ok(())
    }
}

impl CodexDriver {
    /// A report can precede acceptance. If it didn't, the only safe
    /// time to look up this start's defaults is before a successor
    /// takes over. A gap may have hidden that transition entirely.
    pub(super) fn accept_switch(&mut self, now_ms: u64, out: &mut Effects) {
        if !self.settings.awaiting_confirmation() {
            return;
        }
        if self.input.successor_id().is_some() || self.recovery.is_some() {
            self.lose_switch(out);
            return;
        }
        self.settings.accepted(out);
        if self.settings.awaiting_confirmation() {
            self.read_switch(now_ms, out);
        }
    }

    /// Keep two slots for input and interruption. Only the first read
    /// can precede completion. In particular, a first read issued after
    /// a delayed acceptance is already final if the turn has ended.
    fn read_switch(&mut self, now_ms: u64, out: &mut Effects) {
        let id = self.next_id;
        let params = json!({"threadId": self.root, "includeTurns": false});
        if self.pending.len() >= MAX_PENDING - 2
            || self.request(Call::SwitchRead, params, now_ms, out).is_err()
        {
            self.lose_switch(out);
            return;
        }
        let deadline_ms = self.switch_deadline();
        let sent = self.settings.sent.as_mut().expect("accepted switch");
        sent.check = Some(Check::Reading {
            id,
            root: self.root.clone().expect("accepted start has a root"),
            turn: self.input.last_turn(),
            may_retry: !self.input.switch_completed(),
            deadline_ms,
        });
        self.arm_switch_deadline(now_ms);
    }

    /// The RPC table has already matched and consumed the numeric ID.
    /// Check the root and provider too. This read supplies no evidence
    /// of permissions, even if the reply contains a sandbox projection.
    pub(super) fn switch_reply(
        &mut self,
        result: Option<&Value>,
        now_ms: u64,
        out: &mut Effects,
        end_offset: u64,
    ) {
        let report = result
            .map(|r| &r["thread"])
            .filter(|thread| {
                root_id(thread).is_ok_and(|id| Some(id) == self.root.as_deref())
                    && thread["modelProvider"] == self.provider.as_str()
            })
            .and_then(|thread| Pair::reported(thread, "reasoningEffort"));
        if let Some(report) = report {
            let sent = self.settings.sent.as_mut().expect("read owns a switch");
            if let Some(Check::Reading {
                root,
                turn,
                may_retry: true,
                ..
            }) = &sent.check
                && !sent.requested.confirmed_by(&report)
                && sent.before.as_ref() == Some(&report)
            {
                // A delayed reply can cross completion and its shorter
                // deadline. Keep that deadline through the retry.
                if self.input.switch_completed() {
                    self.read_switch(now_ms, out);
                } else {
                    sent.check = Some(Check::RetryAtCompletion {
                        root: root.clone(),
                        turn: *turn,
                    });
                }
            } else {
                self.settings.report(report, end_offset, out);
                self.settings.publish(self.input.active().is_some(), out);
            }
        } else {
            self.lose_switch(out);
        }
        self.release(now_ms, out);
    }

    /// Retry only an actual stale answer. A slow first read keeps its
    /// original RPC deadline and remains the only read in flight.
    pub(super) fn switch_completed(&mut self, now_ms: u64, out: &mut Effects) {
        if matches!(self.switch_check(), Some(Check::RetryAtCompletion { .. })) {
            self.read_switch(now_ms, out);
        } else {
            self.arm_switch_deadline(now_ms);
        }
    }

    /// Whichever comes last, completion or a waiting start, begins the
    /// two-second limit. Taking back that start never renews the limit.
    pub(super) fn arm_switch_deadline(&mut self, now_ms: u64) {
        if self.input.switch_completed()
            && self.input.queue.iter().any(|p| p.steer_turn.is_none())
            && let Some(Check::Reading { deadline_ms, .. }) =
                self.settings.sent.as_mut().and_then(|s| s.check.as_mut())
        {
            deadline_ms.get_or_insert(now_ms.saturating_add(2_000));
        }
    }

    fn switch_check(&self) -> Option<&Check> {
        self.settings.sent.as_ref()?.check.as_ref()
    }

    /// This limit is in addition to the RPC deadline in Pending.
    pub(super) fn switch_deadline(&self) -> Option<u64> {
        match self.switch_check() {
            Some(Check::Reading { deadline_ms, .. }) => *deadline_ms,
            _ => None,
        }
    }

    /// Late answers lose their correlation here. The caller decides
    /// whether it can release input, e.g. a gap must first enter recovery.
    pub(super) fn lose_switch(&mut self, out: &mut Effects) {
        self.pending.retain(|p| p.call != Call::SwitchRead);
        self.settings.unverified(self.input.active().is_some(), out);
    }

    /// Old checkpoints have neither a read nor a pre-switch snapshot.
    /// While no report has arrived, active still holds the old defaults.
    /// Keep the legacy wait explicit across a checkpoint during replay.
    pub(super) fn restore_legacy_switch(&mut self) {
        if let Some(sent) = &mut self.settings.sent {
            if sent.report_at.is_none() && self.settings.active.model.is_some() {
                sent.before = Some(self.settings.active.clone());
            }
            if sent.accepted {
                sent.check = Some(Check::Legacy);
            }
        }
    }

    /// Give a journaled notification the same chance it had on the old
    /// supervisor. After replay there is no RPC that could end this wait.
    pub(super) fn legacy_switch(&self) -> bool {
        matches!(self.switch_check(), Some(Check::Legacy))
    }

    /// An adopted read must own the one matching RPC on this root and
    /// turn. Between reads only a live predecessor can trigger a retry.
    /// The format gate admits a missing check on accepted starts only
    /// in format 11, which on_restored marks for settlement after replay.
    pub(super) fn validate_switch(&self) -> Result<(), String> {
        let mut calls = self.pending.iter().filter(|p| p.call == Call::SwitchRead);
        let call = calls.next();
        let completed = self.input.switch_completed();
        let owns = |root: &str, turn| {
            self.confirmed
                && self.failed.is_none()
                && self.recovery.is_none()
                && self.root.as_deref() == Some(root)
                && !self.input.starting()
                && turn != 0
                && turn == self.input.last_turn()
                && self.input.successor_id().is_none()
                && (self.input.active().is_none() || self.active_turn.is_some())
        };
        let valid = match self.switch_check() {
            None | Some(Check::Legacy) => call.is_none(),
            Some(Check::Reading {
                id,
                root,
                turn,
                may_retry,
                deadline_ms,
            }) => {
                owns(root, *turn)
                    && call.is_some_and(|p| p.id == *id)
                    && (*may_retry || completed)
                    && deadline_ms.is_none_or(|at| at != 0 && completed)
                    && (!completed || self.input.queue.is_empty() || deadline_ms.is_some())
            }
            Some(Check::RetryAtCompletion { root, turn }) => {
                owns(root, *turn)
                    && call.is_none()
                    && !completed
                    && self
                        .settings
                        .sent
                        .as_ref()
                        .is_some_and(|s| s.before.is_some())
            }
        };
        if !valid
            || calls.next().is_some()
            || self
                .settings
                .sent
                .as_ref()
                .is_some_and(|s| s.check.is_some() && (!s.accepted || s.report_at.is_some()))
        {
            return Err("Inconsistent Codex settings check.".into());
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::direct_agent::acp::tests::plan;

    /// Give the two models disjoint efforts and modalities. Reusing the
    /// old row after a switch would otherwise look like a valid choice.
    fn catalog() -> Settings {
        let mut settings = Settings::default();
        let mut out = Effects::default();
        assert_eq!(settings.list("example")["modelProvider"], "example");
        assert!(settings.page(&json!({
            "data": [
                {"hidden":true, "model":"hidden"},
                {"id":"first", "model":"vision", "displayName":"Vision", "hidden":false,
                 "inputModalities":["text","image"], "supportedReasoningEfforts":[{"reasoningEffort":"low"}],
                 "defaultReasoningEffort":"low"}
            ],
            "nextCursor":"page two"
        }), &mut out));
        assert_eq!(settings.list("example")["cursor"], "page two");
        assert!(!settings.page(&json!({
            "data": [
                {"id":"second", "model":"voice", "displayName":"Voice", "hidden":false,
                 "inputModalities":["text","audio"], "supportedReasoningEfforts":[{"reasoningEffort":"high"},{"reasoningEffort":"medium"}],
                 "defaultReasoningEffort":"medium"}
            ],
            "nextCursor":null
        }), &mut out));
        assert!(out.events.is_empty());
        settings
    }

    /// Start on the first model with no user override yet. A provider
    /// default alone mustn't acquire a persistence position.
    fn ready() -> Settings {
        let mut settings = catalog();
        settings.opened(
            &plan(),
            &json!({"model":"vision","reasoningEffort":"low"}),
            10,
            &mut Effects::default(),
        );
        assert!(settings.settled().is_none());
        settings
    }

    /// A bad page must not leak earlier choices or media capabilities.
    /// Default-only providers can still start without a fabricated choice.
    #[test]
    fn repeated_cursor_discards_partial_choices() {
        let mut settings = Settings::default();
        let mut out = Effects::default();
        let page = json!({"data":[{
            "model":"voice","hidden":false,"supportedReasoningEfforts":[],"inputModalities":["audio"]
        }],"nextCursor":"again"});
        assert!(settings.page(&page, &mut out));
        assert!(!settings.page(&json!({"data":[],"nextCursor":"again"}), &mut out));
        assert!(matches!(
            out.events.as_slice(),
            [DirectAgentOutput::Notice {
                kind: NoticeKind::Warning,
                ..
            }]
        ));
        let mut params = json!({});
        settings.opening(&plan(), &mut params);
        assert_eq!(params, json!({}));
        settings.opened(
            &plan(),
            &json!({"model":"voice","reasoningEffort":null}),
            10,
            &mut out,
        );
        assert!(!settings.supports_audio(false));
        assert!(settings.meta(false).config_options[0].choices.is_empty());
    }

    /// Older viewers know only current and pending. A failed switch to
    /// a model literally called Unknown must not look acknowledged.
    #[test]
    fn a_placeholder_cannot_acknowledge_a_real_choice() {
        let mut settings = ready();
        settings.models[1].model = "Unknown".into();
        let mut out = Effects::default();
        settings
            .select("model", "Unknown", false, &mut out)
            .unwrap();
        settings.start(&mut json!({}));
        settings.accepted(&mut out);
        settings.unverified(true, &mut out);
        let meta = settings.meta(true);
        let model = &meta.config_options[0];
        assert_eq!(meta.unverified.unwrap().model, "Unknown");
        assert_ne!(model.pending.as_ref().unwrap_or(&model.current), "Unknown");
        assert_eq!(model.current, "Unknown (1)");
        assert_eq!(
            unknown_value(&model.choices, Some("Unknown (1)")),
            "Unknown (2)"
        );
        settings.select("model", "Unknown", true, &mut out).unwrap();
    }

    /// Missing evidence and a reported model literally named Unknown
    /// must remain distinct before the first switch and on reroutes.
    #[test]
    fn unknown_settings_do_not_match_offered_ids() {
        let mut settings = catalog();
        settings.models[1].model = "Unknown".into();
        settings.models[1].efforts.push("Unknown".into());
        let mut out = Effects::default();
        settings.opened(&plan(), &json!({}), 10, &mut out);
        settings
            .select("model", "Unknown", false, &mut out)
            .unwrap();
        let missing = settings.meta(false);
        assert!(missing.unverified.is_none());
        assert_eq!(missing.config_options.len(), 2);
        for option in missing.config_options {
            assert_eq!(option.current, "Unknown (1)");
        }
        settings.updated(
            &json!({"model":"Unknown","effort":"Unknown"}),
            20,
            true,
            &mut out,
        );
        assert_eq!(settings.meta(true).config_options[0].current, "Unknown");
        settings.rerouted(&json!({}), &mut out);
        let rerouted = settings.meta(true);
        assert_eq!(rerouted.config_options[0].current, "Unknown (1)");
        assert_eq!(rerouted.config_options[1].current, "Unknown");
    }

    /// A reattached viewer must see the same phase as a live one. In particular, a failed check must not
    /// acknowledge a pending selection, and a newer pick must win even while the earlier check is outstanding.
    #[test]
    fn selection_phase_follows_the_displayed_pick() {
        let mut settings = ready();
        let mut out = Effects::default();
        settings.select("model", "voice", false, &mut out).unwrap();
        assert_eq!(
            settings.meta(false).selection_phase,
            Some(SelectionPhase::NextStart)
        );
        settings.start(&mut json!({}));
        settings.accepted(&mut out);
        let checking = settings.meta(true);
        assert_eq!(checking.selection_phase, Some(SelectionPhase::Checking));
        assert!(
            matches!(out.events.last(), Some(DirectAgentOutput::SessionMetaUpdated(meta)) if meta == &checking)
        );
        settings.select("effort", "high", true, &mut out).unwrap();
        let newer = settings.meta(true);
        assert_eq!(newer.selection_phase, Some(SelectionPhase::NextStart));
        assert_eq!(newer.config_options[1].pending.as_deref(), Some("high"));
        settings.unverified(true, &mut out);
        assert_eq!(
            settings.meta(true).selection_phase,
            Some(SelectionPhase::NextStart)
        );
        settings.start(&mut json!({}));
        settings.accepted(&mut out);
        settings.unverified(true, &mut out);
        let attempt = settings.meta(true);
        assert!(
            matches!(out.events.last(), Some(DirectAgentOutput::SessionMetaUpdated(meta)) if meta == &attempt)
        );
        assert_eq!(attempt.selection_phase, None);
        assert_eq!(
            attempt.unverified,
            Some(UnverifiedSelection {
                model: "voice".into(),
                effort: Some("high".into())
            })
        );
        assert!(
            attempt
                .config_options
                .iter()
                .all(|option| option.current == "Unknown" && option.pending.is_none())
        );
        settings.updated(
            &json!({"model":"voice","effort":"high"}),
            20,
            true,
            &mut out,
        );
        assert!(settings.meta(true).unverified.is_none());
    }

    /// A pending switch changes what the next start accepts. A steer
    /// still goes to the active model and a reroute expires with its turn.
    #[test]
    fn steer_uses_this_turns_model_even_with_a_choice_waiting() {
        let mut settings = ready();
        let mut out = Effects::default();
        assert!(settings.supports_image(true));
        assert!(settings.select("model", "hidden", true, &mut out).is_err());
        assert!(settings.select("model", "second", true, &mut out).is_err());
        settings.select("model", "voice", true, &mut out).unwrap();
        let meta = settings.meta(true);
        assert_eq!(meta.config_options[0].current, "vision");
        assert_eq!(meta.config_options[0].pending.as_deref(), Some("voice"));
        assert_eq!(meta.config_options[1].pending.as_deref(), Some("medium"));
        assert!(settings.select("effort", "low", true, &mut out).is_err());
        assert!(!meta.audio_supported);
        assert!(settings.meta(false).audio_supported);
        assert!(!settings.supports_image(false));
        settings.rerouted(&json!({"toModel":"voice"}), &mut out);
        assert!(settings.supports_audio(true));
        settings.ended(&mut out);
        assert_eq!(settings.meta(false).config_options[0].current, "vision");
        assert!(settings.meta(false).audio_supported);
        assert!(settings.settled().is_none());
    }

    /// Returning to the active pair cancels an unsent switch. A turn
    /// without a settings update must then finish without a warning.
    #[test]
    fn choosing_the_active_pair_cancels_an_unsent_switch() {
        let mut settings = ready();
        let mut out = Effects::default();
        settings.select("model", "voice", false, &mut out).unwrap();
        assert!(settings.meta(false).config_options[0].pending.is_some());
        settings.select("model", "vision", false, &mut out).unwrap();
        assert!(
            settings
                .meta(false)
                .config_options
                .iter()
                .all(|option| option.pending.is_none())
        );
        settings.select("effort", "low", false, &mut out).unwrap();
        let mut params = json!({});
        settings.start(&mut params);
        assert_eq!(params, json!({}));
        settings.accepted(&mut out);
        settings.ended(&mut out);
        assert!(
            out.events
                .iter()
                .all(|event| !matches!(event, DirectAgentOutput::Notice { .. }))
        );
        assert!(settings.settled().is_none());
    }

    /// Repeating the switch that succeeds and reverting one that
    /// fails both leave the thread on the requested pair. Neither
    /// should ask the next turn to confirm it again.
    #[test]
    fn settling_a_start_rechecks_a_newer_pick_against_the_active_pair() {
        for accepted in [true, false] {
            let mut settings = ready();
            let mut out = Effects::default();
            settings.select("model", "voice", false, &mut out).unwrap();
            settings.start(&mut json!({}));
            let pick = if accepted { "voice" } else { "vision" };
            settings.select("model", pick, true, &mut out).unwrap();
            assert_eq!(
                settings.pending.as_ref().unwrap().model.as_deref(),
                Some(pick)
            );
            if accepted {
                settings.accepted(&mut out);
                settings.updated(
                    &json!({"model":"voice","effort":"medium"}),
                    20,
                    true,
                    &mut out,
                );
            } else {
                settings.rejected(&mut out);
            }
            let meta = settings.meta(accepted);
            assert_eq!(meta.config_options[0].current, pick);
            assert!(
                meta.config_options
                    .iter()
                    .all(|option| option.pending.is_none())
            );
            assert_eq!(settings.settled().is_some(), accepted);
            let mut params = json!({});
            settings.start(&mut params);
            assert_eq!(params, json!({}));
        }
    }

    /// Naming the current model must leave Codex free to choose effort
    /// when the thread has no explicit effort of its own.
    #[test]
    fn reselecting_the_current_model_preserves_provider_defaults() {
        let mut settings = ready();
        let mut out = Effects::default();
        settings.updated(&json!({"model":"voice","effort":null}), 20, false, &mut out);
        settings.select("model", "voice", false, &mut out).unwrap();
        let mut params = json!({});
        settings.start(&mut params);
        assert_eq!(params, json!({}));
    }

    /// An adoption between the settings notification and turn acceptance
    /// must preserve both the evidence and the offset it came from.
    #[test]
    fn either_order_needs_both_reports() {
        for reply_first in [false, true] {
            let mut settings = ready();
            let mut out = Effects::default();
            settings.select("model", "voice", false, &mut out).unwrap();
            settings.select("effort", "high", false, &mut out).unwrap();
            let mut params = json!({});
            settings.start(&mut params);
            assert_eq!(params, json!({"model":"voice","effort":"high"}));
            let report = json!({"model":"voice","effort":"high"});
            if reply_first {
                settings.accepted(&mut out);
            } else {
                settings.updated(&report, 42, true, &mut out);
                assert_eq!(settings.latest_position(), 42);
            }
            assert!(settings.settled().is_none());
            let mut restored: Settings =
                serde_json::from_value(serde_json::to_value(settings).unwrap()).unwrap();
            restored.validate().unwrap();
            if reply_first {
                restored.updated(&report, 42, true, &mut out);
            } else {
                restored.accepted(&mut out);
            }
            assert_eq!(
                restored.settled(),
                Some(DirectConfigOverrides {
                    model: Some("voice".into()),
                    effort: Some("high".into()),
                    accepted_at: 42
                })
            );
            assert!(restored.meta(true).config_options[0].pending.is_none());
            assert!(restored.supports_audio(true));
        }
    }

    /// A rejected start doesn't undo a later menu pick. Neither rejection,
    /// missing evidence nor clamping may overwrite a settled Restart pair.
    #[test]
    fn only_a_confirmed_switch_replaces_the_saved_pair() {
        let mut settings = ready();
        let mut out = Effects::default();
        settings.select("model", "voice", false, &mut out).unwrap();
        settings.start(&mut json!({}));
        settings.accepted(&mut out);
        settings.updated(
            &json!({"model":"voice","effort":"medium"}),
            20,
            true,
            &mut out,
        );
        let prior = settings.settled().unwrap();
        assert_eq!(prior.accepted_at, 20);
        settings.ended(&mut out);
        settings.select("model", "vision", false, &mut out).unwrap();
        settings.start(&mut json!({}));
        settings.select("model", "voice", true, &mut out).unwrap();
        settings.select("effort", "high", true, &mut out).unwrap();
        settings.rejected(&mut out);
        assert_eq!(
            settings.meta(false).config_options[1].pending.as_deref(),
            Some("high")
        );
        assert_eq!(settings.settled().as_ref(), Some(&prior));
        settings.start(&mut json!({}));
        settings.accepted(&mut out);
        settings.ended(&mut out);
        assert!(settings.awaiting_confirmation());
        settings.unverified(false, &mut out);
        assert!(settings.meta(false).config_options[1].pending.is_none());
        settings.select("effort", "high", false, &mut out).unwrap();
        settings.start(&mut json!({}));
        settings.accepted(&mut out);
        settings.updated(
            &json!({"model":"voice","effort":"medium"}),
            30,
            true,
            &mut out,
        );
        assert_eq!(settings.settled(), Some(prior));
    }

    /// A removed saved model mustn't take the provider down on Restart.
    /// Only committing the replacement thread saves what Codex kept, and
    /// a subsequent clear ignores any unsubmitted change.
    #[test]
    fn restart_fallback_and_clear_use_confirmed_settings() {
        let mut settings = catalog();
        let mut launch = plan();
        launch.model = Some("retired".into());
        launch.effort = Some("high".into());
        launch.exact_config_overrides = true;
        let mut params = json!({});
        settings.opening(&launch, &mut params);
        assert_eq!(params, json!({}));
        assert!(settings.settled().is_none());
        let mut out = Effects::default();
        let report = json!({"model":"vision","reasoningEffort":"low"});
        settings.opened(&launch, &report, 20, &mut out);
        let prior = settings.settled().unwrap();
        assert_eq!(prior.model.as_deref(), Some("vision"));
        assert_eq!(prior.accepted_at, 20);
        settings.select("model", "voice", false, &mut out).unwrap();
        settings.opening(&launch, &mut params);
        assert_eq!(
            params,
            json!({"model":"vision","config":{"model_reasoning_effort":"low"}})
        );
        assert_eq!(
            settings.meta(false).config_options[0].pending.as_deref(),
            Some("voice")
        );
        settings.opened(&launch, &report, 40, &mut out);
        assert!(settings.meta(false).config_options[0].pending.is_none());
        assert_eq!(settings.settled(), Some(prior));
    }

    /// A turn can finish before its metadata read. Once that read
    /// fails, the old model's audio capability must no longer apply.
    #[test]
    fn missing_confirmation_invalidates_the_old_models_audio() {
        let mut settings = ready();
        let mut out = Effects::default();
        settings.updated(&json!({"model":"voice","effort":null}), 10, false, &mut out);
        assert!(settings.supports_audio(false));
        settings.select("model", "vision", false, &mut out).unwrap();
        settings.start(&mut json!({}));
        settings.accepted(&mut out);
        settings.ended(&mut out);
        assert!(settings.awaiting_confirmation());
        settings.unverified(false, &mut out);
        assert!(!settings.supports_audio(false));
        assert!(settings.settled().is_none());
    }
}
