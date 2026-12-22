package dev.orrery.agent;

import android.graphics.Bitmap;
import android.graphics.Canvas;
import android.graphics.Matrix;
import android.graphics.Paint;
import android.graphics.Rect;
import android.os.Build;
import android.os.IBinder;

import java.lang.reflect.Method;

final class FrameShot {
    private static final String SC = "android.view.SurfaceControl";
    private static final String SCREEN_CAPTURE = "android.window.ScreenCapture";

    private FrameShot() {}

    static boolean supported() {
        try {
            int sdk = Build.VERSION.SDK_INT;
            if (sdk < 28) return Hidden.method(SC, "screenshot", int.class, int.class) != null;
            if (sdk <= 30) return Hidden.method(SC, "screenshot", Rect.class, int.class, int.class, int.class) != null;
            Class<?> owner = Hidden.cls(sdk >= 34 ? SCREEN_CAPTURE : SC);
            return Hidden.findByName(owner, "captureDisplay", 1) != null && displayToken() != null;
        } catch (Throwable t) {
            return false;
        }
    }

    static Bitmap capture(int logicalW, int logicalH, int rot, int w, int h) throws Exception {
        Bitmap raw;
        int sdk = Build.VERSION.SDK_INT;
        try {
            if (sdk < 28) raw = legacy(w, h, rot);
            else if (sdk <= 30) raw = pie(logicalW, logicalH, rot, w, h);
            else raw = captureArgs(sdk >= 34 ? SCREEN_CAPTURE : SC, w, h);
        } catch (Frame.Fail f) {
            throw f;
        } catch (Throwable t) {
            throw new Frame.Unsupported("screenshot: " + t);
        }
        if (raw == null) throw new Frame.Unsupported("screenshot null");
        return toSoftware(raw, w, h);
    }

    private static Bitmap legacy(int w, int h, int rot) throws Exception {
        boolean swap = (rot & 1) == 1;
        Method m = Hidden.method(SC, "screenshot", int.class, int.class);
        Bitmap natural = (Bitmap) m.invoke(null, swap ? h : w, swap ? w : h);
        if (natural == null || rot == 0) return natural;
        Bitmap soft = natural.copy(Bitmap.Config.ARGB_8888, false);
        natural.recycle();
        Matrix mx = new Matrix();
        mx.postRotate(360 - rot * 90);
        Bitmap out = Bitmap.createBitmap(soft, 0, 0, soft.getWidth(), soft.getHeight(), mx, true);
        if (out != soft) soft.recycle();
        return out;
    }

    private static Bitmap pie(int logicalW, int logicalH, int rot, int w, int h) throws Exception {
        Method m = Hidden.method(SC, "screenshot", Rect.class, int.class, int.class, int.class);
        return (Bitmap) m.invoke(null, new Rect(0, 0, logicalW, logicalH), w, h, rot);
    }

    private static Bitmap captureArgs(String ownerName, int w, int h) throws Exception {
        IBinder token = displayToken();
        if (token == null) throw new Frame.Unsupported("display token");
        Class<?> owner = Hidden.cls(ownerName);
        Class<?> builderCls = Hidden.cls(ownerName + "$DisplayCaptureArgs$Builder");
        Object builder = builderCls.getConstructor(IBinder.class).newInstance(token);
        Method setSize = Hidden.findByName(builderCls, "setSize", 2);
        if (setSize != null) builder = setSize.invoke(builder, w, h);
        Object args = Hidden.findByName(builder.getClass(), "build", 0).invoke(builder);
        Method capture = Hidden.findByName(owner, "captureDisplay", 1);
        if (capture == null) throw new Frame.Unsupported("captureDisplay");
        Object buffer = capture.invoke(null, args);
        if (buffer == null) return null;
        Method asBitmap = Hidden.findByName(buffer.getClass(), "asBitmap", 0);
        if (asBitmap == null) throw new Frame.Unsupported("asBitmap");
        Bitmap bmp = (Bitmap) asBitmap.invoke(buffer);
        Bitmap soft = bmp == null ? null : bmp.copy(Bitmap.Config.ARGB_8888, false);
        if (bmp != null) bmp.recycle();
        closeBuffer(buffer);
        return soft;
    }

    private static void closeBuffer(Object buffer) {
        try {
            Method get = Hidden.findByName(buffer.getClass(), "getHardwareBuffer", 0);
            if (get == null) return;
            Object hb = get.invoke(buffer);
            if (hb instanceof AutoCloseable) ((AutoCloseable) hb).close();
        } catch (Throwable ignored) {
        }
    }

    private static IBinder displayToken() {
        try {
            Class<?> sc = Hidden.cls(SC);
            Method internal = Hidden.findByName(sc, "getInternalDisplayToken", 0);
            if (internal != null) {
                Object t = internal.invoke(null);
                if (t instanceof IBinder) return (IBinder) t;
            }
            Method ids = Hidden.findByName(sc, "getPhysicalDisplayIds", 0);
            Method token = Hidden.findByName(sc, "getPhysicalDisplayToken", 1);
            if (ids != null && token != null) {
                long[] all = (long[]) ids.invoke(null);
                if (all != null && all.length > 0) {
                    Object t = token.invoke(null, all[0]);
                    if (t instanceof IBinder) return (IBinder) t;
                }
            }
        } catch (Throwable ignored) {
        }
        return null;
    }

    private static Bitmap toSoftware(Bitmap src, int w, int h) {
        Bitmap soft = src;
        if (src.getConfig() != Bitmap.Config.ARGB_8888) {
            soft = src.copy(Bitmap.Config.ARGB_8888, false);
            src.recycle();
        }
        if (soft.getWidth() == w && soft.getHeight() == h) return soft;
        Bitmap out = Bitmap.createBitmap(w, h, Bitmap.Config.ARGB_8888);
        new Canvas(out).drawBitmap(soft, null, new Rect(0, 0, w, h), new Paint(Paint.FILTER_BITMAP_FLAG));
        soft.recycle();
        return out;
    }
}
