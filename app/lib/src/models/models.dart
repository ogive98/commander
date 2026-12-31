class ModuleActionInfo {
  const ModuleActionInfo({
    required this.id,
    required this.labelKey,
    required this.descriptionKey,
    required this.mode,
  });

  final String id;
  final String labelKey;
  final String descriptionKey;
  final String mode;
}

class ModuleInfo {
  const ModuleInfo({
    required this.id,
    required this.nameKey,
    required this.version,
    required this.apiVersion,
    required this.permissions,
    required this.cost,
    required this.route,
    required this.icon,
    required this.actions,
  });

  final String id;
  final String nameKey;
  final String version;
  final int apiVersion;
  final List<String> permissions;
  final String cost;
  final String route;
  final String icon;
  final List<ModuleActionInfo> actions;
}

class StartTaskInfo {
  const StartTaskInfo({
    required this.taskId,
    required this.moduleId,
    required this.actionId,
    required this.mode,
    required this.scopeRoot,
  });

  final String taskId;
  final String moduleId;
  final String actionId;
  final String mode;
  final String scopeRoot;
}

class TaskEventInfo {
  const TaskEventInfo({
    required this.seq,
    required this.taskId,
    required this.kind,
    required this.at,
    this.stage,
    this.fraction,
    this.processedBytes,
    this.totalBytes,
    this.message,
    this.planRef,
    this.summary,
    this.dataJson,
    this.error,
  });

  final int seq;
  final String taskId;
  final String kind;
  final int at;
  final String? stage;
  final double? fraction;
  final int? processedBytes;
  final int? totalBytes;
  final String? message;
  final String? planRef;
  final String? summary;
  final String? dataJson;
  final String? error;

  bool get isTerminal => kind != 'progress';
}

class AuditEventInfo {
  const AuditEventInfo({
    required this.id,
    required this.eventType,
    required this.at,
    required this.outcome,
    this.moduleId,
    this.actionId,
    this.taskId,
    this.planRef,
  });

  final int id;
  final String eventType;
  final int at;
  final String outcome;
  final String? moduleId;
  final String? actionId;
  final String? taskId;
  final String? planRef;
}

class UpdateStatusInfo {
  const UpdateStatusInfo({required this.status, required this.message});

  final String status;
  final String message;
}
