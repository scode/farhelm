//! A launch has no usable root until its opening reply. A clear has
//! exactly one usable root throughout, the old one until the same checks
//! succeed for its replacement. An unsolicited thread/started establishes
//! neither. The supervisor checks capture ownership and goal consent
//! before launching a process to resume a thread.

use super::*;
use farhelm_proto::direct_agent::{ClearObstacle, clear_refused};

impl CodexDriver {
    /// A stop targets the original config read even after it has been
    /// answered. A checkpoint must tie it to exactly one outstanding RPC.
    pub(super) fn validate_opening(&self) -> Result<(), String> {
        let mut clears = self
            .pending
            .iter()
            .filter(|p| matches!(p.call, Call::ClearConfig | Call::ClearStart));
        let valid = match (self.clearing, clears.next()) {
            (None, None) => true,
            (Some(id), Some(p)) => {
                id != 0
                    && (if p.call == Call::ClearConfig {
                        id == p.id
                    } else {
                        id < p.id
                    })
                    && self.active_turn.is_none()
                    && self.input.active().is_none()
                    && self.recovery.is_none()
                    && !self.settings.awaiting_confirmation()
                    && self.requests.waiting() == 0
            }
            _ => false,
        };
        if !valid
            || clears.next().is_some()
            || self.resume_turn.as_ref().is_some_and(|(root, id)| {
                validate_named_conversation(root).is_err()
                    || !fits_stream_id(id)
                    || !self.pending.iter().any(|p| p.call == Call::Resume)
            })
        {
            return Err("Inconsistent Codex conversation opening".into());
        }
        Ok(())
    }

    /// The only place that chooses between starting and resuming. A
    /// named opening cannot fall back to start, even after an RPC error.
    /// A clear of a resumed session always starts a fresh conversation.
    pub(super) fn open_thread(
        &mut self,
        config: &Value,
        plan: &LaunchPlan,
        now_ms: u64,
        out: &mut Effects,
    ) -> Result<(), String> {
        let mut params = json!({"cwd":plan.cwd});
        let call = if self.clearing.is_some() {
            params["ephemeral"] = false.into();
            params["sessionStartSource"] = "clear".into();
            Call::ClearStart
        } else if let Some(id) = &plan.conversation {
            params["threadId"] = json!(id);
            params["excludeTurns"] = true.into();
            Call::Resume
        } else {
            params["ephemeral"] = false.into();
            Call::Start
        };
        policy::configure(config, plan, &mut params, &self.provider)?;
        self.permissions.configure(config, plan, &self.provider);
        self.settings.opening(plan, &mut params);
        if let Some(instructions) = policy::instructions(config, plan) {
            params["developerInstructions"] = Value::String(instructions);
        }
        self.request(call, params, now_ms, out)
    }

    /// A resume already names the thread whose permissions matter.
    /// For a new thread (including a clear), the opening reply will
    /// distinguish its reports from those of unrelated children. Until
    /// then a later safe report cannot erase an earlier failure.
    pub(super) fn opening_settings(
        &mut self,
        thread: Option<&str>,
        settings: &Value,
        plan: &LaunchPlan,
    ) -> Result<(), String> {
        let Some(opening) = self
            .pending
            .iter()
            .find(|p| matches!(p.call, Call::Start | Call::ClearStart | Call::Resume))
        else {
            return Ok(());
        };
        let id = thread
            .filter(|s| fits_stream_id(s))
            .ok_or("Codex changed settings without identifying the conversation.")?;
        let unrestricted = plan.guarded && policy::unrestricted(&settings["sandboxPolicy"]);
        if opening.call == Call::Resume {
            if Some(id) == plan.conversation.as_deref() {
                self.yolo |= unrestricted;
                policy::updated(settings, plan, &self.provider)?;
            }
        } else if policy::updated(settings, plan, &self.provider).is_err() {
            *self.early_failures.entry(id.to_owned()).or_default() |= unrestricted;
            if self.early_failures.len() > MAX_PENDING {
                return Err("Codex reported too many permission changes during startup.".into());
            }
        }
        Ok(())
    }

