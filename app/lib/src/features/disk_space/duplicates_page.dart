import 'package:material_ui/material_ui.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:go_router/go_router.dart';

import '../../l10n/l10n_labels.dart';
import '../../models/duplicates_preview.dart';
import '../../models/models.dart';
import 'duplicates_controller.dart';

class DuplicatesPage extends ConsumerWidget {
  const DuplicatesPage({super.key, required this.module});

  final ModuleInfo module;

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final l10n = context.l10n;
    final state = ref.watch(duplicatesControllerProvider);
    final controller = ref.read(duplicatesControllerProvider.notifier);
    final theme = Theme.of(context);
    final description = module.actions.isEmpty
        ? ''
        : localizedActionDescription(
            l10n,
            module.actions.first.descriptionKey,
          );
    return Scaffold(
      appBar: AppBar(
        leading: IconButton(
          tooltip: l10n.backToModules,
          icon: const Icon(Icons.arrow_back),
          onPressed: () => context.go('/'),
        ),
        title: Text(l10n.duplicatesPageTitle),
      ),
      body: Center(
        child: ConstrainedBox(
          constraints: const BoxConstraints(maxWidth: 960),
          child: ListView(
            padding: const EdgeInsets.all(24),
            children: [
              if (description.isNotEmpty) ...[
                Text(description, style: theme.textTheme.bodyLarge),
                const SizedBox(height: 12),
              ],
              _NoticeCard(text: l10n.previewOnlyNotice),
              const SizedBox(height: 12),
              _FolderCard(state: state, controller: controller),
              const SizedBox(height: 12),
              _Controls(state: state, controller: controller),
              if (state.isBusy) ...[
                const SizedBox(height: 12),
                _ProgressCard(state: state),
              ],
              if (state.status == DuplicatesStatus.cancelled) ...[
                const SizedBox(height: 12),
                Card(
                  child: Padding(
                    padding: const EdgeInsets.all(16),
                    child: Row(
                      children: [
                        const Icon(Icons.stop_circle_outlined),
                        const SizedBox(width: 12),
                        Expanded(child: Text(l10n.scanCancelled)),
                      ],
                    ),
                  ),
                ),
              ],
              if (state.status == DuplicatesStatus.failed) ...[
                const SizedBox(height: 12),
                Card(
                  color: theme.colorScheme.errorContainer,
                  child: Padding(
                    padding: const EdgeInsets.all(16),
                    child: Row(
                      children: [
                        Icon(
                          Icons.error_outline,
                          color: theme.colorScheme.onErrorContainer,
                        ),
                        const SizedBox(width: 12),
                        Expanded(
                          child: Text(
                            l10n.scanFailed(state.errorMessage ?? ''),
                            style: TextStyle(
                              color: theme.colorScheme.onErrorContainer,
                            ),
                          ),
                        ),
                      ],
                    ),
                  ),
                ),
              ],
              if (state.status == DuplicatesStatus.completed) ...[
                const SizedBox(height: 16),
                if (state.preview != null)
                  _PreviewSection(
                    preview: state.preview!,
                    planRef: state.planRef,
                  )
                else if (state.summary != null)
                  Text(state.summary!, style: theme.textTheme.bodyLarge),
              ],
            ],
          ),
        ),
      ),
    );
  }
}

class _NoticeCard extends StatelessWidget {
  const _NoticeCard({required this.text});

  final String text;

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    return Card(
      color: theme.colorScheme.secondaryContainer,
      child: Padding(
        padding: const EdgeInsets.all(16),
        child: Row(
          children: [
            Icon(
              Icons.visibility_outlined,
              color: theme.colorScheme.onSecondaryContainer,
            ),
            const SizedBox(width: 12),
            Expanded(
              child: Text(
                text,
                style: TextStyle(
                  color: theme.colorScheme.onSecondaryContainer,
                ),
              ),
            ),
          ],
        ),
      ),
    );
  }
}

