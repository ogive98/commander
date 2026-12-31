import 'dart:async';

import 'package:flutter/foundation.dart';
import 'package:flutter/widgets.dart';
import 'package:material_ui/material_ui.dart' show GlobalMaterialLocalizations;
import 'package:intl/intl.dart' as intl;

import 'app_localizations_en.dart';
import 'app_localizations_fr.dart';

// ignore_for_file: type=lint

/// Callers can lookup localized strings with an instance of AppLocalizations
/// returned by `AppLocalizations.of(context)`.
///
/// Applications need to include `AppLocalizations.delegate()` in their app's
/// `localizationDelegates` list, and the locales they support in the app's
/// `supportedLocales` list. For example:
///
/// ```dart
/// import 'l10n/app_localizations.dart';
///
/// return MaterialApp(
///   localizationsDelegates: AppLocalizations.localizationsDelegates,
///   supportedLocales: AppLocalizations.supportedLocales,
///   home: MyApplicationHome(),
/// );
/// ```
///
/// ## Update pubspec.yaml
///
/// Please make sure to update your pubspec.yaml to include the following
/// packages:
///
/// ```yaml
/// dependencies:
///   # Internationalization support.
///   flutter_localizations:
///     sdk: flutter
///   intl: any # Use the pinned version from flutter_localizations
///
///   # Rest of dependencies
/// ```
///
/// ## iOS Applications
///
/// iOS applications define key application metadata, including supported
/// locales, in an Info.plist file that is built into the application bundle.
/// To configure the locales supported by your app, you’ll need to edit this
/// file.
///
/// First, open your project’s ios/Runner.xcworkspace Xcode workspace file.
/// Then, in the Project Navigator, open the Info.plist file under the Runner
/// project’s Runner folder.
///
/// Next, select the Information Property List item, select Add Item from the
/// Editor menu, then select Localizations from the pop-up menu.
///
/// Select and expand the newly-created Localizations item then, for each
/// locale your application supports, add a new item and select the locale
/// you wish to add from the pop-up menu in the Value field. This list should
/// be consistent with the languages listed in the AppLocalizations.supportedLocales
/// property.
abstract class AppLocalizations {
  AppLocalizations(String locale)
    : localeName = intl.Intl.canonicalizedLocale(locale.toString());

  final String localeName;

  static AppLocalizations of(BuildContext context) {
    return Localizations.of<AppLocalizations>(context, AppLocalizations)!;
  }

  static const LocalizationsDelegate<AppLocalizations> delegate =
      _AppLocalizationsDelegate();

  /// A list of this localizations delegate along with the default localizations
  /// delegates.
  ///
  /// Returns a list of localizations delegates containing this delegate along with
  /// GlobalMaterialLocalizations.delegates.
  ///
  /// Additional delegates can be added by appending to this list in
  /// MaterialApp. This list does not have to be used at all if a custom list
  /// of delegates is preferred or required.
  static const List<LocalizationsDelegate<dynamic>> localizationsDelegates =
      <LocalizationsDelegate<dynamic>>[
        delegate,
        ...GlobalMaterialLocalizations.delegates,
      ];

  /// A list of this localizations delegate's supported locales.
  static const List<Locale> supportedLocales = <Locale>[
    Locale('en'),
    Locale('fr'),
  ];

  /// No description provided for @appTitle.
  ///
  /// In en, this message translates to:
  /// **'Commander'**
  String get appTitle;

  /// No description provided for @modulesSubtitle.
  ///
  /// In en, this message translates to:
  /// **'Built-in tools, run locally.'**
  String get modulesSubtitle;

  /// No description provided for @moduleDiskSpaceName.
  ///
  /// In en, this message translates to:
  /// **'Disk space'**
  String get moduleDiskSpaceName;

  /// No description provided for @diskSpaceFindDuplicatesLabel.
  ///
  /// In en, this message translates to:
  /// **'Find duplicates'**
  String get diskSpaceFindDuplicatesLabel;

  /// No description provided for @diskSpaceFindDuplicatesDescription.
  ///
  /// In en, this message translates to:
  /// **'Scans a folder and finds identical files by content. Preview only, nothing is deleted.'**
  String get diskSpaceFindDuplicatesDescription;

