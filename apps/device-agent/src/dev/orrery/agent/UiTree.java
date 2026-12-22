package dev.orrery.agent;

import android.app.UiAutomation;
import android.graphics.Rect;
import android.os.SystemClock;
import android.view.accessibility.AccessibilityNodeInfo;
import android.view.accessibility.AccessibilityWindowInfo;

import java.util.ArrayList;
import java.util.List;
import java.util.Locale;

final class UiTree {
    static final int HARD_MAX = 20_000;
    static final int MAX_DEPTH = 256;
    static final long CACHE_MAX_AGE_MS = 10_000L;
    static final int FLAG_VISIBLE_ONLY = 1;
    static final int FLAG_INTERACTIVE_ONLY = 2;

    static final class Snapshot {
        final String pkg;
        final ArrayList<UiNodeData> nodes;
        final long at;
        final long generation;

        Snapshot(String pkg, ArrayList<UiNodeData> nodes, long at, long generation) {
            this.pkg = pkg;
            this.nodes = nodes;
            this.at = at;
            this.generation = generation;
        }
    }

    static final class Result {
        final String pkg;
        final boolean cached;
        final String json;

        Result(String pkg, boolean cached, String json) {
            this.pkg = pkg;
            this.cached = cached;
            this.json = json;
        }
    }

    static final class Selector {
        String text = "";
        String textContains = "";
        String resourceId = "";
        String desc = "";
        String descContains = "";
        String cls = "";
        int clickable = -1;

        boolean empty() {
            return text.isEmpty() && textContains.isEmpty() && resourceId.isEmpty() && desc.isEmpty()
                    && descContains.isEmpty() && cls.isEmpty() && clickable < 0;
        }

        boolean matches(UiNodeData n) {
            if (!text.isEmpty() && !n.text.equals(text)) return false;
            if (!textContains.isEmpty() && !lower(n.text).contains(lower(textContains))) return false;
            if (!resourceId.isEmpty()) {
                int slash = n.resourceId.lastIndexOf('/');
                String tail = slash < 0 ? n.resourceId : n.resourceId.substring(slash + 1);
                if (!n.resourceId.equals(resourceId) && !tail.equals(resourceId)) return false;
            }
            if (!desc.isEmpty() && !n.desc.equals(desc)) return false;
            if (!descContains.isEmpty() && !lower(n.desc).contains(lower(descContains))) return false;
            if (!cls.isEmpty() && !n.cls.equals(cls)) return false;
            if (clickable >= 0 && n.clickable != (clickable != 0)) return false;
            return true;
        }
    }

    private static Snapshot cache;
    private static String cachedJson;
    private static long cachedKey = Long.MIN_VALUE;

    private UiTree() {}

    static synchronized void clear() {
        cache = null;
        cachedJson = null;
        cachedKey = Long.MIN_VALUE;
    }

    static synchronized Result tree(UiAutomation u, int flags, int maxNodes) throws InterruptedException {
        boolean hit = fresh();
        Snapshot s = hit ? cache : capture(u);
        long key = ((long) flags << 32) | (maxNodes & 0xFFFFFFFFL);
        if (hit && cachedJson != null && cachedKey == key) return new Result(s.pkg, true, cachedJson);
        StringBuilder sb = new StringBuilder(Math.max(64, s.nodes.size() * 200)).append('[');
        int limit = maxNodes <= 0 ? Integer.MAX_VALUE : maxNodes;
        int count = 0;
        for (UiNodeData n : s.nodes) {
            if (count >= limit) break;
            if ((flags & FLAG_VISIBLE_ONLY) != 0 && !n.visible) continue;
            if ((flags & FLAG_INTERACTIVE_ONLY) != 0 && !n.interactive()) continue;
            if (count > 0) sb.append(',');
            n.appendJson(sb);
            count++;
        }
        String json = sb.append(']').toString();
        if (s == cache) {
            cachedJson = json;
            cachedKey = key;
        }
        return new Result(s.pkg, hit, json);
    }

    static synchronized String find(UiAutomation u, Selector sel, int limit) throws InterruptedException {
        Snapshot s = fresh() ? cache : capture(u);
        int max = limit <= 0 ? Integer.MAX_VALUE : limit;
        StringBuilder sb = new StringBuilder().append('[');
        int count = 0;
        for (UiNodeData n : s.nodes) {
            if (count >= max) break;
            if (!n.visible || !sel.matches(n)) continue;
            if (count > 0) sb.append(',');
            n.appendJson(sb);
            count++;
        }
        return sb.append(']').toString();
    }

    private static boolean fresh() {
        Snapshot s = cache;
        if (s == null || UiConn.dirty) return false;
        if (s.generation != UiConn.generation) return false;
        return SystemClock.uptimeMillis() - s.at < CACHE_MAX_AGE_MS;
    }

