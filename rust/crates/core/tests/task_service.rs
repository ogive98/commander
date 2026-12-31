use std::fs;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{mpsc, Arc};
use std::time::{Duration, Instant};

use commander_core::{
    AuditService, CoreError, PlanService, Storage, TaskEvent, TaskEventKind, TaskService,
};
use module_api::{
    ActionMode, ModuleAction, ModuleContext, ModuleCost, ModuleError, ModuleManifest, ModuleRequest,
    ModuleResponse, ModuleUi, PreviewPlan, ProgressUpdate, ToolboxModule, MODULE_API_VERSION,
};

fn base_manifest(id: &str, action: &str, route: &str) -> ModuleManifest {
    ModuleManifest {
        id: id.to_string(),
        name_key: "module.test.name".to_string(),
        version: "0.1.0".to_string(),
        api_version: MODULE_API_VERSION,
        platforms: vec!["windows".to_string()],
        permissions: Vec::new(),
        cost: ModuleCost::Free,
        ui: ModuleUi {
            route: route.to_string(),
            icon: "test".to_string(),
        },
        actions: vec![ModuleAction {
            id: action.to_string(),
            label_key: "module.test.label".to_string(),
            description_key: "module.test.description".to_string(),
            default_mode: ActionMode::Preview,
        }],
        automation_actions: Vec::new(),
    }
}

fn preview_request(action: &str) -> ModuleRequest {
    ModuleRequest {
        action_id: action.to_string(),
        params: serde_json::Value::Null,
        mode: ActionMode::Preview,
        plan_ref: None,
    }
}

struct WorkProbe {
    jobs: usize,
    job_delay: Duration,
    current: AtomicUsize,
    max_seen: AtomicUsize,
    completed: AtomicUsize,
    slots_seen: AtomicUsize,
}

impl WorkProbe {
    fn new(jobs: usize, delay_ms: u64) -> Arc<Self> {
        Arc::new(Self {
            jobs,
            job_delay: Duration::from_millis(delay_ms),
            current: AtomicUsize::new(0),
            max_seen: AtomicUsize::new(0),
            completed: AtomicUsize::new(0),
            slots_seen: AtomicUsize::new(0),
        })
    }
}

struct WorkModule {
    manifest: ModuleManifest,
    probe: Arc<WorkProbe>,
}

impl ToolboxModule for WorkModule {
    fn manifest(&self) -> &ModuleManifest {
        &self.manifest
    }

    fn execute(
        &self,
        request: ModuleRequest,
        ctx: &ModuleContext,
    ) -> Result<ModuleResponse, ModuleError> {
        if request.action_id != "work" {
            return Err(ModuleError::UnsupportedAction(request.action_id));
        }
        let task = ctx.task();
        let slots = task.worker_slots();
        self.probe.slots_seen.store(slots, Ordering::SeqCst);
        let (sender, receiver) = mpsc::channel::<()>();
        for _ in 0..self.probe.jobs {
            let probe = self.probe.clone();
            let sender = sender.clone();
            let progress = task.progress_handle();
            let total = self.probe.jobs;
            task.submit(Box::new(move || {
                let running = probe.current.fetch_add(1, Ordering::SeqCst) + 1;
                probe.max_seen.fetch_max(running, Ordering::SeqCst);
                std::thread::sleep(probe.job_delay);
                probe.current.fetch_sub(1, Ordering::SeqCst);
                let done = probe.completed.fetch_add(1, Ordering::SeqCst) + 1;
                progress.report(ProgressUpdate {
                    stage: "work".to_string(),
                    fraction: done as f32 / total as f32,
                    processed_bytes: done as u64,
                    total_bytes: total as u64,
                    message: format!("travaux {done}/{total}"),
                });
                let _ = sender.send(());
            }))?;
        }
        drop(sender);
        for _ in 0..self.probe.jobs {
            receiver
                .recv_timeout(Duration::from_secs(10))
                .map_err(|_| ModuleError::Internal("travaux non terminés".to_string()))?;
        }
        Ok(ModuleResponse::Preview(PreviewPlan {
            summary: format!(
                "{} travaux terminés",
                self.probe.completed.load(Ordering::SeqCst)
            ),
            data: serde_json::json!({
                "jobs": self.probe.jobs,
                "max_concurrent": self.probe.max_seen.load(Ordering::SeqCst),
                "slots": slots,
            }),
        }))
    }
}