    /// Both the opening reply and any earlier settings reports for
    /// this root must agree with the launch policy. The warning stays
    /// latched even when the root itself is rejected.
    fn check_opening(
        &mut self,
        root: &str,
        result: &Value,
        plan: &LaunchPlan,
    ) -> Result<(), String> {
        self.yolo |= plan.guarded && policy::unrestricted(&result["sandbox"]);
        if let Some(unrestricted) = std::mem::take(&mut self.early_failures).get(root) {
            self.yolo |= *unrestricted;
            return Err("Codex changed permissions while opening the conversation.".into());
        }
        policy::opened(result, plan, &self.provider)
    }

    /// An active goal can beat the reply. Remember only the matching
    /// turn's identity, never a different thread's work or a decision
    /// offered before permissions have been verified.
    pub(super) fn observe_resume_turn(
        &mut self,
        method: &str,
        params: &Value,
        plan: &LaunchPlan,
    ) -> Result<(), String> {
        let Some(root) = &plan.conversation else {
            return Ok(());
        };
        if !self.pending.iter().any(|p| p.call == Call::Resume)
            || params["threadId"].as_str() != Some(root.as_str())
            || !matches!(method, "turn/started" | "turn/completed")
        {
            return Ok(());
        }
        let id = params["turn"]["id"]
            .as_str()
            .filter(|id| fits_stream_id(id))
            .ok_or("Codex did not identify a turn while resuming.")?;
        if method == "turn/started" {
            if self
                .resume_turn
                .as_ref()
                .is_some_and(|(_, active)| active != id)
            {
                return Err("Codex reported overlapping turns while resuming.".into());
            }
            self.resume_turn = Some((root.clone(), id.to_owned()));
        } else if self
            .resume_turn
            .as_ref()
            .is_some_and(|(_, active)| active == id)
        {
            self.resume_turn = None;
        }
        Ok(())
    }

    /// The resume target was verified by a cold read. Unlike a new
    /// thread it can be captured immediately. An active goal owns the
    /// next turn until completion, including ahead of a launch prompt.
    pub(super) fn accept_opening(
        &mut self,
        call: Call,
        result: &Value,
        plan: &LaunchPlan,
        now_ms: u64,
        out: &mut Effects,
        end_offset: u64,
    ) -> Result<(), String> {
        let thread = &result["thread"];
        let root = root_id(thread)?;
        let resume = call == Call::Resume;
        if resume != plan.conversation.is_some()
            || (resume && plan.conversation.as_deref() != Some(root))
        {
            return Err("Codex did not resume the requested conversation. Farhelm won't start another one in its place.".into());
        }
        self.check_opening(root, result, plan)?;
        if resume && thread["status"]["type"] == "active" && self.resume_turn.is_none() {
            return Err("Codex reported active work without identifying the turn. Check the conversation before sending more messages.".into());
        }
        self.projection.clear();
        self.root = Some(root.to_owned());
        self.publish_mcp_failures(root, out);
        self.confirmed = resume;
        self.settings.compact.opened(thread, resume);
        // On resume even an idle root may have an active goal. No
        // other input waits for this optional, read-only capability check.
        if resume && self.settings.compact.peer.is_some() {
            self.request(Call::CompactGoal, json!({"threadId":root}), now_ms, out)?;
        }
        self.permissions.opened(result, plan);
        self.settings.opened(plan, result, end_offset, out);
        if let Some((_, turn)) = self.resume_turn.take() {
            self.turn_started(&json!({"turn":{"id":turn}}), out)?;
            // Before verification we kept only the goal's identity.
            // Its model may already differ from the thread defaults.
            self.settings.context_interrupted = true;
        }
        self.opened_input(plan, now_ms, out)
    }

    /// Unsent choices are local and can be dropped on success. An
    /// unanswered change, or a wait that needs a human, cannot be moved
    /// to another thread. Background work can continue independently.
    pub(super) fn start_clear(
        &mut self,
        plan: &LaunchPlan,
        now_ms: u64,
        out: &mut Effects,
    ) -> Result<(), String> {
        if let Some(reason) = self.clear_refusal() {
            return Err(reason.into());
        }
        let id = self.next_id;
        self.request(
            Call::ClearConfig,
            json!({"cwd":plan.cwd,"includeLayers":true}),
            now_ms,
            out,
        )?;
        self.clearing = Some(id);
        Ok(())
    }