class _FolderCard extends StatelessWidget {
  const _FolderCard({required this.state, required this.controller});

  final DuplicatesState state;
  final DuplicatesController controller;

  @override
  Widget build(BuildContext context) {
    final l10n = context.l10n;
    final theme = Theme.of(context);
    final folder = state.folderPath;
    final locked = state.isBusy || state.picking;
    return Card(
      child: Padding(
        padding: const EdgeInsets.all(16),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            Text(l10n.folderSectionTitle, style: theme.textTheme.titleMedium),
            const SizedBox(height: 8),
            Row(
              children: [
                const Icon(Icons.folder_outlined),
                const SizedBox(width: 8),
                Expanded(
                  child: Text(
                    folder ?? l10n.noFolderSelected,
                    style: folder == null
                        ? theme.textTheme.bodyMedium?.copyWith(
                            fontStyle: FontStyle.italic,
                          )
                        : theme.textTheme.bodyMedium,
                  ),
                ),
                const SizedBox(width: 8),
                FilledButton.tonalIcon(
                  onPressed: locked
                      ? null
                      : () => controller.chooseFolder(
                          dialogTitle: l10n.folderDialogTitle,
                        ),
                  icon: state.picking
                      ? const SizedBox(
                          width: 16,
                          height: 16,
                          child: CircularProgressIndicator(strokeWidth: 2),
                        )
                      : const Icon(Icons.folder_open),
                  label: Text(
                    folder == null ? l10n.chooseFolder : l10n.changeFolder,
                  ),
                ),
              ],
            ),
            if (state.pickError != null) ...[
              const SizedBox(height: 8),
              Text(
                l10n.pickFolderFailed(state.pickError!),
                style: TextStyle(color: theme.colorScheme.error),
              ),
            ],
          ],
        ),
      ),
    );
  }
}

class _Controls extends StatelessWidget {
  const _Controls({required this.state, required this.controller});

  final DuplicatesState state;
  final DuplicatesController controller;

  @override
  Widget build(BuildContext context) {
    final l10n = context.l10n;
    final folder = state.folderPath;
    final canStart =
        folder != null &&
        folder.isNotEmpty &&
        !state.isBusy &&
        !state.picking &&
        state.status != DuplicatesStatus.cancelling;
    final canReset =
        state.status == DuplicatesStatus.completed ||
        state.status == DuplicatesStatus.cancelled ||
        state.status == DuplicatesStatus.failed;
    return Wrap(
      spacing: 12,
      runSpacing: 8,
      children: [
        FilledButton.icon(
          onPressed: canStart ? () => controller.startScan() : null,
          icon: const Icon(Icons.play_arrow),
          label: Text(l10n.startScan),
        ),
        if (state.isBusy)
          OutlinedButton.icon(
            onPressed: state.status == DuplicatesStatus.running
                ? () => controller.cancelScan()
                : null,
            icon: const Icon(Icons.cancel_outlined),
            label: Text(l10n.cancelScan),
          ),
        if (canReset)
          OutlinedButton.icon(
            onPressed: controller.reset,
            icon: const Icon(Icons.restart_alt),
            label: Text(l10n.newScan),
          ),
      ],
    );
  }
}

class _ProgressCard extends StatelessWidget {
  const _ProgressCard({required this.state});

  final DuplicatesState state;

