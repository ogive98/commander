# Accords et méthode — commander

> Mis à jour le 2026-12-21 · Mode : générique · Fichier géré par project-analysis.

## Statut de préparation

| Élément | État | Date | Source |
| --- | --- | --- | --- |
| Projet et périmètre confirmés | Oui | 2026-12-21 | message « validé (nom du projet : commander) continue » ; décisions 1 à 5 |
| Méthodologie confirmée | Oui | 2026-12-21 | brief initial (méthode en 5 étapes) + validation de l'étape 2 |
| Dépôt Git configuré | Oui | 2026-12-21 | `git init -b main` dans `C:\Users\admin\Documents\Toolbox` ; choix « Créer le dépôt ici » |
| Préférences commit / push enregistrées | Oui | 2026-12-21 | questionnaire de configuration : « Sur demande explicite » |
| Préférences de reprise enregistrées | Oui | 2026-12-21 | questionnaire de configuration : « Standard + alerte » |
| Accord pour session de code | Oui | 2026-12-21 | message « validé (nom du projet : commander) continue » ; étape 3 : prototype |

**Statut global** : PRÊT POUR SESSION DE CODE
**Ce qui manque** : rien

## Méthodologie convenue

- **Cadence de validation** : une étape courte validée à la fois. L'étape 3 (prototype) doit être validée avant l'étape 4 ; ensuite un module à la fois, avec tests et critères d'acceptation.
- **Format des livrables** : pour chaque étape, indiquer ce qui fonctionne, ce qui n'est pas vérifié et ce qui reste à faire ; livrable complet pour l'architecture et le prototype ; format court pour les échanges simples.
- **Règles de rédaction** : distinguer faits, hypothèses, propositions et estimations ; ne jamais inventer de preuve, d'accord ou de résultat de test.
- **Règles de développement** : code complet et fonctionnel, typé, commenté là où c'est utile ; signaler limites et risques avant de coder ; ne jamais simuler une fonctionnalité ; tests unitaires et d'intégration en priorité sur les suppressions, l'annulation, le chiffrement et les métadonnées ; intégration continue ; gestion d'erreurs explicite ; documentation par module ; vérifier les licences pour un usage commercial.
- **Interdits convenus** : publicité ; collecte de données par défaut ; faux accélérateur ; score alarmiste ; antivirus maison ; création de fichiers RAR ; téléchargement de code exécutable sur iOS ; fonctionnalité simulée ; force-push ; modification de la configuration Git par l'assistant ; `git add -A`, `git add .` ou `git add --all` ; secret, mot de passe, jeton ou clé dans les fichiers de mémoire.
- **Langue** : français ; identifiants techniques en anglais et en kebab-case.
- **Qui valide** : le propriétaire (l'utilisateur).

## Accords et décisions

| # | Date | Accord / décision | Statut | Portée | Source |
| --- | --- | --- | --- | --- | --- |
| 1 | 2026-12-21 | Nom du projet : `commander`. | Validé par l'utilisateur | Nom de projet et de dépôt ; marque commerciale définitive non tranchée. | Message « nom du projet : commander ». |
| 2 | 2026-12-21 | **Périmètre V1** : noyau + 8 modules Windows, sans moteur d'automatisation, multi-postes ni paiement in-app ; le contrat déclare les actions d'automatisation ; livraison interne par tranches S0 (noyau + registre + 2 modules pilotes) et S1 (les 6 autres). | Validé par l'utilisateur | V1 Windows uniquement ; V2/V3 hors V1. | Décisions `owner-delegated` du 2026-12-21, validées par « validé ». |
| 3 | 2026-12-21 | **Modèle économique et licence** : gratuité de lancement de 12 mois à compter du lancement public, puis freemium ; base gratuite (dont les 8 modules V1), Pro payant pour l'automatisation avancée, Team payant pour le multi-postes. Pro = licence perpétuelle par poste, achat unique, clé signée vérifiable hors-ligne, 12 mois de mises à jour incluses, sans compte obligatoire. Team = abonnement annuel à contractualiser avant la V3. | Validé par l'utilisateur | V1 sans fonction payante ; montants et prestataire de paiement non définis. | Décisions `owner-delegated` du 2026-12-21, validées par « validé ». |
| 4 | 2026-12-21 | **Distribution Windows** : site officiel, installateur par utilisateur sans UAC, mises à jour signées et vérifiées ; Microsoft Store différé ; cible initiale Windows 11 x64, Windows 10 22H2 en compatibilité best-effort, ARM64 hors V1. | Validé par l'utilisateur | Distribution de la V1 Windows ; pas de MSIX en V1. | Décisions `owner-delegated` du 2026-12-21, validées par « validé ». |
| 5 | 2026-12-21 | **Modules et extensions** : modules V1 intégrés uniquement, compilés et signés avec l'application, enregistrés par un registre généré ; aucun chargement de DLL, plugin ou code tiers en V1 ; extensions first-party signées après stabilisation du contrat. | Validé par l'utilisateur | V1 sans hôte d'extensions ; extensions tierces hors périmètre. | Décisions `owner-delegated` du 2026-12-21, validées par « validé ». |
| 6 | 2026-12-21 | **Privilèges** : aucun privilège administrateur en V1 ; installation par utilisateur ; nettoyage limité au profil utilisateur et aux caches connus ; helper administrateur futur non compilé ni livré ; pas d'UAC. | Validé par l'utilisateur | Opérations dans le périmètre utilisateur ; dossiers système et profils des autres utilisateurs hors V1. | Décisions `owner-delegated` du 2026-12-21, validées par « validé ». |
| 7 | 2026-12-21 | **Stack et architecture de l'étape 2** : Flutter + Rust + flutter_rust_bridge + SQLite ; contrat `module-api` versionné ; registre généré ; capacités bornées ; noyau propriétaire des opérations destructives ; arborescence et frontière FFI validées. | Validé par l'utilisateur | Détail dans `.project-analysis/brief.md`, section « Architecture et stack validées ». | Message « validé (nom du projet : commander) continue ». |
| 8 | 2026-12-21 | **Git** : dépôt local créé dans `C:\Users\admin\Documents\Toolbox` sur `main`, sans remote ; commit et push uniquement sur demande explicite ; `.project-analysis/` versionné ; style `type: résumé court à l'impératif`. | Validé par l'utilisateur | Aucun commit ni push effectué à ce jour ; remote à définir avant tout push. | Questionnaire de configuration du 2026-12-21. |
| 9 | 2026-12-21 | **Reprise** : `/reprise` à tout moment ; proposition spontanée en session longue ou fin de jalon ; format standard (environ une page). | Validé par l'utilisateur | Prochaines fenêtres de chat. | Questionnaire de configuration du 2026-12-21. |
| 10 | 2026-12-21 | **Étape 3 — prototype** : noyau + registre + module doublons ; mesure du démarrage, de la mémoire et du processeur ; rapport sur ce qui fonctionne, ce qui n'est pas vérifié et ce qui reste à faire ; réalisation dans une session de code séparée via le prompt de passage. | Validé par l'utilisateur | Prototype uniquement ; les 7 autres modules et l'UI complète restent hors de cette étape. | Brief initial (méthode en 5 étapes) + message « continue ». |

## Ce qui n'est pas convenu ou hors périmètre

- Montant des licences Pro et Team, prestataire de paiement, TVA, remboursements et conditions commerciales détaillées : non convenus.
- URL et nom du remote Git : non fournis ; aucun remote configuré.
- Extensions first-party ou tierces, hôte d'extensions : hors V1.
- Helper administrateur, opérations sur les dossiers système et les profils des autres utilisateurs : hors V1.
- Moteurs OCR/vidéo en processus séparés, automatisation, multi-postes, comptes utilisateurs et vérification des fuites : hors V1 (V2/V3+).
- Microsoft Store/MSIX : différé.
- Télémétrie : aucune ; seul appel réseau V1 prévu = vérification de mise à jour (version applicative, OS, architecture, sans identifiant machine), désactivable.
- Support Windows 10 22H2 : best-effort, sans promesse ; ARM64 hors V1.
- Marque commerciale définitive, pays de lancement et canaux d'acquisition : à définir.
- Audit des licences de dépendances (unRAR, 7z, PDF/Office/OCR, crypto) : à réaliser avant intégration.

## Git

- **Dépôt** : créé par l'assistant le 2026-12-21 dans `C:\Users\admin\Documents\Toolbox` (choix « Créer le dépôt ici »), branche `main`, aucun remote.
- **Branche de travail** : `main`.
- **Remote et branche de push** : aucun remote configuré ; branche de push à définir avec l'URL fournie par l'utilisateur.
- **Quand committer** : sur demande explicite uniquement.
- **Style de message** : `type: résumé court à l'impératif` (ex. `feat: initialise le noyau et le registre`).
- **Quand pousser** : sur demande explicite uniquement, après configuration d'un remote.
- **Mémoire `.project-analysis/` versionnée** : oui.
- **Identité Git** : non écrite par l'assistant ; à fournir au moment du commit via `git -c user.name="…" -c user.email="…"` si elle est absente de la configuration.
- **État actuel** : dépôt initialisé, aucun commit ni push effectué.

## Reprise (nouvelle fenêtre de chat)

- **Déclenchement** : `/reprise` à tout moment ; proposition spontanée en session longue ou fin de jalon.
- **Format** : standard (environ une page).
- **Dernier prompt enregistré** : `.project-analysis/prompts/reprise-20261221-0853.md` (2026-12-21) — prompt de passage vers la session de code de l'étape 3.

## Historique

| Date | Événement | Détail |
| --- | --- | --- |
| 2026-12-21 | Création | Fiche projet initiale ; nom `commander` ; étape 2 validée ; décisions 1 à 7 consignées. |
| 2026-12-21 | Configuration | Réponses Git/reprise enregistrées ; dépôt local initialisé sur `main` ; `config.json` créé ; porte de passage au code ouverte (PRÊT). |
| 2026-12-21 | Prompt | Prompt de passage vers la session de code de l'étape 3 enregistré dans `prompts/reprise-20261221-0853.md`. |