struct SleepyModule {
    manifest: ModuleManifest,
    started: Arc<AtomicBool>,
    cancelled_seen: Arc<AtomicBool>,
}

impl ToolboxModule for SleepyModule {
    fn manifest(&self) -> &ModuleManifest {
        &self.manifest
    }

    fn execute(
        &self,
        _request: ModuleRequest,
        ctx: &ModuleContext,
    ) -> Result<ModuleResponse, ModuleError> {
        self.started.store(true, Ordering::SeqCst);
        let cancel = ctx.task().cancel_handle();
        let deadline = Instant::now() + Duration::from_secs(10);
        while Instant::now() < deadline {
            if cancel.is_cancelled() {
                self.cancelled_seen.store(true, Ordering::SeqCst);
                return Err(ModuleError::Cancelled);
            }
            std::thread::sleep(Duration::from_millis(5));
        }
        Err(ModuleError::Internal("délai de test dépassé".to_string()))
    }
}

struct FailingModule {
    manifest: ModuleManifest,
}

impl ToolboxModule for FailingModule {
    fn manifest(&self) -> &ModuleManifest {
        &self.manifest
    }

    fn execute(
        &self,
        _request: ModuleRequest,
        _ctx: &ModuleContext,
    ) -> Result<ModuleResponse, ModuleError> {
        Err(ModuleError::Internal("échec simulé".to_string()))
    }
}

struct Harness {
    temp: tempfile::TempDir,
    storage: Arc<Storage>,
    plans: Arc<PlanService>,
    audit: Arc<AuditService>,
    tasks: TaskService,
}

impl Harness {
    fn new(slots: usize) -> Self {
        let temp = tempfile::tempdir().unwrap();
        let storage = Arc::new(Storage::open(temp.path().join("commander.db")).unwrap());
        let plans = Arc::new(PlanService::new(storage.clone()));
        let audit = Arc::new(AuditService::new(storage.clone()));
        let tasks = TaskService::new(storage.clone(), plans.clone(), audit.clone(), slots).unwrap();
        Self {
            temp,
            storage,
            plans,
            audit,
            tasks,
        }
    }
}

fn wait_terminal(tasks: &TaskService, after_seq: u64) -> (u64, TaskEvent) {
    let deadline = Instant::now() + Duration::from_secs(15);
    let mut seq = after_seq;
    loop {
        for event in tasks.events_since(seq).unwrap() {
            seq = event.seq;
            if event.kind != TaskEventKind::Progress {
                return (seq, event);
            }
        }
        assert!(Instant::now() < deadline, "événement terminal non reçu à temps");
        std::thread::sleep(Duration::from_millis(5));
    }
}

