import 'dart:convert';

import 'package:commander/src/app.dart';
import 'package:commander/src/models/models.dart';
import 'package:commander/src/providers.dart';
import 'package:material_ui/material_ui.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_test/flutter_test.dart';

import 'support/fake_bridge.dart';

Widget buildApp(FakeCommanderBridge bridge) {
  return ProviderScope(
    overrides: [
      bridgeProvider.overrideWithValue(bridge),
      modulesProvider.overrideWithValue(bridge.modules),
    ],
    child: const CommanderApp(),
  );
}

void useLargeViewport(WidgetTester tester) {
  tester.view.physicalSize = const Size(1200, 2000);
  tester.view.devicePixelRatio = 1.0;
  addTearDown(tester.view.reset);
}

Future<void> openDuplicatesPage(
  WidgetTester tester,
  FakeCommanderBridge bridge,
) async {
  await tester.pumpWidget(buildApp(bridge));
  await tester.pumpAndSettle();
  await tester.tap(find.text('Open'));
  await tester.pumpAndSettle();
}

void main() {
  testWidgets('lists generated module and navigates to duplicates screen', (
    tester,
  ) async {
    useLargeViewport(tester);
    final bridge = FakeCommanderBridge();
    await tester.pumpWidget(buildApp(bridge));
    await tester.pumpAndSettle();

    expect(find.text('Commander'), findsOneWidget);
    expect(find.text('Disk space'), findsOneWidget);
    expect(find.text('Version 0.1.0'), findsOneWidget);
    expect(find.text('Free'), findsOneWidget);
    expect(find.text('Read-only access to the chosen folder'), findsOneWidget);
    expect(
      find.text('Not implemented in the prototype (no network call is made).'),
      findsOneWidget,
    );

    await tester.tap(find.text('Open'));
    await tester.pumpAndSettle();
    expect(find.text('Find duplicates'), findsOneWidget);
    expect(
      find.text('Preview only: files are read, never deleted or modified.'),
      findsOneWidget,
    );
    expect(find.text('Choose a folder'), findsOneWidget);

    await tester.tap(find.byTooltip('Back to modules'));
    await tester.pumpAndSettle();
    expect(find.text('Commander'), findsOneWidget);
  });

  testWidgets('chooses a folder, shows progress and cancels scan', (
    tester,
  ) async {
    useLargeViewport(tester);
    final bridge = FakeCommanderBridge()..nextFolder = r'C:\data\scan';
    await openDuplicatesPage(tester, bridge);

    await tester.tap(find.text('Choose a folder'));
    await tester.pumpAndSettle();
    expect(bridge.lastPickTitle, 'Choose the folder to scan');
    expect(find.text(r'C:\data\scan'), findsOneWidget);
    expect(find.text('Change'), findsOneWidget);

    await tester.tap(find.text('Scan'));
    await tester.pump();
    await tester.pump();
    expect(bridge.lastStart?.moduleId, 'disk-space');
    expect(bridge.lastStart?.actionId, 'find_duplicates');
    expect(bridge.lastStart?.scopeRoot, r'C:\data\scan');
    expect(find.text('Scanning…'), findsOneWidget);

    bridge.events.add(
      const TaskEventInfo(
        seq: 1,
        taskId: 'task-1',
        kind: 'progress',
        at: 1,
        stage: 'hash',
        fraction: 0.5,
        processedBytes: 512,
        totalBytes: 1024,
        message: '',
      ),
    );
    await tester.pump(const Duration(milliseconds: 150));
    await tester.pump();
    expect(find.text('Hashing with BLAKE3'), findsOneWidget);
    expect(find.text('512 B / 1.0 KB'), findsOneWidget);
    final indicator = tester.widget<LinearProgressIndicator>(
      find.byType(LinearProgressIndicator),
    );
    expect(indicator.value, closeTo(0.5, 0.001));

    await tester.tap(find.text('Cancel'));
    await tester.pump();
    expect(bridge.cancelledTaskIds, ['task-1']);
    expect(find.text('Cancellation requested…'), findsOneWidget);

    bridge.events.add(
      const TaskEventInfo(
        seq: 2,
        taskId: 'task-1',
        kind: 'cancelled',
        at: 2,
        summary: 'Analyse annulée. Aucun fichier n’a été modifié.',
      ),
    );
    await tester.pump(const Duration(milliseconds: 150));
    await tester.pump();
    expect(find.text('Scan cancelled. No file was modified.'), findsOneWidget);
    expect(find.text('New scan'), findsOneWidget);

    await tester.tap(find.text('New scan'));
    await tester.pump();
    expect(find.text(r'C:\data\scan'), findsOneWidget);
    expect(tester.widget<FilledButton>(
      find.ancestor(
        of: find.text('Scan'),
        matching: find.byType(FilledButton),
      ),
    ).onPressed, isNotNull);
  });

  testWidgets('shows duplicate groups after completed scan', (tester) async {
    useLargeViewport(tester);
    final bridge = FakeCommanderBridge()..nextFolder = r'C:\data\scan';
    await openDuplicatesPage(tester, bridge);
    await tester.tap(find.text('Choose a folder'));
    await tester.pumpAndSettle();
    await tester.tap(find.text('Scan'));
    await tester.pump();
    await tester.pump();

    final data = jsonEncode({
      'module': 'disk-space',
      'kind': 'duplicates_preview',
      'scanned_files': 5,
      'scanned_bytes': 48,
      'candidate_groups': 1,
      'hashed_files': 3,
      'skipped_files': 0,
      'duplicate_groups': 1,
      'duplicate_files': 2,
      'reclaimable_bytes': 17,
      'groups': [
        {
          'size_bytes': 17,
          'hash': 'abc123',
          'reclaimable_bytes': 17,
          'files': ['kept/a.bin', 'kept/b.bin'],
        },
      ],
    });
    bridge.events.add(
      const TaskEventInfo(
        seq: 1,
        taskId: 'task-1',
        kind: 'progress',
        at: 1,
        stage: 'discover',
        fraction: 0.1,
        processedBytes: 0,
        totalBytes: 0,
        message: '',
      ),
    );
    bridge.events.add(
      TaskEventInfo(
        seq: 2,
        taskId: 'task-1',
        kind: 'completed',
        at: 2,
        stage: 'done',
        planRef: 'plan-123',
        summary: '1 groupe(s) de doublons',
        dataJson: data,
      ),
    );
    await tester.pump(const Duration(milliseconds: 150));
    await tester.pump();

    expect(find.text('Preview result'), findsOneWidget);
    expect(
      find.text('1 duplicate group(s), 2 files involved, 17 B reclaimable.'),
      findsOneWidget,
    );
    expect(
      find.text('5 files scanned · 3 hashed · 0 skipped · 1 same-size groups'),
      findsOneWidget,
    );
    expect(find.text('Plan: plan-123'), findsOneWidget);
    expect(find.text('Duplicate groups'), findsOneWidget);
    expect(
      find.text('2 identical files · 17 B each · 17 B reclaimable'),
      findsOneWidget,
    );
    expect(find.text('BLAKE3 abc123'), findsOneWidget);
    expect(find.text('kept/a.bin'), findsOneWidget);
    expect(find.text('kept/b.bin'), findsOneWidget);
  });

  testWidgets('shows failure when the kernel refuses to start', (tester) async {
    useLargeViewport(tester);
    final bridge = FakeCommanderBridge()
      ..nextFolder = r'C:\data\scan'
      ..startError = Exception('boom');
    await openDuplicatesPage(tester, bridge);
    await tester.tap(find.text('Choose a folder'));
    await tester.pumpAndSettle();
    await tester.tap(find.text('Scan'));
    await tester.pump();
    await tester.pump();
    expect(find.text('Scan failed: Exception: boom'), findsOneWidget);
    expect(find.text('New scan'), findsOneWidget);
  });
}
