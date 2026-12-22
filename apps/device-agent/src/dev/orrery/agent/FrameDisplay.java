package dev.orrery.agent;

import android.graphics.Rect;
import android.os.Build;
import android.os.IBinder;
import android.view.Surface;

import java.lang.reflect.Method;

final class FrameDisplay {
    private static final String SC = "android.view.SurfaceControl";
    private static final String DM = "android.hardware.display.DisplayManager";

    private FrameDisplay() {}

    static boolean supported() {
        return mirrorMethod() != null || createMethod() != null;
    }

    static Object create(String name, int logicalW, int logicalH, int w, int h, Surface surface) throws Exception {
        Throwable first = null;
        if (Build.VERSION.SDK_INT >= 34) {
            try {
                return createMirror(name, w, h, surface);
            } catch (Throwable t) {
                first = t;
            }
        }
        try {
            return createLegacy(name, logicalW, logicalH, w, h, surface);
        } catch (Throwable t) {
            if (Build.VERSION.SDK_INT < 34) {
                try {
                    return createMirror(name, w, h, surface);
                } catch (Throwable ignored) {
                    first = first == null ? t : first;
                }
            }
            Throwable cause = first != null ? first : t;
            throw new Frame.Unsupported("virtual display: " + cause);
        }
    }

    static void destroy(Object handle) {
        if (handle == null) return;
        try {
            if (handle instanceof IBinder) {
                Hidden.method(SC, "destroyDisplay", IBinder.class).invoke(null, handle);
            } else {
                Method release = handle.getClass().getMethod("release");
                release.invoke(handle);
            }
        } catch (Throwable ignored) {
        }
    }

    private static Method mirrorMethod() {
        if (Build.VERSION.SDK_INT < 34) return null;
        try {
            return Hidden.method(DM, "createVirtualDisplay", String.class, int.class, int.class, int.class, Surface.class);
        } catch (Throwable t) {
            return null;
        }
    }

    private static Method createMethod() {
        try {
            return Hidden.method(SC, "createDisplay", String.class, boolean.class);
        } catch (Throwable t) {
            return null;
        }
    }

    private static Object createMirror(String name, int w, int h, Surface surface) throws Exception {
        Method m = mirrorMethod();
        if (m == null) throw new Frame.Unsupported("createVirtualDisplay");
        Object vd = m.invoke(null, name, w, h, 0, surface);
        if (vd == null) throw new Frame.Unsupported("createVirtualDisplay null");
        return vd;
    }

    private static Object createLegacy(String name, int logicalW, int logicalH, int w, int h, Surface surface)
            throws Exception {
        Method create = createMethod();
        if (create == null) throw new Frame.Unsupported("createDisplay");
        IBinder token = (IBinder) create.invoke(null, name, false);
        if (token == null) throw new Frame.Unsupported("createDisplay null");
        boolean open = false;
        try {
            Hidden.method(SC, "openTransaction").invoke(null);
            open = true;
            Hidden.method(SC, "setDisplaySurface", IBinder.class, Surface.class).invoke(null, token, surface);
            Hidden.method(SC, "setDisplayProjection", IBinder.class, int.class, Rect.class, Rect.class)
                    .invoke(null, token, 0, new Rect(0, 0, logicalW, logicalH), new Rect(0, 0, w, h));
            Hidden.method(SC, "setDisplayLayerStack", IBinder.class, int.class).invoke(null, token, layerStack());
        } catch (Throwable t) {
            closeTransaction(open);
            open = false;
            destroy(token);
            throw t instanceof Exception ? (Exception) t : new RuntimeException(t);
        } finally {
            closeTransaction(open);
        }
        return token;
    }

    private static void closeTransaction(boolean open) {
        if (!open) return;
        try {
            Hidden.method(SC, "closeTransaction").invoke(null);
        } catch (Throwable ignored) {
        }
    }

    private static int layerStack() {
        try {
            Class<?> g = Hidden.cls("android.hardware.display.DisplayManagerGlobal");
            Object inst = Hidden.method(g, "getInstance").invoke(null);
            Object info = Hidden.method(g, "getDisplayInfo", int.class).invoke(inst, 0);
            return info == null ? 0 : Hidden.intField(info, "layerStack");
        } catch (Throwable t) {
            return 0;
        }
    }
}
