import '../../generated/rust/api.dart' as gen;
import '../models/models.dart';
import 'commander_bridge.dart';

class RustCommanderBridge implements CommanderBridge {
  @override
  Future<String> defaultDataDir() => gen.defaultDataDir();

  @override
  Future<List<ModuleInfo>> bootstrap(String dataDir) async {
    final modules = await gen.bootstrap(dataDir: dataDir);
    return modules.map(_mapModule).toList(growable: false);
  }

  @override
  Future<List<ModuleInfo>> listModules() async {
    final modules = await gen.listModules();
    return modules.map(_mapModule).toList(growable: false);
  }

  @override
  Future<String?> pickFolder({String? title}) => gen.pickFolder(title: title);

  @override
  Future<StartTaskInfo> startAction({
    required String moduleId,
    required String actionId,
    required String scopePath,
  }) async {
    final info = await gen.startAction(
      moduleId: moduleId,
      actionId: actionId,
      scopePath: scopePath,
      paramsJson: null,
    );
    return StartTaskInfo(
      taskId: info.taskId,
      moduleId: info.moduleId,
      actionId: info.actionId,
      mode: info.mode,
      scopeRoot: info.scopeRoot,
    );
  }

  @override
  Future<void> cancelTask(String taskId) => gen.cancelTask(taskId: taskId);

  @override
  Future<List<TaskEventInfo>> taskEvents({int afterSeq = 0}) async {
    final events = await gen.taskEvents(afterSeq: afterSeq);
    return events.map(_mapEvent).toList(growable: false);
  }

  @override
  Future<List<AuditEventInfo>> recentAudit({int limit = 20}) async {
    final events = await gen.recentAudit(limit: limit);
    return events
        .map(
          (e) => AuditEventInfo(
            id: e.id,
            eventType: e.eventType,
            moduleId: e.moduleId,
            actionId: e.actionId,
            taskId: e.taskId,
            at: e.at,
            planRef: e.planRef,
            outcome: e.outcome,
          ),
        )
        .toList(growable: false);
  }

  @override
  Future<UpdateStatusInfo> updateCheck() async {
    final status = await gen.updateCheck();
    return UpdateStatusInfo(status: status.status, message: status.message);
  }

  ModuleInfo _mapModule(gen.ModuleDto module) {
    return ModuleInfo(
      id: module.id,
      nameKey: module.nameKey,
      version: module.version,
      apiVersion: module.apiVersion,
      permissions: List<String>.unmodifiable(module.permissions),
      cost: module.cost,
      route: module.route,
      icon: module.icon,
      actions: module.actions
          .map(
            (action) => ModuleActionInfo(
              id: action.id,
              labelKey: action.labelKey,
              descriptionKey: action.descriptionKey,
              mode: action.mode,
            ),
          )
          .toList(growable: false),
    );
  }

  TaskEventInfo _mapEvent(gen.TaskEventDto event) {
    return TaskEventInfo(
      seq: event.seq,
      taskId: event.taskId,
      kind: event.kind,
      at: event.at,
      stage: event.stage,
      fraction: event.fraction,
      processedBytes: event.processedBytes,
      totalBytes: event.totalBytes,
      message: event.message,
      planRef: event.planRef,
      summary: event.summary,
      dataJson: event.dataJson,
      error: event.error,
    );
  }
}
