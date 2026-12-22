package dev.orrery.agent;

import android.graphics.PixelFormat;
import android.media.Image;
import android.media.ImageReader;
import android.os.Handler;
import android.os.HandlerThread;
import android.os.SystemClock;

import java.nio.ByteBuffer;

final class FrameReader {
    static final long IDLE_MS = 60_000L;
    static final long FIRST_FRAME_MS = 1_500L;
    static final long NO_FRAME_REST_MS = 10_000L;

    static final class Snapshot {
        final int w;
        final int h;
        final byte[] rgba;

        Snapshot(int w, int h, byte[] rgba) {
            this.w = w;
            this.h = h;
            this.rgba = rgba;
        }
    }

    private static final Object STATE = new Object();
    private static final Object PIXELS = new Object();
    private static final Runnable IDLE = FrameReader::idleCheck;

    private static HandlerThread thread;
    private static Handler handler;
    private static volatile ImageReader reader;
    private static Object display;
    private static int keyW;
    private static int keyH;
    private static int keyRot;
    private static int outW;
    private static int outH;
    private static volatile long lastUse;

    private static byte[] latest;
    private static byte[] spare;
    private static int latestW;
    private static int latestH;
    private static int generation;
    private static long noFrameAt = -NO_FRAME_REST_MS;
    private static byte[] copy;

    private FrameReader() {}

    static Snapshot grab(int logicalW, int logicalH, int rot, int w, int h) throws Exception {
        int gen;
        synchronized (STATE) {
            lastUse = SystemClock.uptimeMillis();
            boolean same = reader != null && keyW == logicalW && keyH == logicalH && keyRot == rot;
            boolean stale;
            synchronized (PIXELS) {
                stale = same && latest == null;
                if ((!same || stale) && SystemClock.uptimeMillis() - noFrameAt < NO_FRAME_REST_MS) return null;
            }
            if (stale) AgentLog.w("frame display stale, reopen " + w + "x" + h);
            if (!same || stale || w > outW || h > outH) {
                release();
                open(logicalW, logicalH, rot, w, h);
            }
            gen = generation;
        }
        synchronized (PIXELS) {
            long deadline = SystemClock.uptimeMillis() + FIRST_FRAME_MS;
            while (latest == null && generation == gen) {
                long left = deadline - SystemClock.uptimeMillis();
                if (left <= 0) {
                    noFrameAt = SystemClock.uptimeMillis();
                    AgentLog.w("frame first image timeout " + FIRST_FRAME_MS + " ms " + w + "x" + h);
                    return null;
                }
                PIXELS.wait(left);
            }
            if (latest == null) return null;
            int n = latestW * latestH * 4;
            if (copy == null || copy.length != n) copy = new byte[n];
            System.arraycopy(latest, 0, copy, 0, n);
            return new Snapshot(latestW, latestH, copy);
        }
    }

    static void shutdown() {
        synchronized (STATE) {
            if (reader != null) release();
        }
    }

    private static void open(int logicalW, int logicalH, int rot, int w, int h) throws Exception {
        HandlerThread t = new HandlerThread("orrery-frame");
        t.start();
        thread = t;
        handler = new Handler(t.getLooper());
        try {
            reader = ImageReader.newInstance(w, h, PixelFormat.RGBA_8888, 2);
            reader.setOnImageAvailableListener(FrameReader::onImage, handler);
            display = FrameDisplay.create("orrery-frame", logicalW, logicalH, w, h, reader.getSurface());
        } catch (Throwable e) {
            release();
            if (e instanceof Frame.Fail) throw (Frame.Fail) e;
            throw new Frame.Unsupported("virtual display: " + e);
        }
        keyW = logicalW;
        keyH = logicalH;
        keyRot = rot;
        outW = w;
        outH = h;
        handler.postDelayed(IDLE, IDLE_MS);
    }

    private static void release() {
        Object d = display;
        display = null;
        ImageReader r = reader;
        reader = null;
        HandlerThread t = thread;
        thread = null;
        Handler hd = handler;
        handler = null;
        if (hd != null) hd.removeCallbacks(IDLE);
        if (r != null) {
            try {
                r.setOnImageAvailableListener(null, null);
            } catch (RuntimeException ignored) {
            }
        }
        FrameDisplay.destroy(d);
        if (t != null) {
            t.quitSafely();
            if (Thread.currentThread() != t) {
                try {
                    t.join(500);
                } catch (InterruptedException e) {
                    Thread.currentThread().interrupt();
                }
            }
        }
        if (r != null) {
            try {
                r.close();
            } catch (RuntimeException ignored) {
            }
        }
        synchronized (PIXELS) {
            latest = null;
            spare = null;
            copy = null;
            generation++;
            PIXELS.notifyAll();
        }
        outW = 0;
        outH = 0;
    }

    private static void idleCheck() {
        synchronized (STATE) {
            if (handler == null || Thread.currentThread() != thread) return;
            long left = lastUse + IDLE_MS - SystemClock.uptimeMillis();
            if (left > 0) {
                handler.postDelayed(IDLE, left);
                return;
            }
            release();
        }
    }

    private static void onImage(ImageReader r) {
        Image img = null;
        try {
            img = r.acquireLatestImage();
            if (img == null) return;
            int w = img.getWidth();
            int h = img.getHeight();
            Image.Plane p = img.getPlanes()[0];
            ByteBuffer b = p.getBuffer();
            int row = p.getRowStride();
            int tight = w * 4;
            int n = tight * h;
            byte[] dst = spare;
            if (dst == null || dst.length != n) dst = new byte[n];
            if (row == tight) {
                b.position(0);
                b.get(dst, 0, n);
            } else {
                for (int y = 0; y < h; y++) {
                    b.position(y * row);
                    b.get(dst, y * tight, tight);
                }
            }
            synchronized (PIXELS) {
                if (reader != r) return;
                spare = latest;
                latest = dst;
                latestW = w;
                latestH = h;
                PIXELS.notifyAll();
            }
        } catch (RuntimeException ignored) {
        } finally {
            if (img != null) {
                try {
                    img.close();
                } catch (RuntimeException ignored) {
                }
            }
        }
    }
}
