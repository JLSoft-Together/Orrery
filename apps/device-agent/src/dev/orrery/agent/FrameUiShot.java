package dev.orrery.agent;

import android.graphics.Bitmap;
import android.graphics.Canvas;
import android.graphics.Paint;
import android.graphics.Rect;

final class FrameUiShot {
    private static volatile String lastLogged;
    private static int suppressed;

    private FrameUiShot() {}

    static void logFallback(String reason) {
        synchronized (FrameUiShot.class) {
            if (reason != null && reason.equals(lastLogged)) {
                suppressed++;
                return;
            }
            int n = suppressed;
            lastLogged = reason;
            suppressed = 0;
            AgentLog.w("frame fallback uiautomation: " + reason + (n > 0 ? " (+" + n + " same)" : ""));
        }
    }

    static Bitmap capture(int w, int h) throws Exception {
        Bitmap raw;
        try {
            raw = UiConn.with(u -> u.takeScreenshot());
        } catch (Frame.Fail f) {
            throw f;
        } catch (Throwable t) {
            throw new Frame.Unsupported("uishot: " + t);
        }
        if (raw == null) throw new Frame.Unsupported("uishot null");
        return toSoftware(raw, w, h);
    }

    private static Bitmap toSoftware(Bitmap src, int w, int h) {
        Bitmap soft = src;
        if (src.getConfig() != Bitmap.Config.ARGB_8888) {
            soft = src.copy(Bitmap.Config.ARGB_8888, false);
            src.recycle();
            if (soft == null) throw new Frame.Unsupported("uishot copy");
        }
        if (soft.getWidth() == w && soft.getHeight() == h) return soft;
        Bitmap out = Bitmap.createBitmap(w, h, Bitmap.Config.ARGB_8888);
        new Canvas(out).drawBitmap(soft, null, new Rect(0, 0, w, h), new Paint(Paint.FILTER_BITMAP_FLAG));
        soft.recycle();
        return out;
    }
}
