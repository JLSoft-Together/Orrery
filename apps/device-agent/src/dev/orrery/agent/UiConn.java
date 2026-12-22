package dev.orrery.agent;

import android.accessibilityservice.AccessibilityServiceInfo;
import android.app.UiAutomation;
import android.content.Context;
import android.content.ContextWrapper;
import android.os.HandlerThread;
import android.os.Looper;
import android.os.SystemClock;
import android.view.accessibility.AccessibilityEvent;

import java.lang.reflect.Constructor;
import java.lang.reflect.InvocationTargetException;
import java.lang.reflect.Method;
import java.util.concurrent.Executors;
import java.util.concurrent.ScheduledExecutorService;
import java.util.concurrent.ScheduledFuture;
import java.util.concurrent.TimeUnit;
import java.util.concurrent.locks.ReentrantLock;

final class UiConn {
    static final long IDLE_CLOSE_MS = 15_000L;
    static final long REAP_EVERY_MS = 5_000L;
    static final int FLAG_DONT_SUPPRESS_ACCESSIBILITY_SERVICES = 1;
    static final int DIRTY_TYPES = AccessibilityEvent.TYPE_WINDOW_STATE_CHANGED
            | AccessibilityEvent.TYPE_WINDOW_CONTENT_CHANGED
            | AccessibilityEvent.TYPE_VIEW_SCROLLED
            | AccessibilityEvent.TYPE_VIEW_TEXT_CHANGED
            | AccessibilityEvent.TYPE_VIEW_CLICKED
            | AccessibilityEvent.TYPE_VIEW_SELECTED
            | AccessibilityEvent.TYPE_WINDOWS_CHANGED;

    interface Fn<T> {
        T apply(UiAutomation u) throws Exception;
    }

    private static final ReentrantLock LOCK = new ReentrantLock();
    private static HandlerThread thread;
    private static UiAutomation ui;
    private static ScheduledExecutorService reaper;
    private static ScheduledFuture<?> reapTask;

    static volatile boolean dirty = true;
    static volatile long lastEvent;
    static volatile long lastUse;
    static volatile long generation;

    private UiConn() {}

    static boolean available() {
        try {
            Hidden.cls("android.app.UiAutomationConnection");
            return ctor(Looper.class) != null || ctor(Context.class) != null;
        } catch (ReflectiveOperationException | RuntimeException | LinkageError e) {
            return false;
        }
    }

    static <T> T with(Fn<T> fn) throws Exception {
        LOCK.lock();
        try {
            lastUse = SystemClock.uptimeMillis();
            UiAutomation u = ensureLocked();
            try {
                return fn.apply(u);
            } catch (IllegalStateException e) {
                closeLocked();
                u = ensureLocked();
                try {
                    return fn.apply(u);
                } catch (IllegalStateException again) {
                    closeLocked();
                    throw new Frame.Unsupported("ui: " + again.getMessage());
                }
            }
        } finally {
            lastUse = SystemClock.uptimeMillis();
            LOCK.unlock();
        }
    }

    static boolean waitIdle(int idleMs, int timeoutMs) throws Exception {
        final long idle = Math.max(0, Math.min(idleMs, 60_000));
        final long timeout = Math.max(0, Math.min(timeoutMs, 60_000));
        return with(u -> {
            long start = SystemClock.uptimeMillis();
            while (true) {
                long now = SystemClock.uptimeMillis();
                long quiet = now - lastEvent;
                if (quiet >= idle) return true;
                long left = timeout - (now - start);
                if (left <= 0) return false;
                long nap = Math.min(idle - quiet, left);
                Thread.sleep(Math.max(1, Math.min(nap, 50)));
            }
        });
    }

    static void close() {
        LOCK.lock();
        try {
            closeLocked();
        } finally {
            LOCK.unlock();
        }
    }

    private static UiAutomation ensureLocked() {
        if (ui != null) return ui;
        HandlerThread t = new HandlerThread("orrery-uiautomation");
        t.start();
        UiAutomation u = null;
        try {
            Object conn = newConnection();
            u = construct(t.getLooper(), conn);
            connect(u);
            configure(u);
            u.setOnAccessibilityEventListener(UiConn::onEvent);
        } catch (Frame.Fail f) {
            abandon(u, t);
            throw f;
        } catch (InvocationTargetException e) {
            abandon(u, t);
            Throwable c = e.getCause() == null ? e : e.getCause();
            throw new Frame.Unsupported("ui connect: " + c);
        } catch (ReflectiveOperationException | RuntimeException | LinkageError e) {
            abandon(u, t);
            throw new Frame.Unsupported("ui connect: " + e);
        }
        thread = t;
        ui = u;
        dirty = true;
        generation++;
        lastEvent = SystemClock.uptimeMillis();
        scheduleReap();
        return u;
    }

