package dev.orrery.agent;

import android.os.SystemClock;

final class Lifetime {
    static final long IDLE_EXIT_MS = 600_000L;
    static final long CHECK_EVERY_MS = 15_000L;
    static final long CLEANUP_MAX_MS = 3_000L;

    private static int clients;
    private static long emptySince = SystemClock.elapsedRealtime();
    private static boolean leaving;

    private Lifetime() {}

    static synchronized boolean enter() {
        if (leaving) return false;
        clients++;
        return true;
    }

    static synchronized void exit() {
        clients--;
        if (clients == 0) emptySince = SystemClock.elapsedRealtime();
    }

    private static synchronized boolean expired() {
        if (clients > 0 || SystemClock.elapsedRealtime() - emptySince < IDLE_EXIT_MS) return false;
        leaving = true;
        return true;
    }

    static void watch() {
        Thread t = new Thread(() -> {
            while (!expired()) SystemClock.sleep(CHECK_EVERY_MS);
            AgentLog.w("no client for " + IDLE_EXIT_MS + " ms, exit");
            leave();
        }, "orrery-lifetime");
        t.setDaemon(true);
        t.start();
    }

    static void leave() {
        synchronized (Lifetime.class) {
            leaving = true;
        }
        Thread t = new Thread(() -> {
            DisplayPower.restore();
            UiConn.close();
            FrameReader.shutdown();
        }, "orrery-cleanup");
        t.setDaemon(true);
        t.start();
        try {
            t.join(CLEANUP_MAX_MS);
        } catch (InterruptedException e) {
            Thread.currentThread().interrupt();
        }
        System.exit(0);
    }
}
