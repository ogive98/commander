import 'dart:async';

import 'package:flutter_riverpod/flutter_riverpod.dart';

import '../../models/duplicates_preview.dart';
import '../../models/models.dart';
import '../../providers.dart';

enum DuplicatesStatus { idle, running, cancelling, completed, cancelled, failed }

const _unset = Object();

class DuplicatesState {
  const DuplicatesState({
    this.folderPath,
    this.picking = false,
    this.pickError,
    this.status = DuplicatesStatus.idle,
    this.taskId,
    this.stage,
    this.fraction,
    this.processedBytes = 0,
    this.totalBytes = 0,
    this.planRef,
    this.summary,
    this.preview,
    this.cancelRequested = false,
    this.errorMessage,
  });

  final String? folderPath;
  final bool picking;
  final String? pickError;
  final DuplicatesStatus status;
  final String? taskId;
  final String? stage;
  final double? fraction;
  final int processedBytes;
  final int totalBytes;
  final String? planRef;
  final String? summary;
  final DuplicatesPreviewView? preview;
  final bool cancelRequested;
  final String? errorMessage;

  bool get isBusy =>
      status == DuplicatesStatus.running ||
      status == DuplicatesStatus.cancelling;

  DuplicatesState copyWith({
    Object? folderPath = _unset,
    bool? picking,
    Object? pickError = _unset,
    DuplicatesStatus? status,
    Object? taskId = _unset,
    Object? stage = _unset,
    Object? fraction = _unset,
    int? processedBytes,
    int? totalBytes,
    Object? planRef = _unset,
    Object? summary = _unset,
    Object? preview = _unset,
    bool? cancelRequested,
    Object? errorMessage = _unset,
  }) {
    return DuplicatesState(
      folderPath: identical(folderPath, _unset)
          ? this.folderPath
          : folderPath as String?,
      picking: picking ?? this.picking,
      pickError: identical(pickError, _unset)
          ? this.pickError
          : pickError as String?,
      status: status ?? this.status,
      taskId: identical(taskId, _unset) ? this.taskId : taskId as String?,
      stage: identical(stage, _unset) ? this.stage : stage as String?,
      fraction: identical(fraction, _unset)
          ? this.fraction
          : fraction as double?,
      processedBytes: processedBytes ?? this.processedBytes,
      totalBytes: totalBytes ?? this.totalBytes,
      planRef: identical(planRef, _unset) ? this.planRef : planRef as String?,
      summary: identical(summary, _unset) ? this.summary : summary as String?,
      preview: identical(preview, _unset)
          ? this.preview
          : preview as DuplicatesPreviewView?,
      cancelRequested: cancelRequested ?? this.cancelRequested,
      errorMessage: identical(errorMessage, _unset)
          ? this.errorMessage
          : errorMessage as String?,
    );
  }
}

class DuplicatesController extends Notifier<DuplicatesState> {
  static const _moduleId = 'disk-space';
  static const _actionId = 'find_duplicates';
  static const _pollInterval = Duration(milliseconds: 100);

  Timer? _timer;
  int _lastSeq = 0;
  String? _activeTaskId;
  bool _disposed = false;

  @override
  DuplicatesState build() {
    ref.onDispose(() {
      _disposed = true;
      _timer?.cancel();
      _timer = null;
    });
    return const DuplicatesState();
  }

  Future<void> chooseFolder({required String dialogTitle}) async {
    if (state.isBusy || state.picking) return;
    state = state.copyWith(picking: true, pickError: null);
    try {
      final path = await ref
          .read(bridgeProvider)
          .pickFolder(title: dialogTitle);
      if (_disposed) return;
      if (path == null || path.isEmpty) {
        state = state.copyWith(picking: false);
        return;
      }
      _stopPolling();
      _activeTaskId = null;
      _lastSeq = 0;
      state = DuplicatesState(folderPath: path);
    } on Object catch (error) {
      if (_disposed) return;
      state = state.copyWith(picking: false, pickError: '$error');
    }
  }

