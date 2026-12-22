package dev.orrery.agent;

import android.content.ClipData;
import android.content.ClipDescription;

import java.lang.reflect.InvocationTargetException;
import java.lang.reflect.Method;

final class ClipboardHandler {
    private static final String PKG = "com.android.shell";
    private static final String IFACE = "android.content.IClipboard";

    private static Object service;
    private static Method setM;
    private static Method getM;
    private static Method clearM;

    private ClipboardHandler() {}

    static boolean available() {
        try {
            init();
            return setM != null && getM != null;
        } catch (Throwable t) {
            return false;
        }
    }

    static void handle(int tag, Frame.Reader in, Frame.Writer out) throws Exception {
        init();
        if (tag == Frame.SET_CLIPBOARD) {
            String text = in.str();
            boolean paste = in.bool();
            set(text);
            if (paste) InputHandler.pasteKey();
        } else if (tag == Frame.GET_CLIPBOARD) {
            String t = get();
            out.bool(t != null).str(t == null ? "" : t);
        } else {
            throw new Frame.Unsupported("clipboard tag " + tag);
        }
    }

    private static synchronized void init() throws Exception {
        if (service != null && setM != null) return;
        Object svc = Hidden.asInterface("android.content.IClipboard$Stub", Hidden.service("clipboard"));
        if (svc == null) throw new Frame.Unsupported("clipboard service");
        Class<?> c = Hidden.cls(IFACE);
        Method s = pick(c, "setPrimaryClip");
        Method g = pick(c, "getPrimaryClip");
        if (s == null || g == null) throw new Frame.Unsupported("IClipboard methods");
        clearM = pick(c, "clearPrimaryClip");
        setM = s;
        getM = g;
        service = svc;
    }

    private static Method pick(Class<?> c, String name) {
        Method best = null;
        for (Method m : c.getMethods()) {
            if (!m.getName().equals(name)) continue;
            if (best == null || m.getParameterTypes().length > best.getParameterTypes().length) best = m;
        }
        if (best != null) best.setAccessible(true);
        return best;
    }

    private static Object[] fill(Method m, ClipData clip) {
        Class<?>[] p = m.getParameterTypes();
        Object[] a = new Object[p.length];
        boolean pkgDone = false;
        for (int i = 0; i < p.length; i++) {
            if (p[i] == ClipData.class) {
                a[i] = clip;
            } else if (p[i] == String.class) {
                if (!pkgDone) {
                    a[i] = PKG;
                    pkgDone = true;
                } else {
                    a[i] = null;
                }
            } else if (p[i] == int.class) {
                a[i] = 0;
            } else if (p[i] == boolean.class) {
                a[i] = false;
            } else if (p[i] == long.class) {
                a[i] = 0L;
            }
        }
        return a;
    }

    private static Object call(Method m, ClipData clip) throws Exception {
        try {
            return m.invoke(service, fill(m, clip));
        } catch (InvocationTargetException e) {
            Throwable c = e.getCause();
            throw new Frame.Fail(Frame.E_FAILED, "clipboard " + m.getName() + ": " + (c == null ? e : c));
        } catch (IllegalArgumentException e) {
            throw new Frame.Unsupported("clipboard signature " + m.getName());
        }
    }

    static synchronized void set(String text) throws Exception {
        init();
        call(setM, ClipData.newPlainText("orrery", text));
    }

    static synchronized ClipData getClip() throws Exception {
        init();
        Object r = call(getM, null);
        return r instanceof ClipData ? (ClipData) r : null;
    }

    static synchronized String get() throws Exception {
        ClipData d = getClip();
        if (d == null || d.getItemCount() == 0) return null;
        CharSequence cs = d.getItemAt(0).getText();
        return cs == null ? null : cs.toString();
    }

    static synchronized void restore(ClipData old) throws Exception {
        init();
        if (old != null) {
            call(setM, old);
        } else if (clearM != null) {
            call(clearM, null);
        }
    }

    static boolean isPlain(ClipData d) {
        return d != null && d.getDescription() != null && d.getDescription().hasMimeType(ClipDescription.MIMETYPE_TEXT_PLAIN);
    }
}
