import 'package:commander/src/models/duplicates_preview.dart';
import 'package:flutter_test/flutter_test.dart';

void main() {
  test('parses a duplicates preview payload', () {
    final preview = DuplicatesPreviewView.tryParse('''
      {
        "module": "disk-space",
        "kind": "duplicates_preview",
        "scanned_files": 5,
        "scanned_bytes": 48,
        "candidate_groups": 1,
        "hashed_files": 3,
        "skipped_files": 0,
        "duplicate_groups": 1,
        "duplicate_files": 2,
        "reclaimable_bytes": 17,
        "groups": [
          {
            "size_bytes": 17,
            "hash": "abc123",
            "reclaimable_bytes": 17,
            "files": ["kept/a.bin", "kept/b.bin"]
          }
        ]
      }
    ''');
    expect(preview, isNotNull);
    expect(preview!.scannedFiles, 5);
    expect(preview.hashedFiles, 3);
    expect(preview.duplicateGroups, 1);
    expect(preview.duplicateFiles, 2);
    expect(preview.reclaimableBytes, 17);
    expect(preview.groups, hasLength(1));
    expect(preview.groups.first.sizeBytes, 17);
    expect(preview.groups.first.hash, 'abc123');
    expect(preview.groups.first.files, ['kept/a.bin', 'kept/b.bin']);
  });

  test('rejects empty, invalid or incomplete payloads', () {
    expect(DuplicatesPreviewView.tryParse(null), isNull);
    expect(DuplicatesPreviewView.tryParse(''), isNull);
    expect(DuplicatesPreviewView.tryParse('not json'), isNull);
    expect(DuplicatesPreviewView.tryParse('[]'), isNull);
    expect(DuplicatesPreviewView.tryParse('{"scanned_files": 1}'), isNull);
  });
}
