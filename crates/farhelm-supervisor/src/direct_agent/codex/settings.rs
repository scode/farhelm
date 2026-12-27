//! Codex has no immediate RPC for the slash menu's model and effort choices.
//! The next user turn carries them. Its acceptance and the report of the
//! resulting thread settings can arrive in either order. Only together do
//! they establish the pair plain Restart should keep.
//!
//! Model discovery is local to this provider and run. It supplies the slash
//! menu and attachment capabilities, never the helm's launch catalog.

use farhelm_proto::direct_agent::{
    ConfigCategory, ConfigChoice, ConfigOption, DIRECT_AGENT_MAX_LIST, DirectAgentOutput,
    MidTurnBehavior, ModeInfo, NoticeKind, SessionMeta,
};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::{
    direct_agent::{
        driver::{Effects, LaunchPlan},
        transcript::fits_stream_id,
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

/// The checkpoint retains all three stages of a pick. `pending` belongs
/// to the next start, `sent` to an unconfirmed start and `saved` to the
/// last confirmed switch. The reported thread settings can differ from
/// all three, e.g. when a provider clamps a requested effort.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Settings {
    models: Vec<Model>,
    pages: usize,
    cursor: Option<String>,
    guarded: Option<bool>,
    active: Pair,
    reroute: Option<Reroute>,
    pending: Option<Pair>,
    sent: Option<Sent>,
    saved: Option<Pair>,
    accepted_at: u64,
}

impl Settings {
    /// The frozen format 11 opening has no settings block until
    /// the first model discovery request changes this state.
    pub(super) fn is_default(&self) -> bool {
        self == &Self::default()
    }

    /// A choice for the next turn can be discarded on a successful
    /// clear. A change already sent still belongs to this thread.
    pub(super) fn awaiting_confirmation(&self) -> bool {
        self.sent.is_some()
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
        self.reroute = None;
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
        self.reroute = reroute;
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
                if !self
                    .model(next.model.as_deref())
                    .is_some_and(|row| row.efforts.iter().any(|id| id == value))
                {
                    return Err("Codex doesn't offer that effort for the next model. Choose a listed effort.".into());
                }
                Pair {
                    model: next.model.clone(),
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
        if let Some(requested) = self.pending.take() {
            params["model"] = json!(requested.model);
            if let Some(effort) = &requested.effort {
                params["effort"] = json!(effort);
            }
            self.sent = Some(Sent {
                requested,
                accepted: false,
                report_at: None,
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
            self.active = report;
            if let Some(sent) = &mut self.sent {
                sent.report_at = Some(end_offset);
                self.confirm(out);
            }
        } else {
            self.active = Pair::default();
            if let Some(sent) = &mut self.sent {
                sent.report_at = None;
            }
            out.notice(NoticeKind::Warning, "Codex didn't confirm the current model and effort. Check the provider on this host.".into());
        }
        self.publish(steer, out);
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
        if self.sent.take().is_some() {
            self.drop_redundant_choice();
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

    /// Don't wait forever for a settings report or attribute the next
    /// turn's settings to a turn that's already over.
    pub(super) fn ended(&mut self, out: &mut Effects) {
        self.reroute = None;
        if let Some(sent) = self.sent.take() {
            // A successful turn with no settings report could have
            // changed the model. Don't infer audio support for the next
            // prompt from what the old model advertised.
            if sent.accepted && sent.requested.model != self.active.model {
                self.active = Pair::default();
            }
            out.notice(NoticeKind::Warning, "Codex didn't confirm the model and effort before the turn ended. Restart keeps the last confirmed choice.".into());
        }
        self.publish(false, out);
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
    fn publish(&self, steer: bool, out: &mut Effects) {
        out.event(DirectAgentOutput::SessionMetaUpdated(self.meta(steer)));
    }

    /// Show only effective settings as current. A null effort means
    /// Codex's default, even if a model happens to advertise a concrete
    /// default effort in its picker row.
    pub(super) fn meta(&self, steer: bool) -> SessionMeta {
        let mut meta = SessionMeta {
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
        let pending = self
            .pending
            .as_ref()
            .or_else(|| self.sent.as_ref().map(|sent| &sent.requested));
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
            .model(self.next().model.as_deref())
            .map(|row| row.efforts.as_slice())
            .unwrap_or_default();
        if self.active.effort.is_some() || !efforts.is_empty() {
            meta.config_options.push(ConfigOption {
                id: "effort".into(),
                name: "Effort".into(),
                category: ConfigCategory::Effort,
                current: self
                    .active
                    .effort
                    .clone()
                    .unwrap_or_else(|| "Default".into()),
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
            || self
                .sent
                .as_ref()
                .is_some_and(|sent| bad_pair(&sent.requested))
            || (self.saved.is_none() && self.accepted_at != 0)
        {
            return Err("The saved Codex model settings are invalid.".into());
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

    /// An old audio capability must not survive a model change whose
    /// acceptance we observed without the corresponding settings report.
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
        assert!(!settings.supports_audio(false));
        assert!(settings.settled().is_none());
    }
}
