use std::collections::BTreeMap;
use std::io::Read;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{mpsc, Arc};

use module_api::{
    ActionMode, CancelHandle, FsCapability, FsEntryKind, ModuleContext, ModuleError, ModuleManifest,
    ModuleRequest, ModuleResponse, PreviewPlan, ProgressHandle, ProgressUpdate, ToolboxModule,
};
use serde::{Deserialize, Serialize};

pub const MODULE_ID: &str = "disk-space";
pub const ACTION_FIND_DUPLICATES: &str = "find_duplicates";
pub const MANIFEST_TOML: &str = include_str!("../module.toml");
const HASH_CHUNK_BYTES: usize = 64 * 1024;
const DISCOVER_REPORT_EVERY_FILES: u64 = 256;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DuplicateGroup {
    pub size_bytes: u64,
    pub hash: String,
    pub reclaimable_bytes: u64,
    pub files: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DuplicatesPreview {
    pub module: String,
    pub kind: String,
    pub scanned_files: u64,
    pub scanned_bytes: u64,
    pub candidate_groups: u64,
    pub hashed_files: u64,
    pub skipped_files: u64,
    pub duplicate_groups: u64,
    pub duplicate_files: u64,
    pub reclaimable_bytes: u64,
    pub groups: Vec<DuplicateGroup>,
}

pub struct DiskSpaceModule {
    manifest: ModuleManifest,
}

impl DiskSpaceModule {
    pub fn new() -> Result<Self, ModuleError> {
        let manifest: ModuleManifest = toml::from_str(MANIFEST_TOML).map_err(|error| {
            ModuleError::Internal(format!("manifeste disk-space invalide : {error}"))
        })?;
        Ok(Self { manifest })
    }
}

impl ToolboxModule for DiskSpaceModule {
    fn manifest(&self) -> &ModuleManifest {
        &self.manifest
    }

    fn execute(
        &self,
        request: ModuleRequest,
        ctx: &ModuleContext,
    ) -> Result<ModuleResponse, ModuleError> {
        find_duplicates(&request, ctx)
    }
}

enum HashOutcome {
    Hash(String),
    Skipped,
    Cancelled,
}

struct FileHashResult {
    relative_path: String,
    size_bytes: u64,
    outcome: HashOutcome,
}

fn find_duplicates(
    request: &ModuleRequest,
    ctx: &ModuleContext,
) -> Result<ModuleResponse, ModuleError> {
    if request.action_id != ACTION_FIND_DUPLICATES {
        return Err(ModuleError::UnsupportedAction(request.action_id.clone()));
    }
    if request.mode != ActionMode::Preview {
        return Err(ModuleError::ModeNotAllowed(format!(
            "mode {:?} absent du prototype (aperçu uniquement)",
            request.mode
        )));
    }

    let fs = ctx.fs()?.clone();
    let task = ctx.task();
    let cancel = task.cancel_handle();
    let progress = task.progress_handle();
    let worker_slots = task.worker_slots().max(1);

    if cancel.is_cancelled() {
        return Err(ModuleError::Cancelled);
    }

    let mut scanned_files: u64 = 0;
    let mut scanned_bytes: u64 = 0;
    let mut by_size: BTreeMap<u64, Vec<String>> = BTreeMap::new();
    let mut pending_dirs = vec![String::new()];
    let mut next_discover_report = DISCOVER_REPORT_EVERY_FILES;

    progress.report(ProgressUpdate {
        stage: "discover".to_string(),
        fraction: 0.0,
        processed_bytes: 0,
        total_bytes: 0,
        message: "Analyse de l'arborescence".to_string(),
    });

    while let Some(dir) = pending_dirs.pop() {
        if cancel.is_cancelled() {
            return Err(ModuleError::Cancelled);
        }
        let entries = match fs.list_directory(&dir) {
            Ok(entries) => entries,
            Err(ModuleError::AccessDenied(_))
            | Err(ModuleError::NotFound(_))
            | Err(ModuleError::PathRefused(_))
                if !dir.is_empty() =>
            {
                continue;
            }
            Err(error) => return Err(error),
        };
        for entry in entries {
            if cancel.is_cancelled() {
                return Err(ModuleError::Cancelled);
            }
            match entry.kind {
                FsEntryKind::Directory => pending_dirs.push(entry.relative_path),
                FsEntryKind::File => {
                    scanned_files += 1;
                    scanned_bytes += entry.size_bytes;
                    if entry.size_bytes > 0 {
                        by_size
                            .entry(entry.size_bytes)
                            .or_default()
                            .push(entry.relative_path);
                    }
                }
            }
        }
        if scanned_files >= next_discover_report {
            next_discover_report = scanned_files + DISCOVER_REPORT_EVERY_FILES;
            progress.report(ProgressUpdate {
                stage: "discover".to_string(),
                fraction: 0.0,
                processed_bytes: scanned_bytes,
                total_bytes: 0,
                message: format!("{scanned_files} fichiers repérés"),
            });
        }
    }

    let mut candidates: Vec<(u64, String)> = Vec::new();
    let mut candidate_groups: u64 = 0;
    for (size, mut paths) in by_size {
        if paths.len() >= 2 {
            paths.sort();
            candidate_groups += 1;
            for path in paths {
                candidates.push((size, path));
            }
        }
    }
    candidates.sort();
    let total_hash_bytes: u64 = candidates.iter().map(|(size, _)| *size).sum();
    let processed_bytes = Arc::new(AtomicU64::new(0));

    progress.report(ProgressUpdate {
        stage: "hash".to_string(),
        fraction: if total_hash_bytes == 0 { 1.0 } else { 0.0 },
        processed_bytes: 0,
        total_bytes: total_hash_bytes,
        message: format!(
            "Hachage BLAKE3 de {} fichiers candidats ({} groupes de même taille)",
            candidates.len(),
            candidate_groups
        ),
    });

    let (sender, receiver) = mpsc::channel::<FileHashResult>();
    let mut next_index = 0usize;
    let mut in_flight = 0usize;
    let mut results: Vec<FileHashResult> = Vec::with_capacity(candidates.len());
    let mut cancelled = false;

    while next_index < candidates.len() || in_flight > 0 {
        while !cancelled && in_flight < worker_slots && next_index < candidates.len() {
            if cancel.is_cancelled() {
                cancelled = true;
                break;
            }
            let (size, path) = candidates[next_index].clone();
            next_index += 1;
            let job_fs = fs.clone();
            let job_cancel = cancel.clone();
            let job_progress = progress.clone();
            let job_processed = processed_bytes.clone();
            let job_sender = sender.clone();
            task.submit(Box::new(move || {
                let outcome = hash_file(
                    &*job_fs,
                    &path,
                    total_hash_bytes,
                    &job_cancel,
                    &job_progress,
                    &job_processed,
                );
                let _ = job_sender.send(FileHashResult {
                    relative_path: path,
                    size_bytes: size,
                    outcome,
                });
            }))?;
            in_flight += 1;
        }
        if in_flight == 0 {
            break;
        }
        let received = receiver
            .recv()
            .map_err(|_| ModuleError::Internal("canal de hachage fermé".to_string()))?;
        in_flight -= 1;
        results.push(received);
        if cancel.is_cancelled() {
            cancelled = true;
        }
    }
    drop(sender);

    if cancelled {
        return Err(ModuleError::Cancelled);
    }

    let mut hashed_files: u64 = 0;
    let mut skipped_files: u64 = 0;
    let mut by_hash: BTreeMap<(u64, String), Vec<String>> = BTreeMap::new();
    for result in results {
        match result.outcome {
            HashOutcome::Hash(hash) => {
                hashed_files += 1;
                by_hash
                    .entry((result.size_bytes, hash))
                    .or_default()
                    .push(result.relative_path);
            }
            HashOutcome::Skipped => skipped_files += 1,
            HashOutcome::Cancelled => return Err(ModuleError::Cancelled),
        }
    }

    let mut groups: Vec<DuplicateGroup> = Vec::new();
    for ((size_bytes, hash), mut files) in by_hash {
        if files.len() >= 2 {
            files.sort();
            let reclaimable_bytes = size_bytes * (files.len() as u64 - 1);
            groups.push(DuplicateGroup {
                size_bytes,
                hash,
                reclaimable_bytes,
                files,
            });
        }
    }
    groups.sort_by(|a, b| {
        b.reclaimable_bytes
            .cmp(&a.reclaimable_bytes)
            .then_with(|| b.size_bytes.cmp(&a.size_bytes))
            .then_with(|| a.files[0].cmp(&b.files[0]))
    });

    let duplicate_files: u64 = groups.iter().map(|group| group.files.len() as u64).sum();
    let reclaimable_bytes: u64 = groups.iter().map(|group| group.reclaimable_bytes).sum();
    let preview = DuplicatesPreview {
        module: MODULE_ID.to_string(),
        kind: "duplicates-preview".to_string(),
        scanned_files,
        scanned_bytes,
        candidate_groups,
        hashed_files,
        skipped_files,
        duplicate_groups: groups.len() as u64,
        duplicate_files,
        reclaimable_bytes,
        groups,
    };
    let summary = build_summary(&preview);

    progress.report(ProgressUpdate {
        stage: "done".to_string(),
        fraction: 1.0,
        processed_bytes: total_hash_bytes,
        total_bytes: total_hash_bytes,
        message: "Aperçu des doublons prêt".to_string(),
    });

    let data = serde_json::to_value(&preview)
        .map_err(|error| ModuleError::Internal(format!("sérialisation de l'aperçu : {error}")))?;
    Ok(ModuleResponse::Preview(PreviewPlan { summary, data }))
}

fn hash_file(
    fs: &dyn FsCapability,
    relative_path: &str,
    total_bytes: u64,
    cancel: &CancelHandle,
    progress: &ProgressHandle,
    processed_bytes: &AtomicU64,
) -> HashOutcome {
    if cancel.is_cancelled() {
        return HashOutcome::Cancelled;
    }
    let mut reader = match fs.open_read(relative_path) {
        Ok(reader) => reader,
        Err(ModuleError::AccessDenied(_)) | Err(ModuleError::NotFound(_)) => {
            return HashOutcome::Skipped;
        }
        Err(ModuleError::Cancelled) => return HashOutcome::Cancelled,
        Err(_) => {
            return HashOutcome::Skipped;
        }
    };
    let mut hasher = blake3::Hasher::new();
    let mut buffer = vec![0u8; HASH_CHUNK_BYTES];
    loop {
        if cancel.is_cancelled() {
            return HashOutcome::Cancelled;
        }
        match reader.read(&mut buffer) {
            Ok(0) => break,
            Ok(read) => {
                hasher.update(&buffer[..read]);
                let processed = processed_bytes.fetch_add(read as u64, Ordering::Relaxed)
                    + read as u64;
                let fraction = if total_bytes == 0 {
                    1.0
                } else {
                    (processed as f32 / total_bytes as f32).clamp(0.0, 1.0)
                };
                progress.report(ProgressUpdate {
                    stage: "hash".to_string(),
                    fraction,
                    processed_bytes: processed,
                    total_bytes,
                    message: format!("Hachage BLAKE3 ({processed}/{total_bytes} octets)"),
                });
            }
            Err(_) => return HashOutcome::Skipped,
        }
    }
    HashOutcome::Hash(hasher.finalize().to_hex().to_string())
}

fn build_summary(preview: &DuplicatesPreview) -> String {
    if preview.duplicate_groups == 0 {
        format!(
            "Aucun doublon détecté ({} fichiers analysés).",
            preview.scanned_files
        )
    } else {
        format!(
            "{} groupe(s) de doublons, {} fichiers concernés, {} octets récupérables ({} fichiers analysés).",
            preview.duplicate_groups,
            preview.duplicate_files,
            preview.reclaimable_bytes,
            preview.scanned_files
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;
    use std::io::Cursor;
    use std::sync::Mutex;

    use module_api::{FsEntry, ModuleJob, TaskContext};

    struct FakeFs {
        files: BTreeMap<String, Vec<u8>>,
        denied: BTreeSet<String>,
        opens: AtomicU64,
        cancel_after_opens: Option<(u64, CancelHandle)>,
    }


    impl FakeFs {
        fn new(files: &[(&str, &[u8])]) -> Self {
            Self {
                files: files
                    .iter()
                    .map(|(path, bytes)| (path.to_string(), bytes.to_vec()))
                    .collect(),
                denied: BTreeSet::new(),
                opens: AtomicU64::new(0),
                cancel_after_opens: None,
            }
        }

        fn deny(&mut self, path: &str) {
            self.denied.insert(path.to_string());
        }

        fn cancel_after(&mut self, opens: u64, handle: CancelHandle) {
            self.cancel_after_opens = Some((opens, handle));
        }
    }

    impl FsCapability for FakeFs {
        fn list_directory(&self, relative_path: &str) -> Result<Vec<FsEntry>, ModuleError> {
            let prefix = if relative_path.is_empty() {
                String::new()
            } else {
                format!("{}/", relative_path.trim_end_matches('/'))
            };
            let mut entries = BTreeMap::new();
            for (path, bytes) in &self.files {
                let Some(rest) = path.strip_prefix(&prefix) else {
                    continue;
                };
                if rest.is_empty() {
                    continue;
                }
                let mut parts = rest.splitn(2, '/');
                let name = parts.next().unwrap_or_default().to_string();
                let child_rel = format!("{prefix}{name}");
                if let Some(tail) = parts.next() {
                    let _ = tail;
                    entries.entry(child_rel.clone()).or_insert(FsEntry {
                        relative_path: child_rel,
                        name,
                        kind: FsEntryKind::Directory,
                        size_bytes: 0,
                    });
                } else {
                    entries.insert(
                        child_rel.clone(),
                        FsEntry {
                            relative_path: child_rel,
                            name,
                            kind: FsEntryKind::File,
                            size_bytes: bytes.len() as u64,
                        },
                    );
                }
            }
            if entries.is_empty() && !relative_path.is_empty() {
                let known_dir = self
                    .files
                    .keys()
                    .any(|path| path.starts_with(&prefix));
                if !known_dir {
                    return Err(ModuleError::NotFound(relative_path.to_string()));
                }
            }
            Ok(entries.into_values().collect())
        }

        fn open_read(&self, relative_path: &str) -> Result<Box<dyn Read + Send>, ModuleError> {
            if self.denied.contains(relative_path) {
                return Err(ModuleError::AccessDenied(relative_path.to_string()));
            }
            let opened = self.opens.fetch_add(1, Ordering::SeqCst) + 1;
            if let Some((threshold, handle)) = &self.cancel_after_opens {
                if opened >= *threshold {
                    handle.cancel();
                }
            }
            let bytes = self
                .files
                .get(relative_path)
                .ok_or_else(|| ModuleError::NotFound(relative_path.to_string()))?;
            Ok(Box::new(Cursor::new(bytes.clone())))
        }
    }

    struct FakeTaskContext {
        cancel: CancelHandle,
        progress: ProgressHandle,
        slots: usize,
    }

    impl FakeTaskContext {
        fn new(cancel: CancelHandle, slots: usize) -> (Arc<Self>, Arc<Mutex<Vec<ProgressUpdate>>>) {
            let reports = Arc::new(Mutex::new(Vec::new()));
            let sink = reports.clone();
            let progress = ProgressHandle::new(move |update| {
                sink.lock().unwrap().push(update);
            });
            (
                Arc::new(Self {
                    cancel,
                    progress,
                    slots,
                }),
                reports,
            )
        }
    }

    impl TaskContext for FakeTaskContext {
        fn cancel_handle(&self) -> CancelHandle {
            self.cancel.clone()
        }

        fn progress_handle(&self) -> ProgressHandle {
            self.progress.clone()
        }

        fn worker_slots(&self) -> usize {
            self.slots
        }

        fn submit(&self, job: ModuleJob) -> Result<(), ModuleError> {
            if self.cancel.is_cancelled() {
                return Err(ModuleError::Cancelled);
            }
            job();
            Ok(())
        }
    }

    fn preview_request() -> ModuleRequest {
        ModuleRequest {
            action_id: ACTION_FIND_DUPLICATES.to_string(),
            params: serde_json::Value::Null,
            mode: ActionMode::Preview,
            plan_ref: None,
        }
    }

    fn module() -> DiskSpaceModule {
        DiskSpaceModule::new().unwrap()
    }

    fn run(
        fs: Arc<FakeFs>,
        cancel: CancelHandle,
        slots: usize,
    ) -> (Result<ModuleResponse, ModuleError>, Arc<Mutex<Vec<ProgressUpdate>>>) {
        let (task, reports) = FakeTaskContext::new(cancel, slots);
        let ctx = ModuleContext::new(Some(fs), task);
        let outcome = module().execute(preview_request(), &ctx);
        (outcome, reports)
    }

    #[test]
    fn detects_duplicates_grouped_by_content() {
        let fs = Arc::new(FakeFs::new(&[
            ("a/one.txt", b"hello"),
            ("b/two.txt", b"hello"),
            ("c/three.txt", b"world"),
            ("d/four.txt", b"hellO"),
            ("e/empty1.txt", b""),
            ("f/empty2.txt", b""),
        ]));
        let (outcome, reports) = run(fs, CancelHandle::new(), 2);
        let ModuleResponse::Preview(preview) = outcome.unwrap() else {
            panic!("aperçu attendu");
        };
        assert!(preview.summary.contains("1 groupe"), "{}", preview.summary);
        let data: DuplicatesPreview = serde_json::from_value(preview.data).unwrap();
        assert_eq!(data.scanned_files, 6);
        assert_eq!(data.hashed_files, 4);
        assert_eq!(data.skipped_files, 0);
        assert_eq!(data.duplicate_groups, 1);
        assert_eq!(data.duplicate_files, 2);
        assert_eq!(data.reclaimable_bytes, 5);
        assert_eq!(data.groups.len(), 1);
        assert_eq!(data.groups[0].files, vec!["a/one.txt", "b/two.txt"]);
        assert_eq!(
            data.groups[0].hash,
            blake3::hash(b"hello").to_hex().to_string()
        );
        let stages: Vec<String> = reports
            .lock()
            .unwrap()
            .iter()
            .map(|update| update.stage.clone())
            .collect();
        assert!(stages.contains(&"discover".to_string()));
        assert!(stages.contains(&"hash".to_string()));
        assert_eq!(stages.last().map(String::as_str), Some("done"));
    }

    #[test]
    fn reports_no_duplicates_for_distinct_content() {
        let fs = Arc::new(FakeFs::new(&[
            ("a.txt", b"alpha"),
            ("b.txt", b"bravo"),
            ("sub/c.txt", b"charlie"),
        ]));
        let (outcome, _) = run(fs, CancelHandle::new(), 1);
        let ModuleResponse::Preview(preview) = outcome.unwrap() else {
            panic!("aperçu attendu");
        };
        let data: DuplicatesPreview = serde_json::from_value(preview.data).unwrap();
        assert_eq!(data.scanned_files, 3);
        assert_eq!(data.duplicate_groups, 0);
        assert!(data.groups.is_empty());
        assert!(preview.summary.contains("Aucun doublon"));
    }

    #[test]
    fn skips_unreadable_candidates() {
        let mut fake = FakeFs::new(&[
            ("a.txt", b"same"),
            ("b.txt", b"same"),
            ("c.txt", b"same"),
        ]);
        fake.deny("b.txt");
        let fs = Arc::new(fake);
        let (outcome, _) = run(fs, CancelHandle::new(), 2);
        let ModuleResponse::Preview(preview) = outcome.unwrap() else {
            panic!("aperçu attendu");
        };
        let data: DuplicatesPreview = serde_json::from_value(preview.data).unwrap();
        assert_eq!(data.skipped_files, 1);
        assert_eq!(data.duplicate_groups, 1);
        assert_eq!(data.groups[0].files, vec!["a.txt", "c.txt"]);
    }

    #[test]
    fn stops_when_cancelled_before_start() {
        let fs = Arc::new(FakeFs::new(&[("a.txt", b"same"), ("b.txt", b"same")]));
        let cancel = CancelHandle::new();
        cancel.cancel();
        let (outcome, _) = run(fs, cancel, 2);
        assert!(matches!(outcome, Err(ModuleError::Cancelled)));
    }

    #[test]
    fn stops_when_cancelled_during_hashing() {
        let cancel = CancelHandle::new();
        let mut fake = FakeFs::new(&[
            ("a.txt", b"same"),
            ("b.txt", b"same"),
            ("c.txt", b"same"),
            ("d.txt", b"same"),
        ]);
        fake.cancel_after(2, cancel.clone());
        let (outcome, _) = run(Arc::new(fake), cancel, 1);
        assert!(matches!(outcome, Err(ModuleError::Cancelled)));
    }

    #[test]
    fn rejects_unknown_action_and_execute_mode() {
        let fs = Arc::new(FakeFs::new(&[("a.txt", b"x")]));
        let cancel = CancelHandle::new();
        let (task, _) = FakeTaskContext::new(cancel.clone(), 1);
        let task: Arc<dyn TaskContext> = task;
        let ctx = ModuleContext::new(Some(fs.clone()), task.clone());
        let mut request = preview_request();
        request.action_id = "unknown".to_string();
        assert!(matches!(
            module().execute(request, &ctx),
            Err(ModuleError::UnsupportedAction(_))
        ));
        let mut request = preview_request();
        request.mode = ActionMode::Execute;
        assert!(matches!(
            module().execute(request, &ctx),
            Err(ModuleError::ModeNotAllowed(_))
        ));
    }

    #[test]
    fn refuses_when_fs_capability_is_missing() {
        let cancel = CancelHandle::new();
        let (task, _) = FakeTaskContext::new(cancel, 1);
        let task: Arc<dyn TaskContext> = task;
        let ctx = ModuleContext::new(None, task);
        assert!(matches!(
            module().execute(preview_request(), &ctx),
            Err(ModuleError::CapabilityNotGranted(_))
        ));
    }
}