  /// No description provided for @permissionsLabel.
  ///
  /// In en, this message translates to:
  /// **'Permissions'**
  String get permissionsLabel;

  /// No description provided for @permissionFsRead.
  ///
  /// In en, this message translates to:
  /// **'Read-only access to the chosen folder'**
  String get permissionFsRead;

  /// No description provided for @costFree.
  ///
  /// In en, this message translates to:
  /// **'Free'**
  String get costFree;

  /// No description provided for @costLabel.
  ///
  /// In en, this message translates to:
  /// **'License'**
  String get costLabel;

  /// No description provided for @versionLabel.
  ///
  /// In en, this message translates to:
  /// **'Version {version}'**
  String versionLabel(String version);

  /// No description provided for @openModule.
  ///
  /// In en, this message translates to:
  /// **'Open'**
  String get openModule;

  /// No description provided for @backToModules.
  ///
  /// In en, this message translates to:
  /// **'Back to modules'**
  String get backToModules;

  /// No description provided for @updatesTitle.
  ///
  /// In en, this message translates to:
  /// **'Update check'**
  String get updatesTitle;

  /// No description provided for @updatesNotImplemented.
  ///
  /// In en, this message translates to:
  /// **'Not implemented in the prototype (no network call is made).'**
  String get updatesNotImplemented;

  /// No description provided for @duplicatesPageTitle.
  ///
  /// In en, this message translates to:
  /// **'Find duplicates'**
  String get duplicatesPageTitle;

  /// No description provided for @previewOnlyNotice.
  ///
  /// In en, this message translates to:
  /// **'Preview only: files are read, never deleted or modified.'**
  String get previewOnlyNotice;

  /// No description provided for @folderSectionTitle.
  ///
  /// In en, this message translates to:
  /// **'Folder to scan'**
  String get folderSectionTitle;

  /// No description provided for @chooseFolder.
  ///
  /// In en, this message translates to:
  /// **'Choose a folder'**
  String get chooseFolder;

  /// No description provided for @changeFolder.
  ///
  /// In en, this message translates to:
  /// **'Change'**
  String get changeFolder;

  /// No description provided for @noFolderSelected.
  ///
  /// In en, this message translates to:
  /// **'No folder selected'**
  String get noFolderSelected;

  /// No description provided for @folderDialogTitle.
  ///
  /// In en, this message translates to:
  /// **'Choose the folder to scan'**
  String get folderDialogTitle;

  /// No description provided for @startScan.
  ///
  /// In en, this message translates to:
  /// **'Scan'**
  String get startScan;

  /// No description provided for @cancelScan.
  ///
  /// In en, this message translates to:
  /// **'Cancel'**
  String get cancelScan;

  /// No description provided for @newScan.
  ///
  /// In en, this message translates to:
  /// **'New scan'**
  String get newScan;

  /// No description provided for @scanning.
  ///
  /// In en, this message translates to:
  /// **'Scanning…'**
  String get scanning;

  /// No description provided for @cancelRequested.
  ///
  /// In en, this message translates to:
  /// **'Cancellation requested…'**
  String get cancelRequested;

  /// No description provided for @statusIdle.
  ///
  /// In en, this message translates to:
  /// **'Ready.'**
  String get statusIdle;

  /// No description provided for @stageDiscover.
  ///
  /// In en, this message translates to:
  /// **'Walking the folder tree'**
  String get stageDiscover;

  /// No description provided for @stageHash.
  ///
  /// In en, this message translates to:
  /// **'Hashing with BLAKE3'**
  String get stageHash;

  /// No description provided for @stageDone.
  ///
  /// In en, this message translates to:
  /// **'Done'**
  String get stageDone;

  /// No description provided for @progressBytes.
  ///
  /// In en, this message translates to:
  /// **'{processed} / {total}'**
  String progressBytes(String processed, String total);

  /// No description provided for @resultTitle.
  ///
  /// In en, this message translates to:
  /// **'Preview result'**
  String get resultTitle;

