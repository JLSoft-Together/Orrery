import '../../app/menu_action.dart';
import '../../push/push_menu.dart';
import '../../remote/chat_protocol.dart';
import '../model/workspace_model.dart';

const int rowMenuMax = 3;

class RowChoice {
  const RowChoice({required this.item, required this.label});

  final RemoteMenuItem item;
  final String label;
}

class RowMenuPlan {
  const RowMenuPlan({required this.menu, required this.choices});

  final RemoteMenu menu;
  final List<RowChoice> choices;

  bool get inline => choices.isNotEmpty;
}

RowMenuPlan? rowMenuPlan(PaneInfo pane) {
  if (pane.rail != RailState.asked || !pane.isTerm) return null;
  final menu = pane.menu;
  if (menu == null || menu.items.isEmpty) return null;
  final simple = !menu.items.any((i) => i.checked != null || i.submit);
  final all = [
    for (final item in menu.items)
      if (menuItemFor(pane, menu.sig, item.index) != null) item,
  ];
  final fits = simple && all.isNotEmpty && all.length <= rowMenuMax;
  final choices = <RowChoice>[];
  if (fits) {
    for (final item in all) {
      final label = cutMenuLabel(item.label);
      if (label.isEmpty) return RowMenuPlan(menu: menu, choices: const []);
      choices.add(RowChoice(item: item, label: label));
    }
  }
  return RowMenuPlan(menu: menu, choices: choices);
}
