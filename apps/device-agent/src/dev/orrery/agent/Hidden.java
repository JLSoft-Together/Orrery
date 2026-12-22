package dev.orrery.agent;

import android.os.IBinder;
import android.view.Display;

import java.lang.reflect.Field;
import java.lang.reflect.Method;
import java.util.concurrent.ConcurrentHashMap;

final class Hidden {
    private static final ConcurrentHashMap<String, Class<?>> CLASSES = new ConcurrentHashMap<>();
    private static final ConcurrentHashMap<String, Method> METHODS = new ConcurrentHashMap<>();
    private static final ConcurrentHashMap<String, IBinder> SERVICES = new ConcurrentHashMap<>();

    private Hidden() {}

    static Class<?> cls(String name) throws ClassNotFoundException {
        Class<?> c = CLASSES.get(name);
        if (c != null) return c;
        c = Class.forName(name);
        CLASSES.put(name, c);
        return c;
    }

    static Method method(Class<?> c, String name, Class<?>... params) throws NoSuchMethodException {
        StringBuilder key = new StringBuilder(c.getName()).append('#').append(name);
        for (Class<?> p : params) key.append(',').append(p.getName());
        String k = key.toString();
        Method m = METHODS.get(k);
        if (m != null) return m;
        m = c.getDeclaredMethod(name, params);
        m.setAccessible(true);
        METHODS.put(k, m);
        return m;
    }

    static Method method(String cls, String name, Class<?>... params) throws ReflectiveOperationException {
        return method(cls(cls), name, params);
    }

    static Method findByName(Class<?> c, String name, int argc) {
        String k = c.getName() + '#' + name + '/' + argc;
        Method m = METHODS.get(k);
        if (m != null) return m;
        for (Method x : c.getMethods()) {
            if (x.getName().equals(name) && x.getParameterTypes().length == argc) {
                x.setAccessible(true);
                METHODS.put(k, x);
                return x;
            }
        }
        return null;
    }

    static IBinder service(String name) throws ReflectiveOperationException {
        IBinder b = SERVICES.get(name);
        if (b != null && b.isBinderAlive()) return b;
        b = (IBinder) method("android.os.ServiceManager", "getService", String.class).invoke(null, name);
        if (b == null) throw new Frame.Unsupported("service " + name);
        SERVICES.put(name, b);
        return b;
    }

    static Object asInterface(String stub, IBinder binder) throws ReflectiveOperationException {
        return method(stub, "asInterface", IBinder.class).invoke(null, binder);
    }

    static String prop(String key) {
        try {
            Object v = method("android.os.SystemProperties", "get", String.class).invoke(null, key);
            return v == null ? "" : (String) v;
        } catch (ReflectiveOperationException | RuntimeException e) {
            return "";
        }
    }

    static int[] display() {
        int[] out = new int[3];
        try {
            Class<?> g = cls("android.hardware.display.DisplayManagerGlobal");
            Object inst = method(g, "getInstance").invoke(null);
            Object info = method(g, "getDisplayInfo", int.class).invoke(inst, 0);
            if (info == null) return out;
            out[0] = intField(info, "logicalWidth");
            out[1] = intField(info, "logicalHeight");
            out[2] = intField(info, "rotation");
        } catch (ReflectiveOperationException | RuntimeException e) {
            return out;
        }
        return out;
    }

    static boolean interactive() {
        try {
            Object pm = asInterface("android.os.IPowerManager$Stub", service("power"));
            Method m = findByName(cls("android.os.IPowerManager"), "isInteractive", 0);
            Object on = m == null ? null : m.invoke(pm);
            return !(on instanceof Boolean) || (Boolean) on;
        } catch (ReflectiveOperationException | RuntimeException e) {
            return true;
        }
    }

    static boolean screenLit() {
        if (!interactive()) return false;
        try {
            Class<?> g = cls("android.hardware.display.DisplayManagerGlobal");
            Object info = method(g, "getDisplayInfo", int.class).invoke(method(g, "getInstance").invoke(null), 0);
            int state = info == null ? Display.STATE_UNKNOWN : intField(info, "state");
            return state == Display.STATE_UNKNOWN || state == Display.STATE_ON;
        } catch (ReflectiveOperationException | RuntimeException e) {
            return true;
        }
    }

    static int intField(Object o, String name) throws ReflectiveOperationException {
        Field f = o.getClass().getDeclaredField(name);
        f.setAccessible(true);
        return f.getInt(o);
    }
}
