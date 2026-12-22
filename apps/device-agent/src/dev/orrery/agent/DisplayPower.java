package dev.orrery.agent;

import android.os.Build;
import android.os.IBinder;

import java.lang.reflect.InvocationTargetException;
import java.lang.reflect.Method;
import java.util.ArrayList;
import java.util.List;

final class DisplayPower {
    static final int MODE_OFF = 0;
    static final int MODE_NORMAL = 2;

    private static final int STATE_OFF = 1;
    private static final int STATE_ON = 2;
    private static final int DEFAULT_DISPLAY = 0;
    private static final String SURFACE_CONTROL = "android.view.SurfaceControl";
    private static final String DISPLAY_CONTROL = "com.android.server.display.DisplayControl";
    private static final String DISPLAY_MANAGER = "android.hardware.display.IDisplayManager";

    private static boolean resolved;
    private static boolean turnedOff;
    private static Method setPower;
    private static Method physicalIds;
    private static Method physicalToken;
    private static Method internalToken;
    private static Method builtInToken;
    private static Object displayManager;
    private static Method requestPower;

    private DisplayPower() {}

    static void handle(int tag, Frame.Reader in, Frame.Writer out) {
        if (tag != Frame.DISPLAY_POWER) throw new Frame.Unsupported("display tag " + tag);
        int mode = in.u8();
        if (mode != MODE_OFF && mode != MODE_NORMAL) throw new Frame.Fail(Frame.E_BAD_FRAME, "display power mode " + mode);
        set(mode);
    }

    private static synchronized void set(int mode) {
        if (mode == MODE_OFF) turnedOff = true;
        apply(mode);
        turnedOff = mode == MODE_OFF;
    }

    static synchronized void restore() {
        if (!turnedOff) return;
        turnedOff = false;
        if (!Hidden.interactive()) return;
        try {
            apply(MODE_NORMAL);
        } catch (RuntimeException e) {
            AgentLog.w("display power: restore failed: " + e);
        }
    }

    private static void apply(int mode) {
        resolve();
        List<IBinder> tokens = setPower == null ? java.util.Collections.<IBinder>emptyList() : tokens();
        if (tokens.isEmpty()) {
            if (requestPower != null && request(mode)) return;
            throw new Frame.Unsupported(setPower == null ? "SurfaceControl.setDisplayPowerMode" : "physical display token");
        }
        int ok = 0;
        for (IBinder t : tokens) {
            try {
                setPower.invoke(null, t, mode);
                ok++;
            } catch (ReflectiveOperationException | RuntimeException e) {
                AgentLog.w("display power " + mode + " failed on token: " + cause(e));
            }
        }
        if (ok > 0) return;
        if (requestPower != null && request(mode)) return;
        throw new Frame.Fail(Frame.E_FAILED, "setDisplayPowerMode failed on " + tokens.size() + " display(s)");
    }

    private static void resolve() {
        if (resolved) return;
        if (Build.VERSION.SDK_INT >= 35) resolveRequest();
        setPower = optional(SURFACE_CONTROL, "setDisplayPowerMode", IBinder.class, int.class);
        physicalIds = optional(SURFACE_CONTROL, "getPhysicalDisplayIds");
        physicalToken = optional(SURFACE_CONTROL, "getPhysicalDisplayToken", long.class);
        if ((physicalIds == null || physicalToken == null) && Build.VERSION.SDK_INT >= 34) {
            Class<?> dc = displayControl();
            if (dc != null) {
                physicalIds = optional(dc, "getPhysicalDisplayIds");
                physicalToken = optional(dc, "getPhysicalDisplayToken", long.class);
            }
        }
        internalToken = optional(SURFACE_CONTROL, "getInternalDisplayToken");
        if (internalToken == null) builtInToken = optional(SURFACE_CONTROL, "getBuiltInDisplay", int.class);
        resolved = setPower != null || requestPower != null;
        if (!resolved) AgentLog.w("display power: no usable API on sdk " + Build.VERSION.SDK_INT);
    }