  /// No description provided for @noDuplicatesFound.
  ///
  /// In en, this message translates to:
  /// **'No duplicates found ({files} files scanned).'**
  String noDuplicatesFound(int files);

  /// No description provided for @duplicatesFound.
  ///
  /// In en, this message translates to:
  /// **'{groups} duplicate group(s), {files} files involved, {bytes} reclaimable.'**
  String duplicatesFound(int groups, int files, String bytes);

  /// No description provided for @scanStats.
  ///
  /// In en, this message translates to:
  /// **'{scanned} files scanned · {hashed} hashed · {skipped} skipped · {candidates} same-size groups'**
  String scanStats(int scanned, int hashed, int skipped, int candidates);

  /// No description provided for @groupsTitle.
  ///
  /// In en, this message translates to:
  /// **'Duplicate groups'**
  String get groupsTitle;

  /// No description provided for @groupSummary.
  ///
  /// In en, this message translates to:
  /// **'{count} identical files · {size} each · {reclaimable} reclaimable'**
  String groupSummary(int count, String size, String reclaimable);

  /// No description provided for @planReference.
  ///
  /// In en, this message translates to:
  /// **'Plan: {planRef}'**
  String planReference(String planRef);

  /// No description provided for @scanCancelled.
  ///
  /// In en, this message translates to:
  /// **'Scan cancelled. No file was modified.'**
  String get scanCancelled;

  /// No description provided for @scanFailed.
  ///
  /// In en, this message translates to:
  /// **'Scan failed: {error}'**
  String scanFailed(String error);

  /// No description provided for @startupFailedTitle.
  ///
  /// In en, this message translates to:
  /// **'Unable to start Commander'**
  String get startupFailedTitle;

  /// No description provided for @startupFailedMessage.
  ///
  /// In en, this message translates to:
  /// **'The local kernel could not be initialized: {error}'**
  String startupFailedMessage(String error);

  /// No description provided for @notFoundTitle.
  ///
  /// In en, this message translates to:
  /// **'Page not found'**
  String get notFoundTitle;

  /// No description provided for @notFoundMessage.
  ///
  /// In en, this message translates to:
  /// **'Unknown route: {location}'**
  String notFoundMessage(String location);

  /// No description provided for @moduleUnavailable.
  ///
  /// In en, this message translates to:
  /// **'This module is registered but has no screen in the prototype.'**
  String get moduleUnavailable;

  /// No description provided for @pickFolderFailed.
  ///
  /// In en, this message translates to:
  /// **'Could not open the folder picker: {error}'**
  String pickFolderFailed(String error);

  /// No description provided for @unitBytes.
  ///
  /// In en, this message translates to:
  /// **'B'**
  String get unitBytes;

  /// No description provided for @unitKilobytes.
  ///
  /// In en, this message translates to:
  /// **'KB'**
  String get unitKilobytes;

  /// No description provided for @unitMegabytes.
  ///
  /// In en, this message translates to:
  /// **'MB'**
  String get unitMegabytes;

  /// No description provided for @unitGigabytes.
  ///
  /// In en, this message translates to:
  /// **'GB'**
  String get unitGigabytes;
}

class _AppLocalizationsDelegate
    extends LocalizationsDelegate<AppLocalizations> {
  const _AppLocalizationsDelegate();

  @override
  Future<AppLocalizations> load(Locale locale) {
    return SynchronousFuture<AppLocalizations>(lookupAppLocalizations(locale));
  }

  @override
  bool isSupported(Locale locale) =>
      <String>['en', 'fr'].contains(locale.languageCode);

  @override
  bool shouldReload(_AppLocalizationsDelegate old) => false;
}

AppLocalizations lookupAppLocalizations(Locale locale) {
  // Lookup logic when only language code is specified.
  switch (locale.languageCode) {
    case 'en':
      return AppLocalizationsEn();
    case 'fr':
      return AppLocalizationsFr();
  }

  throw FlutterError(
    'AppLocalizations.delegate failed to load unsupported locale "$locale". This is likely '
    'an issue with the localizations generation tool. Please file an issue '
    'on GitHub with a reproducible sample app and the gen-l10n configuration '
    'that was used.',
  );
}