    private static Snapshot capture(UiAutomation u) throws InterruptedException {
        long gen = UiConn.generation;
        for (int attempt = 0; attempt < 3; attempt++) {
            UiConn.dirty = false;
            ArrayList<Rect> keyboards = new ArrayList<>(1);
            AccessibilityNodeInfo root = root(u, keyboards);
            if (root != null) {
                ArrayList<UiNodeData> out = new ArrayList<>(256);
                String pkg;
                try {
                    pkg = str(root.getPackageName());
                    walk(root, "0", 0, 0, out);
                    for (Rect k : keyboards) for (UiNodeData n : out) n.coveredBy(k.left, k.top, k.right, k.bottom);
                } finally {
                    recycle(root);
                }
                Snapshot s = new Snapshot(pkg, out, SystemClock.uptimeMillis(), gen);
                cache = s;
                cachedJson = null;
                cachedKey = Long.MIN_VALUE;
                return s;
            }
            Thread.sleep(50);
        }
        UiConn.dirty = true;
        cache = null;
        cachedJson = null;
        throw new Frame.Fail(Frame.E_FAILED, "no active window");
    }

    private static AccessibilityNodeInfo root(UiAutomation u, ArrayList<Rect> keyboards) {
        AccessibilityNodeInfo root = null;
        try {
            List<AccessibilityWindowInfo> ws = u.getWindows();
            if (ws != null) {
                AccessibilityWindowInfo pick = null;
                for (AccessibilityWindowInfo w : ws) {
                    if (w.isActive() && w.isFocused()) {
                        pick = w;
                        break;
                    }
                }
                if (pick == null) {
                    for (AccessibilityWindowInfo w : ws) {
                        if (w.isActive()) {
                            pick = w;
                            break;
                        }
                    }
                }
                if (pick != null) {
                    root = pick.getRoot();
                    keyboardsOver(pick, ws, keyboards);
                }
                for (AccessibilityWindowInfo w : ws) recycle(w);
            }
        } catch (IllegalStateException e) {
            throw e;
        } catch (RuntimeException ignored) {
            root = null;
        }
        if (root == null) root = u.getRootInActiveWindow();
        return root;
    }

    private static void keyboardsOver(AccessibilityWindowInfo pick, List<AccessibilityWindowInfo> ws, ArrayList<Rect> out) {
        if (pick.getType() == AccessibilityWindowInfo.TYPE_INPUT_METHOD) return;
        Rect own = new Rect();
        pick.getBoundsInScreen(own);
        for (AccessibilityWindowInfo w : ws) {
            if (w.getType() != AccessibilityWindowInfo.TYPE_INPUT_METHOD || w.getLayer() < pick.getLayer()) continue;
            Rect r = new Rect();
            w.getBoundsInScreen(r);
            if (!r.isEmpty() && !r.contains(own)) out.add(r);
        }
    }

    private static void walk(AccessibilityNodeInfo n, String path, int index, int depth, ArrayList<UiNodeData> out) {
        if (out.size() >= HARD_MAX) return;
        out.add(read(n, path, index));
        if (depth >= MAX_DEPTH) return;
        int c = n.getChildCount();
        for (int i = 0; i < c && out.size() < HARD_MAX; i++) {
            AccessibilityNodeInfo ch;
            try {
                ch = n.getChild(i);
            } catch (IllegalStateException e) {
                throw e;
            } catch (RuntimeException e) {
                ch = null;
            }
            if (ch == null) continue;
            try {
                walk(ch, path + '.' + i, i, depth + 1, out);
            } finally {
                recycle(ch);
            }
        }
    }

    private static UiNodeData read(AccessibilityNodeInfo n, String path, int index) {
        UiNodeData d = new UiNodeData();
        d.path = path;
        d.index = index;
        d.text = str(n.getText());
        d.resourceId = str(n.getViewIdResourceName());
        d.desc = str(n.getContentDescription());
        d.cls = str(n.getClassName());
        d.pkg = str(n.getPackageName());
        Rect r = new Rect();
        n.getBoundsInScreen(r);
        d.left = r.left;
        d.top = r.top;
        d.right = r.right;
        d.bottom = r.bottom;
        d.clickable = n.isClickable();
        d.longClickable = n.isLongClickable();
        d.checkable = n.isCheckable();
        d.checked = n.isChecked();
        d.enabled = n.isEnabled();
        d.focused = n.isFocused();
        d.scrollable = n.isScrollable();
        d.selected = n.isSelected();
        d.password = n.isPassword();
        d.visible = n.isVisibleToUser();
        d.editable = n.isEditable();
        d.focusable = n.isFocusable();
        return d;
    }

    @SuppressWarnings("deprecation")
    private static void recycle(AccessibilityNodeInfo n) {
        try {
            n.recycle();
        } catch (RuntimeException ignored) {
        }
    }

    @SuppressWarnings("deprecation")
    private static void recycle(AccessibilityWindowInfo w) {
        try {
            w.recycle();
        } catch (RuntimeException ignored) {
        }
    }

    static String str(CharSequence s) {
        return s == null ? "" : s.toString();
    }

    static String lower(String s) {
        return s.toLowerCase(Locale.ROOT);
    }
}
