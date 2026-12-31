import 'package:flutter/widgets.dart';

import '../../l10n/app_localizations.dart';

export '../../l10n/app_localizations.dart';

extension L10nContext on BuildContext {
  AppLocalizations get l10n => AppLocalizations.of(this);
}

String localizedModuleName(AppLocalizations l10n, String key) {
  switch (key) {
    case 'module.disk_space.name':
      return l10n.moduleDiskSpaceName;
    default:
      return key;
  }
}

String localizedActionLabel(AppLocalizations l10n, String key) {
  switch (key) {
    case 'module.disk_space.action.find_duplicates.label':
      return l10n.diskSpaceFindDuplicatesLabel;
    default:
      return key;
  }
}

String localizedActionDescription(AppLocalizations l10n, String key) {
  switch (key) {
    case 'module.disk_space.action.find_duplicates.description':
      return l10n.diskSpaceFindDuplicatesDescription;
    default:
      return key;
  }
}

String localizedPermission(AppLocalizations l10n, String permission) {
  switch (permission) {
    case 'fs-read':
      return l10n.permissionFsRead;
    default:
      return permission;
  }
}

String localizedCost(AppLocalizations l10n, String cost) {
  switch (cost) {
    case 'free':
      return l10n.costFree;
    default:
      return cost;
  }
}

String localizedStage(AppLocalizations l10n, String? stage) {
  switch (stage) {
    case 'discover':
      return l10n.stageDiscover;
    case 'hash':
      return l10n.stageHash;
    case 'done':
      return l10n.stageDone;
    default:
      return l10n.scanning;
  }
}

String formatByteCount(AppLocalizations l10n, int bytes) {
  if (bytes < 1024) return '$bytes ${l10n.unitBytes}';
  double value = bytes / 1024;
  String unit = l10n.unitKilobytes;
  if (value >= 1024) {
    value /= 1024;
    unit = l10n.unitMegabytes;
  }
  if (value >= 1024) {
    value /= 1024;
    unit = l10n.unitGigabytes;
  }
  final text = value >= 100
      ? value.toStringAsFixed(0)
      : value.toStringAsFixed(1);
  return '$text $unit';
}