    private static Object newConnection() throws ReflectiveOperationException {
        Constructor<?> c = Hidden.cls("android.app.UiAutomationConnection").getDeclaredConstructor();
        c.setAccessible(true);
        return c.newInstance();
    }

    private static Constructor<?> ctor(Class<?> first) {
        for (Constructor<?> c : UiAutomation.class.getDeclaredConstructors()) {
            Class<?>[] p = c.getParameterTypes();
            if (p.length == 2 && p[0] == first && "android.app.IUiAutomationConnection".equals(p[1].getName())) {
                c.setAccessible(true);
                return c;
            }
        }
        return null;
    }

    private static UiAutomation construct(Looper looper, Object conn) throws ReflectiveOperationException {
        Constructor<?> byLooper = ctor(Looper.class);
        if (byLooper != null) return (UiAutomation) byLooper.newInstance(looper, conn);
        Constructor<?> byContext = ctor(Context.class);
        if (byContext == null) throw new Frame.Unsupported("ui: no UiAutomation constructor");
        Context ctx = new ContextWrapper(systemContext()) {
            @Override
            public Looper getMainLooper() {
                return looper;
            }
        };
        return (UiAutomation) byContext.newInstance(ctx, conn);
    }

    private static Context systemContext() throws ReflectiveOperationException {
        Class<?> at = Hidden.cls("android.app.ActivityThread");
        Object cur = Hidden.method(at, "currentActivityThread").invoke(null);
        if (cur == null) cur = Hidden.method(at, "systemMain").invoke(null);
        Object ctx = Hidden.method(at, "getSystemContext").invoke(cur);
        if (ctx == null) throw new Frame.Unsupported("ui: no system context");
        return (Context) ctx;
    }

    private static void connect(UiAutomation u) throws ReflectiveOperationException {
        Method m;
        try {
            m = Hidden.method(UiAutomation.class, "connect", int.class);
        } catch (NoSuchMethodException e) {
            Hidden.method(UiAutomation.class, "connect").invoke(u);
            return;
        }
        m.invoke(u, FLAG_DONT_SUPPRESS_ACCESSIBILITY_SERVICES);
    }

    private static void configure(UiAutomation u) {
        AccessibilityServiceInfo info = u.getServiceInfo();
        if (info == null) return;
        info.flags |= AccessibilityServiceInfo.FLAG_RETRIEVE_INTERACTIVE_WINDOWS
                | AccessibilityServiceInfo.FLAG_REPORT_VIEW_IDS
                | AccessibilityServiceInfo.FLAG_INCLUDE_NOT_IMPORTANT_VIEWS;
        info.eventTypes = AccessibilityEvent.TYPES_ALL_MASK;
        u.setServiceInfo(info);
    }

    private static void onEvent(AccessibilityEvent e) {
        lastEvent = SystemClock.uptimeMillis();
        if (e != null && (e.getEventType() & DIRTY_TYPES) != 0) dirty = true;
    }

    private static void disconnect(UiAutomation u) {
        if (u == null) return;
        try {
            u.setOnAccessibilityEventListener(null);
        } catch (RuntimeException ignored) {
        }
        try {
            Hidden.method(UiAutomation.class, "disconnect").invoke(u);
        } catch (ReflectiveOperationException | RuntimeException ignored) {
        }
    }

    private static void abandon(UiAutomation u, HandlerThread t) {
        disconnect(u);
        t.quitSafely();
    }

    private static void closeLocked() {
        UiAutomation u = ui;
        HandlerThread t = thread;
        ui = null;
        thread = null;
        dirty = true;
        generation++;
        UiTree.clear();
        disconnect(u);
        if (t != null) t.quitSafely();
        if (reapTask != null) {
            reapTask.cancel(false);
            reapTask = null;
        }
    }

    private static void scheduleReap() {
        if (reaper == null) {
            reaper = Executors.newSingleThreadScheduledExecutor(r -> {
                Thread x = new Thread(r, "orrery-ui-reaper");
                x.setDaemon(true);
                return x;
            });
        }
        if (reapTask != null) reapTask.cancel(false);
        reapTask = reaper.scheduleWithFixedDelay(UiConn::reap, REAP_EVERY_MS, REAP_EVERY_MS, TimeUnit.MILLISECONDS);
    }

    private static void reap() {
        if (!LOCK.tryLock()) return;
        try {
            if (ui != null && SystemClock.uptimeMillis() - lastUse >= IDLE_CLOSE_MS) closeLocked();
        } catch (RuntimeException ignored) {
        } finally {
            LOCK.unlock();
        }
    }
}
