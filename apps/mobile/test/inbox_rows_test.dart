import 'package:flutter_test/flutter_test.dart';
import 'package:orrery_remote/remote/chat_protocol.dart';
import 'package:orrery_remote/ui/chat/chat_home_page.dart';
import 'package:orrery_remote/ui/chat/chat_plain.dart';

import 'support/ui_fakes.dart';

void main() {
  group('plainLine', () {
    test('strips emphasis, code, headings, links and bullets', () {
      expect(plainLine('**Done** the `login` fix'), 'Done the login fix');
      expect(
        plainLine('## Plan\n- step one\n- step two'),
        'Plan step one step two',
      );
      expect(
        plainLine('See [the docs](https://x.dev/a) now'),
        'See the docs now',
      );
      expect(plainLine('![shot](a.png) ok'), 'shot ok');
      expect(plainLine('1. first\n2. second'), 'first second');
      expect(plainLine('> quoted *text*'), 'quoted text');
      expect(plainLine('~~old~~ new'), 'old new');
      expect(plainLine('<https://a.dev/x>'), 'https://a.dev/x');
    });

    test('drops code fences but keeps the code text', () {
      expect(
        plainLine('Run:\n```bash\nnpm test\n```\nDone'),
        'Run: npm test Done',
      );
    });

    test('keeps snake_case identifiers, lone stars and math', () {
      expect(plainLine('set max_retry_count to 3'), 'set max_retry_count to 3');
      expect(plainLine('2 * 3 * 4'), '2 * 3 * 4');
      expect(plainLine('_emph_ and file_name.txt'), 'emph and file_name.txt');
    });

    test('collapses whitespace and handles empty', () {
      expect(plainLine('  a \n\n  b\t c  '), 'a b c');
      expect(plainLine(''), '');
      expect(plainLine('**'), '**');
    });

    test('sameName ignores case and padding', () {
      expect(sameName('API', ' api '), isTrue);
      expect(sameName('api', 'api2'), isFalse);
    });
  });

  Harness harness(
    List<Map<String, dynamic>> panes,
    Map<String, ChatLast> last,
  ) {
    final base = view(
      ws: workspace([tab('t1', panes, project: '/work/api')]),
      snapshot: dashboard(),
    );
    return Harness(
      api: FakeMachineApi(),
      viewState: base.copyWith(chatLast: last),
      linkState: linkReady,
    );
  }

  testWidgets('the project is hidden when it repeats the title', (
    tester,
  ) async {
    final h = harness([
      pane('a', title: 'API'),
      pane('b', title: 'dark mode'),
    ], const {});
    await h.pump(tester, const ChatHomePage(machineId: 'm1'));
    expect(find.text('api'), findsOneWidget);
    expect(find.text('API'), findsOneWidget);
    expect(find.text('api'), findsOneWidget);
  });

  testWidgets('the last text has no markdown marks', (tester) async {
    final h = harness(
      [pane('a', title: 'fix login')],
      const {
        'a': ChatLast(
          paneKey: 'a',
          text: '**Done**: see `auth.ts` and [docs](http://x.dev)',
        ),
      },
    );
    await h.pump(tester, const ChatHomePage(machineId: 'm1'));
    expect(find.text('Done: see auth.ts and docs'), findsOneWidget);
    expect(find.textContaining('**'), findsNothing);
  });
}
