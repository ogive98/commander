import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:go_router/go_router.dart';

import 'bridge/commander_bridge.dart';
import 'features/disk_space/duplicates_page.dart';
import 'features/errors/error_pages.dart';
import 'features/modules/modules_page.dart';
import 'models/models.dart';

final bridgeProvider = Provider<CommanderBridge>((ref) {
  throw UnimplementedError('CommanderBridge must be overridden at startup');
});

final modulesProvider = Provider<List<ModuleInfo>>((ref) {
  throw UnimplementedError('modules must be overridden after bootstrap');
});

final updateStatusProvider = FutureProvider<UpdateStatusInfo>((ref) {
  return ref.watch(bridgeProvider).updateCheck();
});

const diskSpaceModuleId = 'disk-space';

GoRouter createRouter(List<ModuleInfo> modules) {
  return GoRouter(
    initialLocation: '/',
    routes: [
      GoRoute(path: '/', builder: (context, state) => const ModulesPage()),
      for (final module in modules)
        GoRoute(
          path: module.route,
          builder: (context, state) => module.id == diskSpaceModuleId
              ? DuplicatesPage(module: module)
              : ModuleUnavailablePage(module: module),
        ),
    ],
    errorBuilder: (context, state) =>
        NotFoundPage(location: state.uri.toString()),
  );
}

final routerProvider = Provider<GoRouter>((ref) {
  final router = createRouter(ref.watch(modulesProvider));
  ref.onDispose(router.dispose);
  return router;
});