    /// Why a clear can't start now, or `None`. The permission offer shows the
    /// same answer, so the row that restores permissions is refused exactly
    /// when an ordinary `/clear` would be. Background work isn't a reason.
    pub(super) fn clear_refusal(&self) -> Option<&'static str> {
        if self.settings.compact.running() {
            return Some("compaction is in progress. Wait for it to finish, then try again.");
        }
        if self.phase() != DriverPhase::Ready || self.recovery.is_some() {
            return Some("the agent's session is not ready");
        }
        let obstacle = if self.clearing.is_some() {
            Some(ClearObstacle::Clearing)
        } else if self.blocking_question() {
            Some(ClearObstacle::Question)
        } else if self.requests.waiting() > 0 {
            Some(ClearObstacle::Permission)
        } else if self.input.active().is_some() || !self.input.queue.is_empty() {
            Some(ClearObstacle::Working)
        } else if self.settings.awaiting_confirmation() {
            Some(ClearObstacle::ConfirmingSetting)
        } else {
            None
        };
        obstacle.map(ClearObstacle::reason)
    }

    /// A refused candidate leaves the old session's policy intact. No
    /// candidate settings, captured ID, transcript or prompt is published
    /// before the entire opening passes.
    pub(super) fn clear_reply(
        &mut self,
        call: Call,
        result: Result<&Value, &Value>,
        plan: &LaunchPlan,
        now_ms: u64,
        out: &mut Effects,
        end_offset: u64,
    ) {
        let checked = result
            .map_err(|error| rpc::failure(call.method(), error))
            .and_then(|result| {
                if call == Call::ClearConfig {
                    return self.open_thread(result, plan, now_ms, out);
                }
                let root = root_id(&result["thread"])?;
                if Some(root) == self.root.as_deref()
                    || Some(root) == plan.conversation.as_deref()
                    || self.roster.linked(root)
                {
                    return Err("Codex returned an existing conversation.".into());
                }
                self.check_opening(root, result, plan)?;
                self.commit_clear(root, result, plan, now_ms, end_offset, out);
                Ok(())
            });
        if let Err(reason) = checked {
            self.keep_root(&reason, now_ms, out);
        }
    }

    /// Runtime publication waits for the checkpoint and durable capture
    /// withdrawal. The unsubscribe and first prompt are write-ahead
    /// intents of that same step, so neither can get ahead of the switch.
    fn commit_clear(
        &mut self,
        root: &str,
        result: &Value,
        plan: &LaunchPlan,
        now_ms: u64,
        end_offset: u64,
        out: &mut Effects,
    ) {
        let retired = self
            .root
            .replace(root.to_owned())
            .expect("a clear has a root");
        self.confirmed = false;
        self.pending.retain(|p| p.call != Call::CompactGoal);
        self.settings.compact.opened(&result["thread"], false);
        self.clearing = None;
        self.recovery = None;
        self.last_completed_turn = None;
        self.child_read = None;
        self.pending.retain(|p| p.call != Call::ChildRead);
        self.requests.end(out);
        self.projection.clear();
        out.fresh_transcript = true;
        let restoring = self.permissions.restores(plan);
        self.permissions.opened(result, plan);
        if restoring {
            let name = if plan.guarded {
                "Workspace write"
            } else {
                "Full access"
            };
            out.notice(
                NoticeKind::Info,
                format!("New conversation. Permissions returned to {name}."),
            );
        }
        self.publish_mcp_failures(root, out);
        self.settings.opened(plan, result, end_offset, out);
        let background = self.roster.clear();
        if !background.is_empty() {
            let work = clamp_text(&background.join(", "), MAX_DETAIL);
            out.notice(
                NoticeKind::Warning,
                format!(
                    "Work from the previous conversation is still running: {work}. \
                     Use Stop to end it, or Restart when available."
                ),
            );
        }
        if self
            .request(Call::Unsubscribe, json!({"threadId":retired}), now_ms, out)
            .is_err()
        {
            Self::unsubscribe_warning(out);
        }
        self.release(now_ms, out);
    }

    /// Unsubscribing is cleanup. No failure here can resurrect the
    /// previous root or make it the destination for a prompt.
    pub(super) fn unsubscribe_warning(out: &mut Effects) {
        out.notice(
            NoticeKind::Warning,
            "Codex didn't confirm that updates from the previous conversation stopped.".into(),
        );
    }

    /// Retire correlation first, including on broken stdin. A delayed
    /// success can no longer authorize the switch.
    pub(super) fn abandon_clear(&mut self, reason: &str, out: &mut Effects) {
        self.clearing = None;
        self.early_failures.clear();
        self.early_mcp_failures = Default::default();
        self.pending
            .retain(|p| !matches!(p.call, Call::ClearConfig | Call::ClearStart));
        out.notice(NoticeKind::Warning, clear_refused(reason));
    }

    /// Prompts from other agents wait for whichever root survives.
    /// Only call when stdin is still usable.
    pub(super) fn keep_root(&mut self, reason: &str, now_ms: u64, out: &mut Effects) {
        self.abandon_clear(reason, out);
        self.release(now_ms, out);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::direct_agent::checkpoint::tests::fixture_plan;
    use farhelm_proto::direct_agent::DirectAgentOutput as Event;

    /// Begin at the config read, after successful gateway and policy
    /// checks. A fresh client ID after every reply matters during adoption.
    fn resume(plan: &LaunchPlan) -> CodexDriver {
        let mut driver = CodexDriver::new(7);
        driver.provider = "openai".into();
        driver.next_id = 5;
        let mut out = Effects::observed(9);
        driver
            .request(Call::Config, json!({"cwd":plan.cwd}), 9, &mut out)
            .unwrap();
        let out = answer(&mut driver, plan, Call::Config, config("first"));
        let request = sent(&out, "thread/resume");
        let params = &request["params"];
        assert_eq!(params["threadId"], "conv-1");
        assert_eq!(params["excludeTurns"], true);
        assert_eq!(
            params["developerInstructions"],
            "first\n\nFarhelm instructions pointer"
        );
        assert_eq!(params["approvalsReviewer"], "auto_review");
        assert!(params.get("ephemeral").is_none());
        assert!(params.get("history").is_none());
        assert!(params.get("path").is_none());
        driver
    }

    /// Simulate a different configured instruction each time. Reusing
    /// the launch read on a later clear would overwrite an intervening edit.
    fn config(instructions: &str) -> Value {
        json!({"config":{"model_provider":"openai","developer_instructions":instructions,"default_permissions":null},"layers":[]})
    }

    /// A complete Guarded opening with no replayed history.
    fn opened(id: &str) -> Value {
        json!({
            "thread":{"id":id,"parentThreadId":null,"cwd":fixture_plan().cwd,"modelProvider":"openai",
                "ephemeral":false,"source":"appServer","status":{"type":"idle"},"turns":[]},
            "model":"pro","modelProvider":"openai","cwd":fixture_plan().cwd,"reasoningEffort":"high",
            "approvalPolicy":"on-request","approvalsReviewer":"auto_review",
            "sandbox":{"type":"workspaceWrite","networkAccess":false,"excludeTmpdirEnvVar":false,
                "excludeSlashTmp":false,"writableRoots":[]}
        })
    }

    /// Re-adopt at every boundary, including after a goal's turn start
    /// and between the two RPCs of a clear.
    fn receive(driver: &mut CodexDriver, plan: &LaunchPlan, message: Value) -> Effects {
        *driver = CodexDriver::restore(driver.save()).unwrap();
        let mut out = Effects::observed(10);
        driver.on_line(
            &serde_json::to_vec(&message).unwrap(),
            Some(&[]),
            plan,
            10,
            &mut out,
            50,
        );
        out
    }

    /// Reply by the driver's actual ID so child metadata reads can
    /// legitimately interleave without taking another call's answer.
    fn answer(driver: &mut CodexDriver, plan: &LaunchPlan, call: Call, result: Value) -> Effects {
        let id = driver
            .pending
            .iter()
            .find(|p| p.call == call)
            .expect("outstanding RPC")
            .id;
        receive(driver, plan, json!({"id":id,"result":result}))
    }

    /// Require exactly one matching write, even when the step also
    /// emits bookkeeping for background work.
    fn sent(out: &Effects, method: &str) -> Value {
        let mut matches = out
            .outbound
            .iter()
            .map(|m| rpc::decode(&m.bytes).unwrap())
            .filter(|v| v["method"] == method);
        let request = matches.next().expect("expected request");
        assert!(matches.next().is_none());
        request
    }

    /// A clear temporarily has two possible sources of notifications.
    /// Refusal must leave the current root's deduplication intact and
    /// discard the candidate's failures, even if the ID comes back.
    #[test]
    fn mcp_failures_follow_only_the_accepted_root() {
        let plan = LaunchPlan {
            initial_prompt: None,
            ..fixture_plan()
        };
        let mut driver = resume(&plan);
        let note = |thread: &str, name: &str, status: &str| {
            json!({
                "method":"mcpServer/startupStatus/updated",
                "params":{"threadId":thread,"name":name,"environmentId":null,"status":status}
            })
        };
        let warnings = |out: &Effects| {
            out.events
                .iter()
                .filter_map(|event| match event {
                    Event::Notice {
                        kind: NoticeKind::Warning,
                        text,
                    } if text.contains("MCP server") => Some(text.clone()),
                    _ => None,
                })
                .collect::<Vec<_>>()
        };
        for thread in ["conv-1", "child"] {
            assert!(receive(&mut driver, &plan, note(thread, "search", "failed")).is_empty());
        }
        let out = answer(&mut driver, &plan, Call::Resume, opened("conv-1"));
        assert_eq!(warnings(&out).len(), 1);
        assert_eq!(driver.phase(), DriverPhase::Ready);
        let unknown = |thread: &str| json!({"method":"future","params":{"threadId":thread}});
        assert!(!receive(&mut driver, &plan, unknown("conv-1")).is_empty());
        for reject in [true, false] {
            driver
                .start_clear(&plan, 10, &mut Effects::default())
                .unwrap();
            answer(&mut driver, &plan, Call::ClearConfig, config("updated"));
            assert!(receive(&mut driver, &plan, note("conv-1", "search", "failed")).is_empty());
            let current = receive(&mut driver, &plan, note("conv-1", "files", "failed"));
            assert_eq!(warnings(&current).len(), usize::from(reject));
            let name = if reject { "refused" } else { "search" };
            assert!(receive(&mut driver, &plan, note("new", name, "cancelled")).is_empty());
            for status in ["failed", "ready"] {
                assert!(receive(&mut driver, &plan, note("new", "recovered", status)).is_empty());
            }
            let mut candidate = opened("new");
            candidate["sandbox"]["networkAccess"] = reject.into();
            let out = answer(&mut driver, &plan, Call::ClearStart, candidate);
            assert_eq!(out.fresh_transcript, !reject);
            if reject {
                assert!(warnings(&out).is_empty());
                assert_eq!(driver.view().conversation.as_deref(), Some("conv-1"));
            } else {
                let shown = warnings(&out);
                assert_eq!(shown.len(), 1);
                assert!(shown[0].contains("search"));
            }
        }
        assert!(receive(&mut driver, &plan, note("conv-1", "another", "cancelled")).is_empty());
        assert!(receive(&mut driver, &plan, unknown("new")).is_empty());
    }

    /// A goal can start automatically before the resume result. The
    /// initial prompt must still start its own turn, never steer the goal.
    #[test]
    fn automatic_goal_before_resume_holds_the_launch_prompt() {
        let plan = fixture_plan();
        let mut driver = resume(&plan);
        receive(
            &mut driver,
            &plan,
            json!({"method":"turn/started","params":{"threadId":"conv-1","turn":{"id":"goal"}}}),
        );
        assert_eq!(driver.phase(), DriverPhase::Starting);
        let mut result = opened("conv-1");
        result["thread"]["status"] = json!({"type":"active","activeFlags":[]});
        let out = answer(&mut driver, &plan, Call::Resume, result);
        assert_eq!(driver.view().conversation.as_deref(), Some("conv-1"));
        assert_eq!(driver.active_turn.as_deref(), Some("goal"));
        assert_eq!(driver.queued_prompts().len(), 1);
        assert!(out.outbound.is_empty());
        let out = receive(
            &mut driver,
            &plan,
            json!({"method":"turn/completed","params":{"threadId":"conv-1","turn":{"id":"goal","status":"completed"}}}),
        );
        let start = sent(&out, "turn/start");
        assert_eq!(start["params"]["threadId"], "conv-1");
        assert_eq!(start["params"]["input"][0]["text"], "fix the build");
        assert!(driver.queued_prompts().is_empty());
    }

    /// A goal can reroute before the resume reply. Even a usage
    /// report after adoption can't tell us which model it came from.
    /// A new matching reroute supplies that missing evidence.
    #[test]
    fn an_early_goal_needs_fresh_model_evidence_for_context() {
        let plan = fixture_plan();
        let mut driver = resume(&plan);
        receive(
            &mut driver,
            &plan,
            json!({"method":"turn/started","params":{"threadId":"conv-1","turn":{"id":"goal"}}}),
        );
        let route = json!({"method":"model/rerouted","params":{"threadId":"conv-1","turnId":"goal","toModel":"other"}});
        receive(&mut driver, &plan, route.clone());
        let mut result = opened("conv-1");
        result["thread"]["status"] = json!({"type":"active","activeFlags":[]});
        answer(&mut driver, &plan, Call::Resume, result);
        let usage = json!({"method":"thread/tokenUsage/updated","params":{
            "threadId":"conv-1","turnId":"goal","tokenUsage":{
                "modelContextWindow":100000,"last":{"totalTokens":42000,"inputTokens":40000,"outputTokens":2000}
            }
        }});
        assert!(receive(&mut driver, &plan, usage.clone()).is_empty());
        assert!(driver.view().meta.context.is_none());
        receive(&mut driver, &plan, route);
        receive(&mut driver, &plan, usage);
        assert_eq!(driver.view().meta.context.unwrap().used, 42_000);
    }

    /// An answer for another root or a wider sandbox cannot authorize
    /// even the first prompt. Contain any goal already observed on the
    /// requested thread, without adopting the returned ID.
    #[test]
    fn bad_resume_interrupts_an_early_goal_without_starting_another_thread() {
        let plan = fixture_plan();
        let mut widened = opened("conv-1");
        widened["sandbox"]["networkAccess"] = true.into();
        for result in [opened("different"), widened] {
            let mut driver = resume(&plan);
            receive(
                &mut driver,
                &plan,
                json!({"method":"turn/started","params":{"threadId":"conv-1","turn":{"id":"goal"}}}),
            );
            let out = answer(&mut driver, &plan, Call::Resume, result);
            assert!(matches!(driver.phase(), DriverPhase::Failed(_)));
            assert!(driver.root.is_none());
            assert!(out.withdraw_unsent);
            assert_eq!(out.outbound.len(), 1);
            assert_eq!(
                sent(&out, "turn/interrupt")["params"],
                json!({"threadId":"conv-1","turnId":"goal"})
            );
        }
    }

    /// An unrestricted report on the requested thread must interrupt
    /// work immediately. A child on the same stream cannot trigger that
    /// interrupt, and a late successful resume cannot undo it.
    #[test]
    fn early_widening_interrupts_only_the_resuming_goal() {
        let plan = fixture_plan();
        let mut driver = resume(&plan);
        let id = driver.pending[0].id;
        receive(
            &mut driver,
            &plan,
            json!({"method":"turn/started","params":{
                "threadId":"conv-1","turn":{"id":"goal"}
            }}),
        );
        let report = |thread: &str| {
            json!({"method":"thread/settings/updated","params":{
                "threadId":thread,"threadSettings":{"sandboxPolicy":{"type":"dangerFullAccess"}}
            }})
        };
        let child = receive(&mut driver, &plan, report("worker"));
        assert!(child.outbound.is_empty());
        assert!(!driver.view().yolo_latched);
        let out = receive(&mut driver, &plan, report("conv-1"));
        assert!(driver.view().yolo_latched);
        assert_eq!(
            sent(&out, "turn/interrupt")["params"],
            json!({"threadId":"conv-1","turnId":"goal"})
        );
        let late = receive(
            &mut driver,
            &plan,
            json!({"id":id,"result":opened("conv-1")}),
        );
        assert!(late.outbound.is_empty());
        assert!(matches!(driver.phase(), DriverPhase::Failed(_)));
    }

    /// A safe reply cannot erase an earlier widening on the candidate.
    /// Keep the old root and its capture even across supervisor adoption.
    #[test]
    fn early_candidate_widening_prevents_a_clear() {
        let plan = LaunchPlan {
            initial_prompt: None,
            ..fixture_plan()
        };
        let mut driver = resume(&plan);
        answer(&mut driver, &plan, Call::Resume, opened("conv-1"));
        driver
            .start_clear(&plan, 10, &mut Effects::observed(10))
            .unwrap();
        answer(&mut driver, &plan, Call::ClearConfig, config("updated"));
        receive(
            &mut driver,
            &plan,
            json!({"method":"thread/settings/updated","params":{
                "threadId":"new","threadSettings":{"sandboxPolicy":{"type":"dangerFullAccess"}}
            }}),
        );
        let out = answer(&mut driver, &plan, Call::ClearStart, opened("new"));
        assert!(!out.fresh_transcript);
        assert!(out.outbound.is_empty());
        assert!(out.events.iter().any(|event| matches!(
            event,
            Event::Notice {
                kind: NoticeKind::Warning,
                ..
            }
        )));
        let restored = CodexDriver::restore(driver.save()).unwrap();
        assert!(restored.view().yolo_latched);
        assert_eq!(restored.phase(), DriverPhase::Ready);
        assert_eq!(restored.view().conversation.as_deref(), Some("conv-1"));
        assert!(restored.pending_change(&plan).is_none());
    }

    /// The old thread remains resumable even after a rejected candidate.
    /// A successful second clear names the work left behind and keeps
    /// counting it for Restart without retaining its decision origins.
    #[test]
    fn clear_commits_only_a_safe_candidate_and_names_background_work() {
        let plan = LaunchPlan {
            initial_prompt: None,
            ..fixture_plan()
        };
        let mut driver = resume(&plan);
        answer(&mut driver, &plan, Call::Resume, opened("conv-1"));
        assert_eq!(driver.phase(), DriverPhase::Ready);
        driver.roster.observe(
            "conv-1",
            "thread/started",
            &json!({"thread":{
                "id":"worker","parentThreadId":"conv-1","agentNickname":"Random",
                "source":{"subAgent":{"thread_spawn":{
                    "parent_thread_id":"conv-1","agent_path":"/root/ui/helper"}}},
                "status":{"type":"active","activeFlags":[]}
            }}),
            Some(1),
        );
        driver.roster.observe(
            "conv-1",
            "item/started",
            &json!({"threadId":"conv-1","turnId":"t","item":{
                "type":"commandExecution","id":"job","status":"inProgress","command":"serve"
            }}),
            Some(2),
        );
        driver.roster.observe(
            "conv-1",
            "turn/completed",
            &json!({"threadId":"conv-1","turn":{"id":"t","status":"completed"}}),
            Some(3),
        );
        assert_eq!(driver.roster.background_count(), 2);
        for (candidate, network, safe) in [
            ("new", true, false),
            ("worker", false, false),
            ("new", false, true),
        ] {
            let mut out = Effects::observed(10);
            driver
                .on_input(DirectAgentInput::NewConversation, &plan, 10, &mut out)
                .unwrap();
            let pending = driver.pending_change(&plan).unwrap();
            assert_eq!(sent(&out, "config/read")["id"], pending.id);
            let out = answer(&mut driver, &plan, Call::ClearConfig, config("updated"));
            assert_eq!(driver.pending_change(&plan), Some(pending));
            let start = sent(&out, "thread/start");
            assert_eq!(start["params"]["sessionStartSource"], "clear");
            assert_eq!(
                start["params"]["developerInstructions"],
                "updated\n\nFarhelm instructions pointer"
            );
            assert!(start["params"].get("threadId").is_none());
            let mut result = opened(candidate);
            result["sandbox"]["networkAccess"] = network.into();
            let out = answer(&mut driver, &plan, Call::ClearStart, result);
            assert!(driver.pending_change(&plan).is_none());
            assert_eq!(out.fresh_transcript, safe);
            assert_eq!(driver.roster.background_count(), 2);
            if safe {
                assert!(driver.view().conversation.is_none());
                assert_eq!(driver.unconfirmed_conversation(), Some("new"));
                assert_eq!(
                    sent(&out, "thread/unsubscribe")["params"]["threadId"],
                    "conv-1"
                );
                assert!(out.events.iter().any(|e|matches!(e,Event::Notice{kind:NoticeKind::Warning,text} if text.contains("ui/helper") && !text.contains("/root/") && text.contains("serve"))));
            } else {
                assert_eq!(driver.view().conversation.as_deref(), Some("conv-1"));
                assert!(
                    !out.outbound
                        .iter()
                        .any(|m| rpc::decode(&m.bytes).unwrap()["method"] == "thread/unsubscribe")
                );
            }
        }
    }
}
