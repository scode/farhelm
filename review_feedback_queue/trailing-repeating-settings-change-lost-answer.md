# Repeating a settings change after a lost answer can overwrite a later setting

Reviewed commit: 898326a6fe487101fd8163479bc446f3a873c01b

## TLDR

The new advice says repeating a settings command will find out whether it succeeded. It can instead undo another
operator's more recent change.

## Details

Review agent-4/f1 at 898326a6fe487101fd8163479bc446f3a873c01b

Trace xtask/src/records/clone.rs:457-506,512-518,1246-1255. If a settings push lands, its reply is lost and the
following fetch fails, after_lost_answer recommends the same command again. Only this invocation retains the unconfirmed
commits. Another invocation starts empty at line 473, so if someone changed the setting after the lost reply, line 492
applies the original change again, e.g. reversing a later pause. Advise inspecting settings and confirming the desired
change before reapplying. The test a_settings_change_that_may_have_landed_says_so checks the uncertainty alone. Static
analysis only.

Suggested bucket: other, maintainer tooling. Confidence: confirmed by source.

Possible coverage: none

### Related report from agent-5/l5

Following the retry advice after an uncertain settings change can undo another maintainer's later pause or resume.

Review agent-5/l5 at 9b0a07a504707ce05dbde48df6494da40ee01b80

xtask/src/records/clone.rs:499-507,927-938,1243-54 says pushing again finds out first. Only the current invocation
remembers sent commits (:473,485,506). If the last transient push landed but its reply was lost, the command exits. A
subsequent writer changes the same setting. Following the advice starts a new edit with no remembered IDs and reapplies
the assignment to current contents (xtask/src/records/mod.rs:288-290,337-342). The history check described at
clone.rs:460-464 and tested at xtask/tests/records.rs:3059 protects only an in-process retry. Advise checking settings
overview and history first for uncertain settings writes, give the sent IDs, and avoid generic rerun advice there.

Suggested bucket: other. Maintainer tooling, manual retry required. Confidence: confirmed by source.

Possible coverage: Agent-4 f1 reports the same settings overwrite per coordinator. Consolidate this consequence. The
specific defect here is misleading manual retry advice, including after a failed follow-up fetch at
clone.rs:482,515,1253. That branch also loses diagnostics (l4), independently of any rerun. #7059 excludes settings
writes from automatic whole-command retry but retains this advice.