  @override
  Widget build(BuildContext context) {
    final l10n = context.l10n;
    final theme = Theme.of(context);
    final fraction = state.fraction?.clamp(0.0, 1.0).toDouble();
    final cancelling = state.status == DuplicatesStatus.cancelling;
    return Card(
      child: Padding(
        padding: const EdgeInsets.all(16),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            Row(
              children: [
                Expanded(
                  child: Text(
                    localizedStage(l10n, state.stage),
                    style: theme.textTheme.titleSmall,
                  ),
                ),
                if (cancelling)
                  Text(
                    l10n.cancelRequested,
                    style: theme.textTheme.bodySmall?.copyWith(
                      color: theme.colorScheme.error,
                    ),
                  ),
              ],
            ),
            const SizedBox(height: 12),
            LinearProgressIndicator(value: fraction),
            if (state.totalBytes > 0) ...[
              const SizedBox(height: 8),
              Text(
                l10n.progressBytes(
                  formatByteCount(l10n, state.processedBytes),
                  formatByteCount(l10n, state.totalBytes),
                ),
                style: theme.textTheme.bodySmall,
              ),
            ],
            if (state.errorMessage != null) ...[
              const SizedBox(height: 8),
              Text(
                state.errorMessage!,
                style: TextStyle(color: theme.colorScheme.error),
              ),
            ],
          ],
        ),
      ),
    );
  }
}

class _PreviewSection extends StatelessWidget {
  const _PreviewSection({required this.preview, required this.planRef});

  final DuplicatesPreviewView preview;
  final String? planRef;

  @override
  Widget build(BuildContext context) {
    final l10n = context.l10n;
    final theme = Theme.of(context);
    final summary = preview.duplicateGroups == 0
        ? l10n.noDuplicatesFound(preview.scannedFiles)
        : l10n.duplicatesFound(
            preview.duplicateGroups,
            preview.duplicateFiles,
            formatByteCount(l10n, preview.reclaimableBytes),
          );
    return Column(
      crossAxisAlignment: CrossAxisAlignment.start,
      children: [
        Text(l10n.resultTitle, style: theme.textTheme.headlineSmall),
        const SizedBox(height: 8),
        Text(summary, style: theme.textTheme.bodyLarge),
        const SizedBox(height: 4),
        Text(
          l10n.scanStats(
            preview.scannedFiles,
            preview.hashedFiles,
            preview.skippedFiles,
            preview.candidateGroups,
          ),
          style: theme.textTheme.bodySmall,
        ),
        if (planRef != null) ...[
          const SizedBox(height: 4),
          Text(l10n.planReference(planRef!), style: theme.textTheme.bodySmall),
        ],
        if (preview.groups.isNotEmpty) ...[
          const SizedBox(height: 16),
          Text(l10n.groupsTitle, style: theme.textTheme.titleMedium),
          const SizedBox(height: 8),
          for (final group in preview.groups) ...[
            _GroupCard(group: group),
            const SizedBox(height: 8),
          ],
        ],
      ],
    );
  }
}

class _GroupCard extends StatelessWidget {
  const _GroupCard({required this.group});

  final DuplicateGroupView group;

  @override
  Widget build(BuildContext context) {
    final l10n = context.l10n;
    final theme = Theme.of(context);
    return Card(
      child: Padding(
        padding: const EdgeInsets.all(16),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            Text(
              l10n.groupSummary(
                group.files.length,
                formatByteCount(l10n, group.sizeBytes),
                formatByteCount(l10n, group.reclaimableBytes),
              ),
              style: theme.textTheme.titleSmall,
            ),
            const SizedBox(height: 4),
            Text(
              'BLAKE3 ${group.hash}',
              style: theme.textTheme.bodySmall?.copyWith(
                fontFamily: 'monospace',
              ),
            ),
            const SizedBox(height: 8),
            for (final file in group.files)
              Padding(
                padding: const EdgeInsets.symmetric(vertical: 2),
                child: Row(
                  crossAxisAlignment: CrossAxisAlignment.start,
                  children: [
                    const Padding(
                      padding: EdgeInsets.only(top: 1),
                      child: Icon(Icons.insert_drive_file_outlined, size: 16),
                    ),
                    const SizedBox(width: 6),
                    Expanded(
                      child: Text(file, style: theme.textTheme.bodySmall),
                    ),
                  ],
                ),
              ),
          ],
        ),
      ),
    );
  }
}
