import 'package:material_ui/material_ui.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';

import 'src/app.dart';
import 'src/bridge/rust_commander_bridge.dart';
import 'generated/rust/frb_generated.dart';
import 'src/providers.dart';

Future<void> main() async {
  WidgetsFlutterBinding.ensureInitialized();
  try {
    await RustLib.init();
    final bridge = RustCommanderBridge();
    final dataDir = await bridge.defaultDataDir();
    final modules = await bridge.bootstrap(dataDir);
    runApp(
      ProviderScope(
        overrides: [
          bridgeProvider.overrideWithValue(bridge),
          modulesProvider.overrideWithValue(modules),
        ],
        child: const CommanderApp(),
      ),
    );
  } on Object catch (error) {
    runApp(StartupErrorApp(error: error));
  }
}
