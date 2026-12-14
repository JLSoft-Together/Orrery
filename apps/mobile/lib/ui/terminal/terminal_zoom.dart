import 'package:flutter_riverpod/flutter_riverpod.dart';

import '../../remote/secure_kv.dart';

const double terminalUserMaxFont = 28;
const int terminalFontVersion = 1;

String terminalFontKey(String paneKey) =>
    'term.font.v$terminalFontVersion.$paneKey';

double clampTerminalFont(
  double value,
  double min, [
  double max = terminalUserMaxFont,
]) {
  if (value.isNaN) return min;
  if (max < min) return min;
  return value.clamp(min, max).toDouble();
}

double pinchFont(
  double base,
  double startSpan,
  double span,
  double min, [
  double max = terminalUserMaxFont,
]) {
  if (startSpan <= 0 || span <= 0) return clampTerminalFont(base, min, max);
  return clampTerminalFont(base * span / startSpan, min, max);
}

double? parseTerminalFont(String? raw) {
  if (raw == null) return null;
  final value = double.tryParse(raw);
  if (value == null || !value.isFinite || value <= 0) return null;
  return value;
}

class TerminalFontPrefs {
  TerminalFontPrefs(this.kv);

  final SecureKv kv;

  Future<double?> read(String paneKey) async {
    try {
      return parseTerminalFont(await kv.read(terminalFontKey(paneKey)));
    } catch (_) {
      return null;
    }
  }

  Future<void> write(String paneKey, double? font) async {
    try {
      if (font == null) {
        await kv.delete(terminalFontKey(paneKey));
      } else {
        await kv.write(terminalFontKey(paneKey), font.toStringAsFixed(2));
      }
    } catch (_) {}
  }
}

final terminalFontPrefsProvider = Provider<TerminalFontPrefs>(
  (ref) => TerminalFontPrefs(FlutterSecureKv()),
);
