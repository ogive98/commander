import 'package:commander/src/bridge/commander_bridge.dart';
import 'package:commander/src/models/models.dart';

const sampleDiskSpaceModule = ModuleInfo(
  id: 'disk-space',
  nameKey: 'module.disk_space.name',
  version: '0.1.0',
  apiVersion: 1,
  permissions: ['fs-read'],
  cost: 'free',
  route: '/modules/disk-space',
  icon: 'folder_duplicates',
  actions: [
    ModuleActionInfo(
      id: 'find_duplicates',
      labelKey: 'module.disk_space.action.find_duplicates.label',
      descriptionKey: 'module.disk_space.action.find_duplicates.description',
      mode: 'preview',
    ),
  ],
);

class FakeCommanderBridge implements CommanderBridge {
  FakeCommanderBridge({List<ModuleInfo>? modules})
    : modules = modules ?? [sampleDiskSpaceModule];

  List<ModuleInfo> modules;
  String dataDir = r'C:\fake\data';
  String? nextFolder;
  Object? pickError;
  Object? startError;
  Object? cancelError;
  Object? pollError;
  String? lastPickTitle;
  StartTaskInfo? lastStart;
  final List<String> cancelledTaskIds = [];
  final List<TaskEventInfo> events = [];
  int _taskCounter = 0;

  @override
  Future<String> defaultDataDir() async => dataDir;

  @override
  Future<List<ModuleInfo>> bootstrap(String dataDir) async {
    this.dataDir = dataDir;
    return modules;
  }

  @override
  Future<List<ModuleInfo>> listModules() async => modules;

  @override
  Future<String?> pickFolder({String? title}) async {
    lastPickTitle = title;
    if (pickError != null) throw pickError!;
    return nextFolder;
  }

  @override
  Future<StartTaskInfo> startAction({
    required String moduleId,
    required String actionId,
    required String scopePath,
  }) async {
    if (startError != null) throw startError!;
    _taskCounter += 1;
    final info = StartTaskInfo(
      taskId: 'task-$_taskCounter',
      moduleId: moduleId,
      actionId: actionId,
      mode: 'preview',
      scopeRoot: scopePath,
    );
    lastStart = info;
    return info;
  }

  @override
  Future<void> cancelTask(String taskId) async {
    cancelledTaskIds.add(taskId);
    if (cancelError != null) throw cancelError!;
  }

  @override
  Future<List<TaskEventInfo>> taskEvents({int afterSeq = 0}) async {
    if (pollError != null) throw pollError!;
    return events
        .where((event) => event.seq > afterSeq)
        .toList(growable: false);
  }

  @override
  Future<List<AuditEventInfo>> recentAudit({int limit = 20}) async =>
      const [];

  @override
  Future<UpdateStatusInfo> updateCheck() async => const UpdateStatusInfo(
    status: 'not_implemented',
    message: 'Update check: not implemented in the prototype.',
  );
}