#[test]
fn runs_preview_jobs_with_bounded_concurrency_and_persists_plan_audit() {
    let harness = Harness::new(2);
    assert_eq!(harness.tasks.worker_slots(), 2);
    let scope = harness.temp.path().join("scope");
    fs::create_dir_all(&scope).unwrap();

    let probe = WorkProbe::new(8, 30);
    let module = Arc::new(WorkModule {
        manifest: base_manifest("work-tool", "work", "/work"),
        probe: probe.clone(),
    });
    let info = harness
        .tasks
        .start(module, preview_request("work"), scope.clone(), None)
        .unwrap();
    assert_eq!(info.module_id, "work-tool");
    assert_eq!(info.action_id, "work");
    assert_eq!(info.mode, ActionMode::Preview);
    assert_eq!(info.scope_root, scope.to_string_lossy());

    let (last_seq, terminal) = wait_terminal(&harness.tasks, 0);
    assert_eq!(terminal.kind, TaskEventKind::Completed);
    assert_eq!(terminal.task_id, info.task_id);
    assert_eq!(terminal.summary.as_deref(), Some("8 travaux terminés"));
    let data = terminal.data.clone().expect("données de résultat");
    assert_eq!(data["jobs"], 8);
    assert_eq!(data["slots"], 2);
    let max_concurrent = data["max_concurrent"].as_u64().unwrap();
    assert!(
        max_concurrent == 2,
        "les deux emplacements doivent travailler en parallèle (max={max_concurrent})"
    );
    assert_eq!(probe.completed.load(Ordering::SeqCst), 8);
    assert_eq!(probe.slots_seen.load(Ordering::SeqCst), 2);

    let plan_ref = terminal.plan_ref.clone().expect("plan_ref présent");
    let plan = harness.plans.get(&plan_ref).unwrap();
    assert_eq!(plan.task_id, info.task_id);
    assert_eq!(plan.module_id, "work-tool");
    assert_eq!(plan.action_id, "work");
    assert_eq!(plan.kind, "preview");
    assert_eq!(plan.scope_root, scope.to_string_lossy());
    assert_eq!(plan.summary, "8 travaux terminés");
    let payload: serde_json::Value = serde_json::from_str(&plan.payload_json).unwrap();
    assert_eq!(payload["jobs"], 8);

    let task = harness.storage.get_task(&info.task_id).unwrap().unwrap();
    assert_eq!(task.module_id, "work-tool");
    assert_eq!(task.status, "completed");
    assert_eq!(task.plan_ref.as_deref(), Some(plan_ref.as_str()));
    assert_eq!(task.error, None);
    assert!(task.finished_at.is_some());
    assert_eq!(harness.tasks.active_task().unwrap(), None);

    let events = harness.tasks.events_since(0).unwrap();
    assert!(events.iter().any(|event| event.kind == TaskEventKind::Progress));
    let seqs: Vec<u64> = events.iter().map(|event| event.seq).collect();
    assert!(seqs.windows(2).all(|pair| pair[0] < pair[1]));
    assert_eq!(events.last().map(|event| event.seq), Some(last_seq));

    let audit = harness.audit.recent(10).unwrap();
    assert_eq!(audit.len(), 2);
    assert_eq!(audit[0].event_type, "task_completed");
    assert_eq!(audit[0].outcome, "completed");
    assert_eq!(audit[0].plan_ref.as_deref(), Some(plan_ref.as_str()));
    assert_eq!(audit[0].details_json, r#"{"mode":"preview"}"#);
    assert_eq!(audit[1].event_type, "task_started");
    assert_eq!(audit[1].outcome, "running");
    assert_eq!(
        harness.storage.journal_mode().unwrap().to_ascii_lowercase(),
        "wal"
    );
}

#[test]
fn rejects_second_start_while_running_then_accepts_after_cancel() {
    let harness = Harness::new(1);
    let started = Arc::new(AtomicBool::new(false));
    let cancelled_seen = Arc::new(AtomicBool::new(false));
    let sleepy = Arc::new(SleepyModule {
        manifest: base_manifest("sleepy", "sleep", "/sleepy"),
        started: started.clone(),
        cancelled_seen: cancelled_seen.clone(),
    });
    let scope = harness.temp.path().to_path_buf();

    let first = harness
        .tasks
        .start(sleepy, preview_request("sleep"), scope.clone(), None)
        .unwrap();
    assert_eq!(
        harness.tasks.active_task().unwrap().as_deref(),
        Some(first.task_id.as_str())
    );
    let start_deadline = Instant::now() + Duration::from_secs(5);
    while !started.load(Ordering::SeqCst) {
        assert!(Instant::now() < start_deadline, "le module n'a pas démarré");
        std::thread::sleep(Duration::from_millis(2));
    }

    let second = harness.tasks.start(
        Arc::new(FailingModule {
            manifest: base_manifest("broken", "fail", "/broken"),
        }),
        preview_request("fail"),
        scope.clone(),
        None,
    );
    match second {
        Err(CoreError::TaskAlreadyRunning(id)) => assert_eq!(id, first.task_id),
        other => panic!("TaskAlreadyRunning attendu, obtenu : {other:?}"),
    }

    harness.tasks.cancel(&first.task_id).unwrap();
    let (terminal_seq, terminal) = wait_terminal(&harness.tasks, 0);
    assert_eq!(terminal.kind, TaskEventKind::Cancelled);
    assert_eq!(terminal.task_id, first.task_id);
    assert_eq!(terminal.plan_ref, None);
    assert_eq!(terminal.error, None);
    assert!(cancelled_seen.load(Ordering::SeqCst));
    assert_eq!(harness.tasks.active_task().unwrap(), None);
    assert!(matches!(
        harness.tasks.cancel(&first.task_id),
        Err(CoreError::TaskNotFound(_))
    ));

    let task = harness.storage.get_task(&first.task_id).unwrap().unwrap();
    assert_eq!(task.status, "cancelled");
    assert_eq!(task.plan_ref, None);
    assert_eq!(task.error, None);
    assert!(task.finished_at.is_some());

    let audit = harness.audit.recent(10).unwrap();
    assert_eq!(audit[0].event_type, "task_cancelled");
    assert_eq!(audit[0].outcome, "cancelled");
    assert_eq!(audit[1].event_type, "task_started");

    let probe = WorkProbe::new(1, 5);
    let next = harness
        .tasks
        .start(
            Arc::new(WorkModule {
                manifest: base_manifest("work-tool", "work", "/work"),
                probe: probe.clone(),
            }),
            preview_request("work"),
            scope,
            None,
        )
        .unwrap();
    assert_ne!(next.task_id, first.task_id);
    let (_, done) = wait_terminal(&harness.tasks, terminal_seq);
    assert_eq!(done.kind, TaskEventKind::Completed);
    assert_eq!(done.task_id, next.task_id);
    assert_eq!(probe.completed.load(Ordering::SeqCst), 1);
}

#[test]
fn records_failure_event_and_audit() {
    let harness = Harness::new(1);
    let info = harness
        .tasks
        .start(
            Arc::new(FailingModule {
                manifest: base_manifest("broken", "fail", "/broken"),
            }),
            preview_request("fail"),
            harness.temp.path().to_path_buf(),
            None,
        )
        .unwrap();
    let (_, terminal) = wait_terminal(&harness.tasks, 0);
    assert_eq!(terminal.kind, TaskEventKind::Failed);
    assert_eq!(terminal.task_id, info.task_id);
    assert_eq!(terminal.plan_ref, None);
    assert!(terminal
        .error
        .as_deref()
        .unwrap_or_default()
        .contains("échec simulé"));

    let task = harness.storage.get_task(&info.task_id).unwrap().unwrap();
    assert_eq!(task.status, "failed");
    assert!(task.error.as_deref().unwrap_or_default().contains("échec simulé"));
    assert_eq!(task.plan_ref, None);
    assert_eq!(harness.tasks.active_task().unwrap(), None);

    let audit = harness.audit.recent(10).unwrap();
    assert_eq!(audit[0].event_type, "task_failed");
    assert_eq!(audit[0].outcome, "failed");
    let details: serde_json::Value = serde_json::from_str(&audit[0].details_json).unwrap();
    assert_eq!(details["mode"], "preview");
    assert!(details["error"].as_str().unwrap_or_default().contains("échec simulé"));
}

#[test]
fn clamps_worker_slots_and_rejects_unknown_cancel() {
    let harness = Harness::new(0);
    assert_eq!(harness.tasks.worker_slots(), 1);
    assert!(matches!(
        harness.tasks.cancel("task-inconnue"),
        Err(CoreError::TaskNotFound(_))
    ));
    let scope = harness.temp.path().to_path_buf();
    let probe = WorkProbe::new(2, 1);
    let info = harness
        .tasks
        .start(
            Arc::new(WorkModule {
                manifest: base_manifest("work-tool", "work", "/work"),
                probe: probe.clone(),
            }),
            preview_request("work"),
            scope,
            None,
        )
        .unwrap();
    let (_, terminal) = wait_terminal(&harness.tasks, 0);
    assert_eq!(terminal.kind, TaskEventKind::Completed);
    let data = terminal.data.unwrap();
    assert_eq!(data["slots"], 1);
    assert_eq!(data["max_concurrent"], 1);
    assert_eq!(data["jobs"], 2);
    assert_eq!(probe.completed.load(Ordering::SeqCst), 2);
    assert_eq!(harness.tasks.worker_slots(), 1);
    let _ = info;

    let temp = tempfile::tempdir().unwrap();
    let storage = Arc::new(Storage::open(temp.path().join("clamp.db")).unwrap());
    let plans = Arc::new(PlanService::new(storage.clone()));
    let audit = Arc::new(AuditService::new(storage.clone()));
    let wide = TaskService::new(storage, plans, audit, 99).unwrap();
    assert_eq!(wide.worker_slots(), 4);
}
