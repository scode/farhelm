//! Measure the two processes that retain terminal state while a real
//! terminal host keeps reading a producer and the client stops viewing it.

mod rss;

use crate::harness::*;
use farhelm_supervisor::hosts::{DEFAULT_JOURNAL_CAP, HostTerminal, Liveness};

/// What `fake-agent --script flood-memory` writes for each input byte after
/// its warm-up (`flood_memory` in `farhelm-fixtures`, which this can't link).
const FLOOD_BATCH: u64 = 1024 * 1024;

/// Keep output coming, as fast as the supervisor processes it, until the host
/// has accepted a checkpoint at or past `minimum`.
///
/// Sampling just after a checkpoint compares the same part of each cycle,
/// since the journal may grow between checkpoints even at steady state.
///
/// Each batch is asked for only once the previous one is processed, so a slow
/// machine takes longer but never falls behind. Nothing here limits the total
/// time: it fails when one batch stops moving, or when output keeps moving
/// without a checkpoint for twice the most a checkpoint ever waits for.
async fn flood_until_checkpoint(h: &Harness, channel: u32, host: &HostTerminal, minimum: u64) {
    let mut status = host.subscribe();
    while host
        .status()
        .checkpoint
        .is_none_or(|checkpoint| checkpoint.offset < minimum)
    {
        let position = host.status().position.offset;
        assert!(
            position < minimum + DEFAULT_JOURNAL_CAP / 2,
            "processed output up to {position} without a checkpoint at or past {minimum}: {:?}",
            host.status().checkpoint
        );
        h.client.send_keys(channel, b"m".to_vec()).await;
        tokio::time::timeout(
            Duration::from_secs(30),
            status.wait_for(|status| status.position.offset >= position + FLOOD_BATCH),
        )
        .await
        .unwrap_or_else(|_| {
            let status = host.status();
            panic!(
                "a batch of output stopped moving: host liveness {:?}, started at {position}, \
                 now at {:?}, checkpoint {:?}",
                status.liveness, status.position, status.checkpoint
            )
        })
        .expect("host runtime stays alive while processing output");
    }
}

/// A busy terminal must keep its host and supervisor memory bounded with a
/// stalled viewer. Warm the scrollback, then start sampling after a
/// journal's worth of new output and an accepted checkpoint. The extra
/// output lets the emulator and host reuse storage before the baseline.
///
/// The supervisor's position in the journal shows that output really passed
/// through both processes while the viewer was paused. That position also
/// paces the output, so the amount measured is the same on any machine. Both
/// exact process identities are sampled under nextest's all-slot reservation.
#[farhelm_testtrace::test]
async fn memory_stays_flat_while_a_viewer_is_stalled() {
    // A viewer paused for a minute is normally detached (R-X59H1), and a slow
    // machine needs longer than that to process this much output. Keep the
    // stall for the whole measurement. Longer than nextest lets a test run,
    // so it is never what ends this one. Other tests cover the detach.
    let h = harness_with_timeouts(SupervisorTimeouts {
        stall_detach: Duration::from_secs(600),
        ..SupervisorTimeouts::default()
    })
    .await;
    let work = farhelm_teststate::tempdir().expect("working directory");
    let session = h
        .client
        .create_session(
            &work.path().to_string_lossy(),
            &fixture_cmd("fake-agent --script flood-memory"),
            None,
            80,
            24,
        )
        .await
        .expect("create a session with a gated producer");
    let host = h
        .sup
        .agent_host_for_test(&session.id)
        .await
        .expect("real host");
    let process = host.adopted_process().expect("adopted host process");
    let host_memory = rss::ProcessRss::bind(process.pid).expect("bind host RSS");
    assert_eq!(host_memory.start_time_ticks, process.start);
    let own_memory = rss::ProcessRss::bind(std::process::id()).expect("bind supervisor RSS");

    let (channel, mut seen, mut stream) = h.client.attach_live(&session.id, 80, 24).await.unwrap();
    wait_for(&mut stream, &mut seen, "FAKE-AGENT READY", 20).await;
    h.client.send_keys(channel, b"w".to_vec()).await;
    wait_for(&mut stream, &mut seen, "FLOOD-WARMED", 45).await;
    drop(seen);
    h.client.pause_output(channel).await;
    assert!(
        drain_for(&mut stream, &mut Vec::new(), Duration::from_secs(1))
            .await
            .is_none(),
        "the viewer must remain attached when paused"
    );

    let journal_target = host.status().position.offset + DEFAULT_JOURNAL_CAP;
    flood_until_checkpoint(&h, channel, &host, journal_target).await;
    assert!(matches!(host.liveness(), Liveness::Running { .. }));

    let sampling_started = std::time::Instant::now();
    let sample = |index| {
        let status = host.status();
        let offset = status.position.offset;
        let host_rss = host_memory.bytes().expect("terminal host RSS");
        let supervisor_rss = own_memory.bytes().expect("supervisor RSS");
        let record = serde_json::json!({
            "sample": index, "elapsed_ms": sampling_started.elapsed().as_millis(),
            "journal_offset": offset,
            "checkpoint_offset": status.checkpoint.map(|checkpoint| checkpoint.offset),
            "host_pid": host_memory.pid, "host_start_ticks": host_memory.start_time_ticks,
            "supervisor_pid": own_memory.pid, "supervisor_start_ticks": own_memory.start_time_ticks,
            "host_rss_bytes": host_rss, "supervisor_rss_bytes": supervisor_rss,
            "metric": "smaps_rollup.Rss",
        });
        tracing::info!(sample = %record, "stalled viewer RSS sample");
        eprintln!("RSS_SAMPLE {record}");
        (offset, host_rss, supervisor_rss)
    };
    let (initial_offset, host_baseline, supervisor_baseline) = sample(0);
    let (mut host_peak, mut supervisor_peak) = (host_baseline, supervisor_baseline);
    let mut sample_offset = initial_offset;
    for index in 1..=6 {
        // At least two more MiB per sample, so that no two samples observe
        // the same working set.
        flood_until_checkpoint(&h, channel, &host, sample_offset + 2 * 1024 * 1024).await;
        let (offset, host_rss, supervisor_rss) = sample(index);
        sample_offset = offset;
        host_peak = host_peak.max(host_rss);
        supervisor_peak = supervisor_peak.max(supervisor_rss);
    }
    assert!(
        sample_offset >= initial_offset + 8 * 1024 * 1024,
        "not enough output during sampling: {initial_offset} to {sample_offset} bytes"
    );
    const GROWTH_LIMIT: u64 = 8 * 1024 * 1024;
    let host_growth = host_peak - host_baseline;
    let supervisor_growth = supervisor_peak - supervisor_baseline;
    assert!(
        host_growth < GROWTH_LIMIT,
        "terminal host RSS grew by {host_growth} bytes"
    );
    assert!(
        supervisor_growth < GROWTH_LIMIT,
        "supervisor RSS grew by {supervisor_growth} bytes"
    );

    // The client has not drained this stream since it paused.
    // A held pause leaves no buffered output despite the journal's advance.
    assert!(
        tokio::time::timeout(Duration::from_millis(100), stream.recv())
            .await
            .is_err(),
        "the viewer received output or detached while it was paused"
    );
    h.client.resume_output(channel).await;
    let resumed = tokio::time::timeout(Duration::from_secs(15), stream.recv()).await;
    assert!(
        matches!(resumed, Ok(Some(TermEvent::Data(bytes))) if !bytes.is_empty()),
        "the same viewer must receive output again after resuming"
    );
}
