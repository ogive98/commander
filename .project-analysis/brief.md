# Fiche projet — commander

> Dernière mise à jour : 2026-12-21 · Statut : cadrage (étape 2 validée, prototype à venir) · Mode : générique
> Fichier de contexte lisible par le plugin project-analysis. Les faits datent de la dernière mise à jour : revérifier avant de conclure.

## Problème

Les utilitaires grand public sont souvent lourds, intrusifs, publicitaires ou anxiogènes. Le projet veut proposer une boîte à outils unique, locale, légère, modulaire et digne de confiance, qui automatise les tâches utiles sans exploiter les données.

## Utilisateurs et valeur

- **Utilisateur principal** (hypothèse) : particuliers et petits professionnels sur Windows, sensibles à la confidentialité et à la légèreté.
- **Acheteur / décideur** (hypothèse) : l'utilisateur lui-même ; pour le multi-postes, indépendants ou TPE.
- **Valeur attendue** : moins de fonctions superflues, plus de contrôle, de sécurité et de transparence ; traitement local des fichiers, aucune publicité, aucune collecte par défaut, pas de faux accélérateur ni de score alarmiste.

## Périmètre

- **Dans le périmètre V1 (Windows)** : noyau + 8 modules — nettoyage avec aperçu avant suppression ; espace disque (gros fichiers, doublons, évolution hebdomadaire) ; archives ZIP, 7z et extraction RAR ; prêt à envoyer (taille cible, retrait des métadonnées, mot de passe) ; métadonnées (photos, vidéos, PDF, Office, par lots, sur copie) ; masquage avant partage (suppression réelle, y compris le texte caché des PDF) ; sauvegarde vérifiée (chiffrée + test de restauration d'un échantillon) ; tableau de bord (processeur, mémoire, stockage, batterie).
- **Hors périmètre V1** : moteur d'automatisation et recettes sans code ; multi-postes, rôles et rapports ; paiement in-app ; plugins ou extensions tierces ; helper administrateur ; moteurs OCR/vidéo en processus séparés ; MSIX/Microsoft Store ; télémétrie ; antivirus maison ; création RAR.
- **Reporté** : V2 (diagnostic « pourquoi mon PC est lent ? », recettes d'automatisation sans code, PDF/OCR/conversions/transfert local, alerte des changements) ; V3+ (données sensibles, coffre-fort, mots de passe, traces, permissions, vérification des fuites consentie, migration, disque fragile, coût des programmes, passeport du PC, multi-postes).
- **Limites plateformes** : Android après Windows (pas de nettoyage direct des caches des autres applications, stockage conforme à Google Play) ; iOS en dernier (bac à sable, aucune action sur les autres applications, aucun téléchargement de code exécutable) ; RAR en extraction seulement selon la licence unRAR, création exclue ; ZIP et 7z pour la compression.

## Architecture et stack validées (étape 2, 2026-12-21)

- **Stack** : Flutter stable (Windows desktop) + Riverpod + go_router + intl/ARB par module ; flutter_rust_bridge v2 ; Rust stable MSVC ; Tokio borné (workers limités, opérations bloquantes sous sémaphore) ; SQLite via rusqlite (WAL, migrations centrales, pas d'ORM) ; bibliothèques reconnues uniquement (candidats : age/rage pour la sauvegarde, BLAKE3 pour les doublons, SHA-256 pour les manifestes ; à verrouiller par l'audit de licences et de sécurité au prototype) ; crate windows isolé dans platform-windows ; installateur signé par utilisateur + mises à jour signées ; GitHub Actions Windows, cargo-deny/SBOM.
- **Règles de dépendance** : `app → ffi → core → module-api`. Les modules ne dépendent que de `module-api` et de leurs propres bibliothèques ; aucun module n'importe un autre module. Le registre est généré par `xtask` ; le noyau ne connaît pas les modules concrets.
- **Capacités** : un module ne reçoit jamais le FS brut, SQLite, le réseau, les processus ou l'UI ; il reçoit des capacités bornées (`SafeFs`, `ArchiveService`, `CryptoService`, `ModuleStore`, `TaskContext`) selon son manifeste.
- **Cycle destructif** : aperçu → plan → confirmation → exécution → journal. Le noyau possède quarantaine, audit et validation du plan ; pas de suppression directe par un module.
- **Contrat** : `MODULE_API_VERSION = 1` ; trait `ToolboxModule { fn manifest(&self) -> &ModuleManifest; fn execute(&self, request: ModuleRequest, ctx: &ModuleContext) -> Result<ModuleResponse, ModuleError>; }`. `ModuleManifest` : id, name_key, version, api_version, platforms, permissions, cost (Free/Pro/Team), ui, actions, automation_actions. `ModuleRequest` : action_id, params (JSON validé par schéma), mode (Preview/Execute/Simulate), plan_ref optionnel. Permissions V1 : `FsRead`, `FsWriteOutput`, `FsQuarantine`, `ArchiveExtract`, `CryptoUse` ; pas de `Network`, `Elevation` ou `ProcessSpawn` en V1. Tous les modules V1 sont `Free`.
- **Services du noyau** : `ModuleRegistry`, `PlanService`, `TaskService`, `SafeFs`, `ArchiveService`, `QuarantineService`, `CryptoService`, `AuditService`, `Storage`, `EntitlementService` (V1 tout Free), `UpdateService`, `PlatformPort`.
- **Frontière FFI** : `bootstrap`, `list_modules`, `start_action`, `cancel_task`, `subscribe_task(after_seq)`, audit, quarantaine, réglages/favoris, `license_status`, `check_for_updates`. Aucun type de module ni primitif de chiffrement exposé.
- **Arborescence validée** :

```text
Toolbox/
├─ app/                                  # Flutter : shell/, core/, modules/<module_id>/, generated/
├─ rust/
│  ├─ Cargo.toml
│  ├─ crates/
│  │  ├─ module-api/
│  │  ├─ core/
│  │  ├─ platform-windows/
│  │  ├─ update/
│  │  ├─ registry/
│  │  ├─ ffi/
│  │  ├─ modules/{cleaner,disk-space,archives,send-ready,metadata,redaction,backup,dashboard}/
│  │  └─ testkit/
│  └─ xtask/
├─ tests/                                # corpus/, integration/
├─ docs/                                 # adr/, architecture/, security/, modules/
├─ .github/workflows/
└─ .project-analysis/
```

- **Tranche d'un module** : `rust/crates/modules/<id>/{Cargo.toml, module.toml, src/lib.rs, tests/}` + `app/lib/modules/<id>/{module_ui.dart, pages/, l10n/{en,fr}.arb}`. Ajouter un module = créer ces dossiers, écrire son manifeste, puis lancer `cargo xtask generate`.

## Hypothèses critiques

| Hypothèse | Impact si fausse | Confiance | Test ou prochaine vérification |
| --- | --- | --- | --- |
| Les cibles < 2 s de démarrage et < 150 Mo au repos sont atteignables avec Flutter + Rust + SQLite. | Fort | Moyenne | Prototype étape 3 en build release, mesures sur machine de référence. |
| Le masquage avant partage peut être réellement irréversible sur PDF, Office et images. | Fort | Moyenne | Corpus de fichiers piégés et tests de vérification avant toute promesse publique. |
| Le module `disk-space` limité aux doublons valide le contrat de module sans coupler les autres modules. | Moyen | Forte | Prototype étape 3 : registre, aperçu, annulation, progression. |
| Les bibliothèques retenues (unRAR, 7z, PDF/Office/OCR, crypto) sont compatibles avec un usage commercial. | Fort | Faible à ce stade | Audit de licences et SBOM avant intégration. |

## Décisions

| Date | Décision | Statut | Source |
| --- | --- | --- | --- |
| 2026-12-21 | Nom du projet : `commander`. | validée par le propriétaire | message « nom du projet : commander » |
| 2026-12-21 | Décision 1 — V1 = noyau + 8 modules Windows, sans moteur d'automatisation, multi-postes ou paiement in-app ; le contrat déclare les actions d'automatisation ; livraison interne par tranches (S0 = noyau + registre + 2 modules pilotes, S1 = les 6 autres). | validée par le propriétaire | décisions `owner-delegated` du 2026-12-21, validées par « validé » |
| 2026-12-21 | Décision 2 — Gratuité de lancement de 12 mois à compter du lancement public, puis freemium : base gratuite (dont les 8 modules V1), Pro payant pour l'automatisation avancée, Team payant pour le multi-postes. Pro = licence perpétuelle par poste, achat unique, clé signée vérifiable hors-ligne, 12 mois de mises à jour incluses, sans compte obligatoire. Team = abonnement annuel à contractualiser avant la V3. | validée par le propriétaire | idem |
| 2026-12-21 | Décision 3 — Distribution Windows directe : site officiel, installateur par utilisateur sans UAC, mises à jour signées et vérifiées ; Microsoft Store différé ; cible initiale Windows 11 x64, Windows 10 22H2 en compatibilité best-effort, ARM64 hors V1. | validée par le propriétaire | idem |
| 2026-12-21 | Décision 4 — Modules V1 intégrés uniquement, compilés et signés avec l'application, enregistrés par un registre généré ; aucun chargement de DLL/plugin/code tiers en V1 ; extensions first-party signées après stabilisation du contrat. | validée par le propriétaire | idem |
| 2026-12-21 | Décision 5 — Aucun privilège administrateur en V1 ; installation par utilisateur ; nettoyage limité au profil utilisateur et aux caches connus ; helper administrateur futur non compilé ni livré ; pas d'UAC. | validée par le propriétaire | idem |
| 2026-12-21 | Stack et architecture de l'étape 2 : Flutter + Rust + flutter_rust_bridge + SQLite, contrat de module versionné, registre généré, capacités, noyau propriétaire des opérations destructives, arborescence et frontière FFI décrites ci-dessus. | validée par le propriétaire | message « validé (nom du projet : commander) continue » |
| 2026-12-21 | Configuration Git et reprise : dépôt local créé ici sur `main`, sans remote ; commit/push sur demande explicite uniquement ; `.project-analysis/` versionné ; reprise standard avec alerte. | validée par le propriétaire | réponses au questionnaire de configuration du 2026-12-21 |

## Risques et signaux à surveiller

| Risque ou cause d'échec | Signe précoce observable | Mitigation ou décision |
| --- | --- | --- |
| V1 trop large pour la promesse de confiance | Modules livrés incomplets ou fragiles ; reports en cascade. | Tranches S0/S1 ; critères d'acceptation et tests de refus par module. |
| Monétisation décalée dans le temps | Aucune fonction payante livrée pendant les 12 mois de gratuité. | Faire arriver la première brique Pro (automatisation) dans la fenêtre ; sinon réarbitrer le calendrier. |
| Privilèges et surface IPC | Ajout d'un helper admin ou d'un chargement dynamique avant d'avoir sécurisé le socle. | Aucun admin en V1 ; helper futur minimal ; protocole typé et allowlist. |
| Masquage avant partage non irréversible | Un fichier de test laisse apparaître du texte caché, des métadonnées ou une couche modifiable. | Réécriture complète ou rastérisation contrôlée ; corpus piégé ; limites documentées. |
| Cibles de performance manquées | Démarrage > 2 s ou mémoire > 150 Mo au repos en build release. | Prototype étape 3, mesures réelles, optimisation puis arbitrage documenté. |
| Contrat de module instable | Modifier un module casse un autre module ou le noyau. | API versionnée, registre généré, tests de conformité, aucun import inter-modules. |
| Licences et chaîne d'approvisionnement | Dépendance GPL, obligation unRAR non respectée ou binaire non tracé. | SBOM, `cargo-deny`, audit unRAR, bibliothèques permissives privilégiées, signature des artefacts. |
| Confidentialité vs services en ligne | Appel réseau non documenté ou identifiant machine envoyé. | Seule vérification de mise à jour en V1 (version, OS, architecture, sans identifiant machine), désactivable ; opt-in explicite pour tout service futur. |
| Opérations destructives | Suppression sans quarantaine, faux positif sur les doublons, restauration incomplète. | Aperçu, plan, quarantaine par volume, restauration testée, journal expurgé. |
| Dérive multi-plateformes | Promesse d'équivalence Windows/Android/iOS impossible à tenir. | Matrice de capacités par plateforme ; chaque module déclare ses plateformes. |

## Critères go / pivot / stop

- **Go** : le prototype de l'étape 3 démarre, le module doublons fonctionne via le registre, les tests passent, et les mesures de démarrage, de mémoire et de processeur sont fournies et comparées aux cibles (< 2 s, < 150 Mo, processeur proche de 0 % sans tâche).
- **Pivot** : si les cibles de performance sont manquées après optimisation mesurée, réduire le périmètre V1 ou renégocier les cibles avec le propriétaire ; ne pas masquer l'écart.
- **Stop** : si une opération destructive ne peut pas être rendue sûre, annulable ou auditable, ou si une licence indispensable bloque un usage commercial, arrêter l'implémentation du module concerné et réarbitrer avant de continuer.

## Prochaine étape sûre

Ouvrir une session de code séparée avec le prompt de passage `.project-analysis/prompts/reprise-20261221-0853.md` pour réaliser l'étape 3 : prototype noyau + registre + module doublons, puis mesures. Ne pas passer à l'étape 4 sans validation du propriétaire.

## Journal des mises à jour

- 2026-12-21 — Création : fiche initiale après validation de l'étape 2 et choix du nom `commander`.
