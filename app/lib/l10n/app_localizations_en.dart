// ignore: unused_import
import 'package:intl/intl.dart' as intl;

import 'app_localizations.dart';

// ignore_for_file: type=lint

/// The translations for English (`en`).
class AppLocalizationsEn extends AppLocalizations {
  AppLocalizationsEn([String locale = 'en']) : super(locale);

  @override
  String get appTitle => 'Commander';

  @override
  String get modulesSubtitle => 'Built-in tools, run locally.';

  @override
  String get moduleDiskSpaceName => 'Disk space';

  @override
  String get diskSpaceFindDuplicatesLabel => 'Find duplicates';

  @override
  String get diskSpaceFindDuplicatesDescription =>
      'Scans a folder and finds identical files by content. Preview only, nothing is deleted.';

  @override
  String get permissionsLabel => 'Permissions';

  @override
  String get permissionFsRead => 'Read-only access to the chosen folder';

  @override
  String get costFree => 'Free';

  @override
  String get costLabel => 'License';

  @override
  String versionLabel(String version) {
    return 'Version $version';
  }

  @override
  String get openModule => 'Open';

  @override
  String get backToModules => 'Back to modules';

  @override
  String get updatesTitle => 'Update check';

  @override
  String get updatesNotImplemented =>
      'Not implemented in the prototype (no network call is made).';

  @override
  String get duplicatesPageTitle => 'Find duplicates';

  @override
  String get previewOnlyNotice =>
      'Preview only: files are read, never deleted or modified.';

  @override
  String get folderSectionTitle => 'Folder to scan';

  @override
  String get chooseFolder => 'Choose a folder';

  @override
  String get changeFolder => 'Change';

  @override
  String get noFolderSelected => 'No folder selected';

  @override
  String get folderDialogTitle => 'Choose the folder to scan';

  @override
  String get startScan => 'Scan';

  @override
  String get cancelScan => 'Cancel';

  @override
  String get newScan => 'New scan';

  @override
  String get scanning => 'Scanning…';

  @override
  String get cancelRequested => 'Cancellation requested…';

  @override
  String get statusIdle => 'Ready.';

  @override
  String get stageDiscover => 'Walking the folder tree';

  @override
  String get stageHash => 'Hashing with BLAKE3';

  @override
  String get stageDone => 'Done';

  @override
  String progressBytes(String processed, String total) {
    return '$processed / $total';
  }

  @override
  String get resultTitle => 'Preview result';

  @override
  String noDuplicatesFound(int files) {
    return 'No duplicates found ($files files scanned).';
  }

  @override
  String duplicatesFound(int groups, int files, String bytes) {
    return '$groups duplicate group(s), $files files involved, $bytes reclaimable.';
  }

  @override
  String scanStats(int scanned, int hashed, int skipped, int candidates) {
    return '$scanned files scanned · $hashed hashed · $skipped skipped · $candidates same-size groups';
  }

  @override
  String get groupsTitle => 'Duplicate groups';

  @override
  String groupSummary(int count, String size, String reclaimable) {
    return '$count identical files · $size each · $reclaimable reclaimable';
  }

  @override
  String planReference(String planRef) {
    return 'Plan: $planRef';
  }

  @override
  String get scanCancelled => 'Scan cancelled. No file was modified.';

  @override
  String scanFailed(String error) {
    return 'Scan failed: $error';
  }

  @override
  String get startupFailedTitle => 'Unable to start Commander';

  @override
  String startupFailedMessage(String error) {
    return 'The local kernel could not be initialized: $error';
  }

  @override
  String get notFoundTitle => 'Page not found';

  @override
  String notFoundMessage(String location) {
    return 'Unknown route: $location';
  }

  @override
  String get moduleUnavailable =>
      'This module is registered but has no screen in the prototype.';

  @override
  String pickFolderFailed(String error) {
    return 'Could not open the folder picker: $error';
  }

  @override
  String get unitBytes => 'B';

  @override
  String get unitKilobytes => 'KB';

  @override
  String get unitMegabytes => 'MB';

  @override
  String get unitGigabytes => 'GB';
}
