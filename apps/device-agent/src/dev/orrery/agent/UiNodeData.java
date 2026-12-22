package dev.orrery.agent;

final class UiNodeData {
    String path = "";
    int index;
    String text = "";
    String resourceId = "";
    String desc = "";
    String cls = "";
    String pkg = "";
    int left;
    int top;
    int right;
    int bottom;
    boolean clickable;
    boolean longClickable;
    boolean checkable;
    boolean checked;
    boolean enabled;
    boolean focused;
    boolean scrollable;
    boolean selected;
    boolean password;
    boolean visible;
    boolean editable;
    boolean focusable;

    boolean interactive() {
        return clickable || longClickable || checkable || scrollable || editable;
    }

    void coveredBy(int l, int t, int r, int b) {
        if (l >= right || r <= left || t >= bottom || b <= top) return;
        if (l <= left && r >= right && b >= bottom && t > top) {
            bottom = t;
            return;
        }
        int x = left + (right - left) / 2;
        int y = top + (bottom - top) / 2;
        if (x >= l && x < r && y >= t && y < b) visible = false;
    }

    void appendJson(StringBuilder sb) {
        sb.append("{\"path\":");
        quote(sb, path);
        sb.append(",\"index\":").append(index & 0xFFFFFFFFL);
        sb.append(",\"text\":");
        quote(sb, text);
        sb.append(",\"resource_id\":");
        quote(sb, resourceId);
        sb.append(",\"desc\":");
        quote(sb, desc);
        sb.append(",\"class\":");
        quote(sb, cls);
        sb.append(",\"package\":");
        quote(sb, pkg);
        sb.append(",\"bounds\":[").append(left).append(',').append(top).append(',')
                .append(right).append(',').append(bottom).append(']');
        flag(sb, "clickable", clickable);
        flag(sb, "long_clickable", longClickable);
        flag(sb, "checkable", checkable);
        flag(sb, "checked", checked);
        flag(sb, "enabled", enabled);
        flag(sb, "focused", focused);
        flag(sb, "scrollable", scrollable);
        flag(sb, "selected", selected);
        flag(sb, "password", password);
        flag(sb, "focusable", focusable);
        sb.append('}');
    }

    private static void flag(StringBuilder sb, String key, boolean v) {
        sb.append(",\"").append(key).append("\":").append(v ? "true" : "false");
    }

    static void quote(StringBuilder sb, String s) {
        sb.append('"');
        for (int i = 0, n = s.length(); i < n; i++) {
            char c = s.charAt(i);
            switch (c) {
                case '"':
                    sb.append("\\\"");
                    break;
                case '\\':
                    sb.append("\\\\");
                    break;
                case '\n':
                    sb.append("\\n");
                    break;
                case '\r':
                    sb.append("\\r");
                    break;
                case '\t':
                    sb.append("\\t");
                    break;
                case '\b':
                    sb.append("\\b");
                    break;
                case '\f':
                    sb.append("\\f");
                    break;
                default:
                    if (c < 0x20 || c == 0x2028 || c == 0x2029 || (Character.isSurrogate(c) && !pairAt(s, i))) {
                        hex(sb, Character.isSurrogate(c) && !pairAt(s, i) ? 0xFFFD : c);
                    } else {
                        sb.append(c);
                        if (Character.isHighSurrogate(c)) sb.append(s.charAt(++i));
                    }
            }
        }
        sb.append('"');
    }

    private static boolean pairAt(String s, int i) {
        char c = s.charAt(i);
        return Character.isHighSurrogate(c) && i + 1 < s.length() && Character.isLowSurrogate(s.charAt(i + 1));
    }

    private static void hex(StringBuilder sb, int c) {
        sb.append("\\u");
        String h = Integer.toHexString(c);
        for (int k = h.length(); k < 4; k++) sb.append('0');
        sb.append(h);
    }
}
