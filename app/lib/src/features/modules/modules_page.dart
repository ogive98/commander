import 'package:material_ui/material_ui.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:go_router/go_router.dart';

import '../../l10n/l10n_labels.dart';
import '../../models/models.dart';
import '../../providers.dart';

class ModulesPage extends ConsumerWidget {
  const ModulesPage({super.key});

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final l10n = context.l10n;
    final modules = ref.watch(modulesProvider);
    final update = ref.watch(updateStatusProvider);
    return Scaffold(
      appBar: AppBar(title: Text(l10n.appTitle)),
      body: Center(
        child: ConstrainedBox(
          constraints: const BoxConstraints(maxWidth: 880),
          child: ListView(
            padding: const EdgeInsets.all(24),
            children: [
              Text(
                l10n.modulesSubtitle,
                style: Theme.of(context).textTheme.titleMedium,
              ),
              const SizedBox(height: 16),
              for (final module in modules) ...[
                _ModuleCard(module: module),
                const SizedBox(height: 12),
              ],
              const SizedBox(height: 12),
              _UpdateCard(update: update),
            ],
          ),
        ),
      ),
    );
  }
}

class _ModuleCard extends StatelessWidget {
  const _ModuleCard({required this.module});

  final ModuleInfo module;

  @override
  Widget build(BuildContext context) {
    final l10n = context.l10n;
    final theme = Theme.of(context);
    final descriptions = module.actions
        .map((action) => localizedActionDescription(l10n, action.descriptionKey))
        .join('\n');
    return Card(
      child: Padding(
        padding: const EdgeInsets.all(16),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            Row(
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                Icon(_iconFor(module.icon), size: 32),
                const SizedBox(width: 12),
                Expanded(
                  child: Column(
                    crossAxisAlignment: CrossAxisAlignment.start,
                    children: [
                      Text(
                        localizedModuleName(l10n, module.nameKey),
                        style: theme.textTheme.titleLarge,
                      ),
                      if (descriptions.isNotEmpty) ...[
                        const SizedBox(height: 4),
                        Text(descriptions, style: theme.textTheme.bodyMedium),
                      ],
                    ],
                  ),
                ),
                const SizedBox(width: 12),
                FilledButton(
                  onPressed: () => context.go(module.route),
                  child: Text(l10n.openModule),
                ),
              ],
            ),
            const SizedBox(height: 12),
            Wrap(
              spacing: 8,
              runSpacing: 8,
              crossAxisAlignment: WrapCrossAlignment.center,
              children: [
                Chip(
                  avatar: const Icon(Icons.tag, size: 16),
                  label: Text(l10n.versionLabel(module.version)),
                  visualDensity: VisualDensity.compact,
                ),
                Chip(
                  avatar: const Icon(Icons.sell_outlined, size: 16),
                  label: Text(localizedCost(l10n, module.cost)),
                  visualDensity: VisualDensity.compact,
                ),
              ],
            ),
            if (module.permissions.isNotEmpty) ...[
              const SizedBox(height: 12),
              Text(l10n.permissionsLabel, style: theme.textTheme.labelLarge),
              const SizedBox(height: 4),
              Wrap(
                spacing: 8,
                runSpacing: 8,
                children: [
                  for (final permission in module.permissions)
                    Chip(
                      avatar: const Icon(Icons.verified_user_outlined, size: 16),
                      label: Text(localizedPermission(l10n, permission)),
                      visualDensity: VisualDensity.compact,
                    ),
                ],
              ),
            ],
          ],
        ),
      ),
    );
  }

  IconData _iconFor(String icon) {
    switch (icon) {
      case 'folder_duplicates':
        return Icons.folder_copy_outlined;
      default:
        return Icons.extension_outlined;
    }
  }
}

class _UpdateCard extends ConsumerWidget {
  const _UpdateCard({required this.update});

  final AsyncValue<UpdateStatusInfo> update;

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final l10n = context.l10n;
    final text = update.when(
      data: (status) => status.status == 'not_implemented'
          ? l10n.updatesNotImplemented
          : status.message,
      loading: () => l10n.scanning,
      error: (error, stackTrace) => l10n.updatesNotImplemented,
    );
    return Card(
      child: ListTile(
        leading: const Icon(Icons.system_update_alt),
        title: Text(l10n.updatesTitle),
        subtitle: Text(text),
      ),
    );
  }
}