  Future<void> startScan() async {
    final folder = state.folderPath;
    if (folder == null || folder.isEmpty) return;
    if (state.isBusy || state.picking) return;
    _stopPolling();
    _activeTaskId = null;
    _lastSeq = 0;
    state = DuplicatesState(
      folderPath: folder,
      status: DuplicatesStatus.running,
    );
    try {
      final task = await ref
          .read(bridgeProvider)
          .startAction(
            moduleId: _moduleId,
            actionId: _actionId,
            scopePath: folder,
          );
      if (_disposed) return;
      _activeTaskId = task.taskId;
      state = state.copyWith(taskId: task.taskId);
      await _poll();
      if (_disposed) return;
      if (state.isBusy) _schedulePoll();
    } on Object catch (error) {
      if (_disposed) return;
      state = state.copyWith(
        status: DuplicatesStatus.failed,
        errorMessage: '$error',
      );
    }
  }

  Future<void> cancelScan() async {
    final taskId = state.taskId;
    if (taskId == null || state.status != DuplicatesStatus.running) return;
    state = state.copyWith(
      status: DuplicatesStatus.cancelling,
      cancelRequested: true,
      errorMessage: null,
    );
    try {
      await ref.read(bridgeProvider).cancelTask(taskId);
    } on Object catch (error) {
      if (_disposed) return;
      state = state.copyWith(
        status: DuplicatesStatus.running,
        cancelRequested: false,
        errorMessage: '$error',
      );
    }
  }

  void reset() {
    final folder = state.folderPath;
    if (state.isBusy) return;
    _stopPolling();
    _activeTaskId = null;
    _lastSeq = 0;
    state = DuplicatesState(folderPath: folder);
  }

  void _stopPolling() {
    _timer?.cancel();
    _timer = null;
  }

  void _schedulePoll() {
    _timer?.cancel();
    _timer = Timer(_pollInterval, () async {
      if (_disposed || _activeTaskId == null) return;
      try {
        await _poll();
      } on Object catch (error) {
        if (_disposed) return;
        _activeTaskId = null;
        state = state.copyWith(
          status: DuplicatesStatus.failed,
          errorMessage: '$error',
        );
        return;
      }
      if (_disposed) return;
      if (state.isBusy) _schedulePoll();
    });
  }

  Future<void> _poll() async {
    final taskId = _activeTaskId;
    if (taskId == null) return;
    final events = await ref
        .read(bridgeProvider)
        .taskEvents(afterSeq: _lastSeq);
    if (_disposed) return;
    for (final event in events) {
      if (event.taskId != taskId) continue;
      if (event.seq > _lastSeq) _lastSeq = event.seq;
      _applyEvent(event);
    }
  }

  void _applyEvent(TaskEventInfo event) {
    switch (event.kind) {
      case 'progress':
        state = state.copyWith(
          stage: event.stage,
          fraction: event.fraction,
          processedBytes: event.processedBytes,
          totalBytes: event.totalBytes,
        );
        break;
      case 'completed':
        state = state.copyWith(
          status: DuplicatesStatus.completed,
          stage: event.stage ?? 'done',
          fraction: 1.0,
          planRef: event.planRef,
          summary: event.summary,
          preview: DuplicatesPreviewView.tryParse(event.dataJson),
          cancelRequested: false,
          errorMessage: null,
        );
        _activeTaskId = null;
        _stopPolling();
        break;
      case 'cancelled':
        state = state.copyWith(
          status: DuplicatesStatus.cancelled,
          cancelRequested: false,
          summary: event.summary,
          errorMessage: null,
        );
        _activeTaskId = null;
        _stopPolling();
        break;
      case 'failed':
        state = state.copyWith(
          status: DuplicatesStatus.failed,
          cancelRequested: false,
          errorMessage:
              event.error ??
              event.message ??
              event.summary ??
              'unknown error',
        );
        _activeTaskId = null;
        _stopPolling();
        break;
      default:
        break;
    }
  }
}

final duplicatesControllerProvider =
    NotifierProvider<DuplicatesController, DuplicatesState>(
      DuplicatesController.new,
    );
