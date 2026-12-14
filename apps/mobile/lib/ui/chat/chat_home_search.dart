import 'package:flutter/material.dart';

import '../theme/orrery_shape.dart';
import '../widgets/common.dart';

const int inboxSearchMin = 8;
const double inboxSearchHeight = 56;

bool showInboxSearch(int total, String query) =>
    total > inboxSearchMin || query.trim().isNotEmpty;

class InboxSearchField extends StatelessWidget {
  const InboxSearchField({
    super.key,
    required this.controller,
    required this.onChanged,
  });

  final TextEditingController controller;
  final ValueChanged<String> onChanged;

  @override
  Widget build(BuildContext context) {
    final c = context.orrery;
    return SizedBox(
      height: inboxSearchHeight,
      child: Padding(
        padding: const EdgeInsets.only(bottom: 8),
        child: TextField(
          key: const ValueKey('home-search-input'),
          controller: controller,
          onChanged: onChanged,
          textInputAction: TextInputAction.search,
          decoration: InputDecoration(
            hintText: context.l10n.chatSearchHint,
            prefixIcon: const Icon(Icons.search_rounded, size: 20),
            filled: true,
            fillColor: c.raised,
            contentPadding: EdgeInsets.zero,
            border: OutlineInputBorder(
              borderRadius: BorderRadius.circular(24),
              borderSide: BorderSide.none,
            ),
          ),
        ),
      ),
    );
  }
}