    private static void resolveRequest() {
        try {
            Object dm = Hidden.asInterface(DISPLAY_MANAGER + "$Stub", Hidden.service("display"));
            Method m = dm == null ? null : Hidden.findByName(Hidden.cls(DISPLAY_MANAGER), "requestDisplayPower", 2);
            if (m == null) return;
            Class<?>[] p = m.getParameterTypes();
            if (p[0] != int.class || (p[1] != boolean.class && p[1] != int.class)) {
                AgentLog.w("display power: requestDisplayPower has unknown params");
                return;
            }
            displayManager = dm;
            requestPower = m;
        } catch (ReflectiveOperationException | RuntimeException e) {
            AgentLog.w("display power: IDisplayManager unavailable: " + cause(e));
        }
    }

    private static boolean request(int mode) {
        boolean on = mode == MODE_NORMAL;
        Object arg = requestPower.getParameterTypes()[1] == boolean.class ? (Object) on : (Object) (on ? STATE_ON : STATE_OFF);
        try {
            Object r = requestPower.invoke(displayManager, DEFAULT_DISPLAY, arg);
            if (r instanceof Boolean && !((Boolean) r)) {
                AgentLog.w("display power: requestDisplayPower(" + on + ") returned false");
                return false;
            }
            return true;
        } catch (ReflectiveOperationException | RuntimeException e) {
            AgentLog.w("display power: requestDisplayPower(" + on + ") failed: " + cause(e));
            return false;
        }
    }

    private static Class<?> displayControl() {
        try {
            return Hidden.cls(DISPLAY_CONTROL);
        } catch (ClassNotFoundException ignored) {
            AgentLog.w("display power: DisplayControl not on classpath, loading from system server");
        }
        String cp = System.getenv("SYSTEMSERVERCLASSPATH");
        if (cp == null || cp.isEmpty()) {
            AgentLog.w("display power: SYSTEMSERVERCLASSPATH empty");
            return null;
        }
        try {
            Method create = Hidden.method("com.android.internal.os.ClassLoaderFactory", "createClassLoader",
                    String.class, String.class, String.class, ClassLoader.class, int.class, boolean.class, String.class);
            ClassLoader loader = (ClassLoader) create.invoke(null, cp, null, null, DisplayPower.class.getClassLoader(), 0, true, null);
            if (loader == null) return null;
            Class<?> dc = loader.loadClass(DISPLAY_CONTROL);
            Hidden.method(Runtime.class, "loadLibrary0", Class.class, String.class).invoke(Runtime.getRuntime(), dc, "android_servers");
            return dc;
        } catch (ReflectiveOperationException | RuntimeException | LinkageError e) {
            AgentLog.w("display power: load DisplayControl failed: " + cause(e));
            return null;
        }
    }

    private static List<IBinder> tokens() {
        List<IBinder> out = new ArrayList<>();
        if (physicalIds != null && physicalToken != null) {
            try {
                long[] ids = (long[]) physicalIds.invoke(null);
                if (ids != null) {
                    for (long id : ids) {
                        IBinder t = (IBinder) physicalToken.invoke(null, id);
                        if (t != null) out.add(t);
                    }
                }
            } catch (ReflectiveOperationException | RuntimeException e) {
                AgentLog.w("display power: physical display ids failed: " + cause(e));
            }
        }
        if (!out.isEmpty()) return out;
        IBinder single = single();
        if (single != null) out.add(single);
        return out;
    }

    private static IBinder single() {
        try {
            if (internalToken != null) return (IBinder) internalToken.invoke(null);
            if (builtInToken != null) return (IBinder) builtInToken.invoke(null, DEFAULT_DISPLAY);
        } catch (ReflectiveOperationException | RuntimeException e) {
            AgentLog.w("display power: internal display token failed: " + cause(e));
        }
        return null;
    }

    private static Method optional(String cls, String name, Class<?>... params) {
        try {
            return optional(Hidden.cls(cls), name, params);
        } catch (ClassNotFoundException | LinkageError e) {
            return null;
        }
    }

    private static Method optional(Class<?> c, String name, Class<?>... params) {
        try {
            return Hidden.method(c, name, params);
        } catch (NoSuchMethodException | RuntimeException | LinkageError e) {
            return null;
        }
    }

    private static String cause(Throwable e) {
        Throwable c = e instanceof InvocationTargetException && e.getCause() != null ? e.getCause() : e;
        return String.valueOf(c);
    }
}
