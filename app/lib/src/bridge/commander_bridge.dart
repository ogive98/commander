import '../models/models.dart';

abstract class CommanderBridge {
  Future<String> defaultDataDir();

  Future<List<ModuleInfo>> bootstrap(String dataDir);

  Future<List<ModuleInfo>> listModules();

  Future<String?> pickFolder({String? title});

  Future<StartTaskInfo> startAction({
    required String moduleId,
    required String actionId,
    required String scopePath,
  });

  Future<void> cancelTask(String taskId);

  Future<List<TaskEventInfo>> taskEvents({int afterSeq = 0});

  Future<List<AuditEventInfo>> recentAudit({int limit = 20});

  Future<UpdateStatusInfo> updateCheck();
}
