import 'dart:async';
import 'dart:io';

import 'package:cryptography/dart.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:orrery_remote/install/apk_io.dart';
import 'package:orrery_remote/l10n/app_localizations.dart';
import 'package:orrery_remote/ui/theme/orrery_theme.dart';
import 'package:orrery_remote/update/update_panel.dart';
import 'package:orrery_remote/update/update_rules.dart';
import 'package:orrery_remote/update/update_source.dart';

final List<int> bytes = List.generate(3000, (i) => i % 251);

String shaOf(List<int> data) => const DartSha256()
    .hashSync(data)
    .bytes
    .map((b) => b.toRadixString(16).padLeft(2, '0'))
    .join();

class FakeSource implements ApkSource {
  FakeSource(this.status, this.data);

  final int status;
  final List<int> data;
  final List<Uri> opened = [];

  @override
  Future<ApkResponse> open(Uri url) async {
    opened.add(url);
    return ApkResponse(
      status: status,
      length: data.length,
      body: Stream.value(data),
    );
  }

  @override
  void close() {}
}

class FakeInstaller implements ApkInstaller {
  FakeInstaller({this.allowed = true});

  bool allowed;
  final List<String> installed = [];

  @override
  Future<bool> canInstall() async => allowed;

  @override
  Future<void> openSettings() async {}

  @override
  Future<int?> freeBytes(String path) async => null;

  @override
  Future<InstallStart> install(String path) async {
    installed.add(path);
    return InstallStart.started;
  }
}

ReleaseInfo release({String? sha}) => ReleaseInfo(
  version: '4.2.0',
  notes: '',
  page: Uri.parse(updatePageUrl),
  apk: ReleaseApk(
    name: 'Orrery-Remote-4.2.0.apk',
    size: bytes.length,
    url: Uri.parse('https://github.com/x/y/releases/download/v4.2.0/a.apk'),
    sha256: sha ?? shaOf(bytes),
  ),
);

Future<void> pump(
  WidgetTester t,
  ReleaseInfo info,
  FakeSource source,
  FakeInstaller installer,
  Directory dir,
) => t.pumpWidget(
  MaterialApp(
    localizationsDelegates: AppLocalizations.localizationsDelegates,
    supportedLocales: AppLocalizations.supportedLocales,
    locale: const Locale('vi'),
    theme: buildOrreryTheme(RemoteTheme.fallback, Brightness.light),
    home: Scaffold(
      body: UpdateInstallPanel(
        release: info,
        source: source,
        installer: installer,
        dir: dir,
      ),
    ),
  ),
);

void main() {
  late Directory dir;

  setUp(() => dir = Directory.systemTemp.createTempSync('upd_panel'));
  tearDown(() => dir.deleteSync(recursive: true));

  test('offerOf maps the release asset', () {
    final offer = offerOf(release());
    expect(offer.urls.single.host, 'github.com');
    expect(offer.size, bytes.length);
    expect(offer.sha256, shaOf(bytes));
    expect(offer.variant, '4.2.0');
    expect(offer.expiredAt(DateTime.now()), isFalse);
  });

  test('the redirect source refuses hosts outside GitHub', () async {
    final source = RedirectApkSource();
    await expectLater(
      source.open(Uri.parse('https://evil.example/a.apk')),
      throwsA(isA<HttpException>()),
    );
    source.close();
  });

  testWidgets('verified download opens the installer', (t) async {
    final source = FakeSource(200, bytes);
    final installer = FakeInstaller();
    await t.runAsync(() async {
      await pump(t, release(), source, installer, dir);
      await t.tap(find.byKey(const ValueKey('upd-install')));
      await Future<void>.delayed(const Duration(milliseconds: 300));
    });
    await t.pump();
    expect(source.opened.single.host, 'github.com');
    expect(installer.installed, hasLength(1));
    expect(
      find.text('Đã mở trình cài. Xác nhận ở đó để hoàn tất.'),
      findsOneWidget,
    );
  });

  testWidgets('wrong checksum is refused and can retry', (t) async {
    final source = FakeSource(200, bytes);
    final installer = FakeInstaller();
    await t.runAsync(() async {
      await pump(t, release(sha: 'b' * 64), source, installer, dir);
      await t.tap(find.byKey(const ValueKey('upd-install')));
      await Future<void>.delayed(const Duration(milliseconds: 300));
    });
    await t.pump();
    expect(installer.installed, isEmpty);
    expect(find.byKey(const ValueKey('upd-install')), findsOneWidget);
    expect(find.byKey(const ValueKey('upd-status')), findsOneWidget);
  });

  testWidgets('missing install permission shows the settings button', (
    t,
  ) async {
    final installer = FakeInstaller(allowed: false);
    await t.runAsync(() async {
      await pump(t, release(), FakeSource(200, bytes), installer, dir);
      await t.tap(find.byKey(const ValueKey('upd-install')));
      await Future<void>.delayed(const Duration(milliseconds: 100));
    });
    await t.pump();
    expect(find.byKey(const ValueKey('upd-settings')), findsOneWidget);
    expect(installer.installed, isEmpty);
  });

  testWidgets('http 404 reports a network error', (t) async {
    await t.runAsync(() async {
      await pump(t, release(), FakeSource(404, const []), FakeInstaller(), dir);
      await t.tap(find.byKey(const ValueKey('upd-install')));
      await Future<void>.delayed(const Duration(milliseconds: 100));
    });
    await t.pump();
    expect(find.text('Không tải được từ GitHub. Thử lại.'), findsOneWidget);
  });
}
