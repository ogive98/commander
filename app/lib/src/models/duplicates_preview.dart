import 'dart:convert';

class DuplicateGroupView {
  const DuplicateGroupView({
    required this.sizeBytes,
    required this.hash,
    required this.reclaimableBytes,
    required this.files,
  });

  final int sizeBytes;
  final String hash;
  final int reclaimableBytes;
  final List<String> files;

  factory DuplicateGroupView.fromJson(Map<String, dynamic> json) {
    return DuplicateGroupView(
      sizeBytes: (json['size_bytes'] as num).toInt(),
      hash: json['hash'] as String,
      reclaimableBytes: (json['reclaimable_bytes'] as num).toInt(),
      files: (json['files'] as List<dynamic>).cast<String>(),
    );
  }
}

class DuplicatesPreviewView {
  const DuplicatesPreviewView({
    required this.scannedFiles,
    required this.scannedBytes,
    required this.candidateGroups,
    required this.hashedFiles,
    required this.skippedFiles,
    required this.duplicateGroups,
    required this.duplicateFiles,
    required this.reclaimableBytes,
    required this.groups,
  });

  final int scannedFiles;
  final int scannedBytes;
  final int candidateGroups;
  final int hashedFiles;
  final int skippedFiles;
  final int duplicateGroups;
  final int duplicateFiles;
  final int reclaimableBytes;
  final List<DuplicateGroupView> groups;

  factory DuplicatesPreviewView.fromJson(Map<String, dynamic> json) {
    final rawGroups = json['groups'];
    return DuplicatesPreviewView(
      scannedFiles: (json['scanned_files'] as num).toInt(),
      scannedBytes: (json['scanned_bytes'] as num).toInt(),
      candidateGroups: (json['candidate_groups'] as num).toInt(),
      hashedFiles: (json['hashed_files'] as num).toInt(),
      skippedFiles: (json['skipped_files'] as num).toInt(),
      duplicateGroups: (json['duplicate_groups'] as num).toInt(),
      duplicateFiles: (json['duplicate_files'] as num).toInt(),
      reclaimableBytes: (json['reclaimable_bytes'] as num).toInt(),
      groups: rawGroups is List
          ? rawGroups
                .whereType<Map<String, dynamic>>()
                .map(DuplicateGroupView.fromJson)
                .toList(growable: false)
          : const [],
    );
  }

  static DuplicatesPreviewView? tryParse(String? text) {
    if (text == null || text.isEmpty) return null;
    try {
      final decoded = jsonDecode(text);
      if (decoded is Map<String, dynamic>) {
        return DuplicatesPreviewView.fromJson(decoded);
      }
    } on Object {
      return null;
    }
    return null;
  }
}
