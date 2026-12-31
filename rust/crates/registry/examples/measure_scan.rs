//! Mesure réelle d'un scan de doublons via le noyau (même chemin que l'application).
//! Usage : cargo run --release -p registry --example measure_scan -- <dossier> [full|cancel]

use std::env;
use std::fs;
use std::thread;
use std::time::{Duration, Instant};

use commander_core::{CoreFacade, StartActionInput, TaskEventKind};
use module_api::ActionMode;
use registry::build_registry;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = env::args().collect();
    let scope = args
        .get(1)
        .ok_or("usage : measure_scan <dossier> [full|cancel]")?
        .clone();
    let mode = args.get(2).map(String::as_str).unwrap_or("full");
    let data_dir = env::temp_dir().join(format!(
        "commander-measure-{}",
        std::process::id()
    ));
    fs::create_dir_all(&data_dir)?;

    let facade = CoreFacade::new(build_registry()?, &data_dir, 3)?;
    println!(
        "measure_scan mode={} slots={} journal_mode={} data_dir={}",
        mode,
        facade.worker_slots(),
        facade.journal_mode()?,
        data_dir.display()
    );

    let started_at = Instant::now();
    let started = facade.start_action(StartActionInput {
        module_id: "disk-space".to_string(),
        action_id: "find_duplicates".to_string(),
        mode: ActionMode::Preview,
        params: serde_json::Value::Null,
        scope_path: scope.clone(),
    })?;
    println!("START task={}", started.task_id);

    let mut seq = 0u64;
    let mut cancel_requested_at: Option<Instant> = None;
    let mut progress_events = 0u64;
    let mut first_progress_ms: Option<u128> = None;
    let mut hash_start_ms: Option<u128> = None;

    loop {
        let events = facade.task_events(seq)?;
        for event in events {
            seq = event.seq;
            let elapsed_ms = started_at.elapsed().as_millis();
            match event.kind {
                TaskEventKind::Progress => {
                    progress_events += 1;
                    if first_progress_ms.is_none() {
                        first_progress_ms = Some(elapsed_ms);
                    }
                    let progress = event.progress.as_ref();
                    let stage = progress.map(|p| p.stage.as_str()).unwrap_or("");
                    if stage == "hash" && hash_start_ms.is_none() {
                        hash_start_ms = Some(elapsed_ms);
                    }
                    if let Some(progress) = progress {
                        println!(
                            "PROGRESS t_ms={} stage={} fraction={:.3} processed_bytes={} total_bytes={}",
                            elapsed_ms,
                            progress.stage,
                            progress.fraction,
                            progress.processed_bytes,
                            progress.total_bytes
                        );
                    }
                    if mode == "cancel"
                        && cancel_requested_at.is_none()
                        && stage == "hash"
                        && progress.is_some_and(|p| p.processed_bytes > 0)
                    {
                        facade.cancel_task(&started.task_id)?;
                        cancel_requested_at = Some(Instant::now());
                        println!("CANCEL_REQUESTED t_ms={}", elapsed_ms);
                    }
                }
                TaskEventKind::Completed | TaskEventKind::Cancelled | TaskEventKind::Failed => {
                    let terminal_ms = started_at.elapsed().as_millis();
                    println!(
                        "TERMINAL t_ms={} kind={:?} progress_events={} first_progress_ms={} hash_start_ms={}",
                        terminal_ms,
                        event.kind,
                        progress_events,
                        first_progress_ms.map(|v| v.to_string()).unwrap_or_else(|| "none".to_string()),
                        hash_start_ms.map(|v| v.to_string()).unwrap_or_else(|| "none".to_string()),
                    );
                    if let Some(requested_at) = cancel_requested_at {
                        println!(
                            "CANCEL_LATENCY ms={}",
                            requested_at.elapsed().as_millis()
                        );
                    }
                    if let Some(summary) = &event.summary {
                        println!("SUMMARY summary={summary}");
                    }
                    if let Some(error) = &event.error {
                        println!("ERROR error={error}");
                    }
                    if let Some(data) = &event.data {
                        for key in [
                            "scanned_files",
                            "scanned_bytes",
                            "candidate_groups",
                            "hashed_files",
                            "skipped_files",
                            "duplicate_groups",
                            "duplicate_files",
                            "reclaimable_bytes",
                        ] {
                            if let Some(value) = data.get(key) {
                                println!("DATA {key}={value}");
                            }
                        }
                    }
                    println!(
                        "FINAL active_task={:?}",
                        facade.active_task()?
                    );
                    return Ok(());
                }
            }
        }
        thread::sleep(Duration::from_millis(10));
    }
}
