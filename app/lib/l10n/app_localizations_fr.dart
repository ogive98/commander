// ignore: unused_import
import 'package:intl/intl.dart' as intl;

import 'app_localizations.dart';

// ignore_for_file: type=lint

/// The translations for French (`fr`).
class AppLocalizationsFr extends AppLocalizations {
  AppLocalizationsFr([String locale = 'fr']) : super(locale);

  @override
  String get appTitle => 'Commander';

  @override
  String get modulesSubtitle => 'Outils intégrés, exécutés localement.';

  @override
  String get moduleDiskSpaceName => 'Espace disque';

  @override
  String get diskSpaceFindDuplicatesLabel => 'Rechercher les doublons';

  @override
  String get diskSpaceFindDuplicatesDescription =>
      'Analyse un dossier et repère les fichiers identiques par leur contenu. Aperçu uniquement, aucune suppression.';

  @override
  String get permissionsLabel => 'Autorisations';

  @override
  String get permissionFsRead => 'Lecture seule du dossier choisi';

  @override
  String get costFree => 'Gratuit';

  @override
  String get costLabel => 'Licence';

  @override
  String versionLabel(String version) {
    return 'Version $version';
  }

  @override
  String get openModule => 'Ouvrir';

  @override
  String get backToModules => 'Retour aux modules';

  @override
  String get updatesTitle => 'Vérification des mises à jour';

  @override
  String get updatesNotImplemented =>
      'Non implémentée dans le prototype (aucun appel réseau).';

  @override
  String get duplicatesPageTitle => 'Rechercher les doublons';

  @override
  String get previewOnlyNotice =>
      'Aperçu uniquement : les fichiers sont lus, jamais supprimés ni modifiés.';

  @override
  String get folderSectionTitle => 'Dossier à analyser';

  @override
  String get chooseFolder => 'Choisir un dossier';

  @override
  String get changeFolder => 'Changer';

  @override
  String get noFolderSelected => 'Aucun dossier sélectionné';

  @override
  String get folderDialogTitle => 'Choisir le dossier à analyser';

  @override
  String get startScan => 'Analyser';

  @override
  String get cancelScan => 'Annuler';

  @override
  String get newScan => 'Nouvelle analyse';

  @override
  String get scanning => 'Analyse en cours…';

  @override
  String get cancelRequested => 'Annulation demandée…';

  @override
  String get statusIdle => 'Prêt.';

  @override
  String get stageDiscover => 'Analyse de l\'arborescence';

  @override
  String get stageHash => 'Hachage BLAKE3';

  @override
  String get stageDone => 'Terminé';

  @override
  String progressBytes(String processed, String total) {
    return '$processed / $total';
  }

  @override
  String get resultTitle => 'Résultat de l\'aperçu';

  @override
  String noDuplicatesFound(int files) {
    return 'Aucun doublon détecté ($files fichiers analysés).';
  }

  @override
  String duplicatesFound(int groups, int files, String bytes) {
    return '$groups groupe(s) de doublons, $files fichiers concernés, $bytes récupérables.';
  }

  @override
  String scanStats(int scanned, int hashed, int skipped, int candidates) {
    return '$scanned fichiers analysés · $hashed hachés · $skipped ignorés · $candidates groupes de même taille';
  }

  @override
  String get groupsTitle => 'Groupes de doublons';

  @override
  String groupSummary(int count, String size, String reclaimable) {
    return '$count fichiers identiques · $size chacun · $reclaimable récupérables';
  }

  @override
  String planReference(String planRef) {
    return 'Plan : $planRef';
  }

  @override
  String get scanCancelled =>
      'Analyse annulée. Aucun fichier n\'a été modifié.';

  @override
  String scanFailed(String error) {
    return 'Échec de l\'analyse : $error';
  }

  @override
  String get startupFailedTitle => 'Impossible de démarrer Commander';

  @override
  String startupFailedMessage(String error) {
    return 'Le noyau local n\'a pas pu être initialisé : $error';
  }

  @override
  String get notFoundTitle => 'Page introuvable';

  @override
  String notFoundMessage(String location) {
    return 'Route inconnue : $location';
  }

  @override
  String get moduleUnavailable =>
      'Ce module est déclaré mais n\'a pas encore d\'écran dans le prototype.';

  @override
  String pickFolderFailed(String error) {
    return 'Impossible d\'ouvrir le sélecteur de dossier : $error';
  }

  @override
  String get unitBytes => 'o';

  @override
  String get unitKilobytes => 'Ko';

  @override
  String get unitMegabytes => 'Mo';

  @override
  String get unitGigabytes => 'Go';
}
