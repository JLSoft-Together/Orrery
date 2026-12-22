package dev.orrery.agent;

import android.graphics.Bitmap;

import java.io.ByteArrayOutputStream;
import java.nio.ByteBuffer;

final class FrameHandler {
    static final int FORMAT_JPEG = 0;
    static final int FORMAT_PNG = 1;
    static final int FORMAT_RGBA = 2;

    private static volatile String warmFail;
    private static Bitmap canvas;
    private static final ByteArrayOutputStream SINK = new ByteArrayOutputStream(256 * 1024);

    private FrameHandler() {}

    static boolean available() {
        return FrameDisplay.supported() || FrameShot.supported() || UiConn.available();
    }

    static void handle(int tag, Frame.Reader in, Frame.Writer out) throws Exception {
        int maxSize = in.i32();
        int format = in.u8();
        int quality = Math.max(10, Math.min(100, in.u8()));
        if (format < FORMAT_JPEG || format > FORMAT_RGBA) throw new Frame.Fail(Frame.E_FAILED, "format " + format);
        int[] d = Hidden.display();
        if (d[0] <= 0 || d[1] <= 0) throw new Frame.Unsupported("display info");
        int[] size = target(d[0], d[1], maxSize);
        int w = size[0];
        int h = size[1];
        FrameReader.Snapshot snap = warm(d, w, h);
        if (snap != null && format == FORMAT_RGBA && snap.w == w && snap.h == h) {
            out.i32(w).i32(h).u8(format).bytes(snap.rgba);
            return;
        }
        Bitmap bmp;
        boolean owned;
        if (snap != null) {
            bmp = fromRgba(snap);
            owned = false;
        } else {
            bmp = fallback(d, w, h);
            owned = true;
        }
        try {
            if (bmp.getWidth() != w || bmp.getHeight() != h) {
                Bitmap scaled = Bitmap.createScaledBitmap(bmp, w, h, true);
                if (owned) bmp.recycle();
                bmp = scaled;
                owned = true;
            }
            out.i32(w).i32(h).u8(format).bytes(encode(bmp, format, quality));
        } finally {
            if (owned) bmp.recycle();
        }
    }

    private static Bitmap fallback(int[] d, int w, int h) throws Exception {
        String wf = warmFail;
        String shotErr;
        try {
            return FrameShot.capture(d[0], d[1], d[2], w, h);
        } catch (Frame.Unsupported u) {
            shotErr = u.getMessage();
        }
        FrameUiShot.logFallback(shotErr);
        try {
            return FrameUiShot.capture(w, h);
        } catch (Frame.Unsupported u) {
            String msg = "shot: " + shotErr + "; ui: " + u.getMessage();
            throw new Frame.Unsupported(wf == null ? msg : "warm: " + wf + "; " + msg);
        }
    }

    static int[] target(int w, int h, int max) {
        int nw = w;
        int nh = h;
        if (max > 0 && Math.max(w, h) > max) {
            if (w >= h) {
                nw = max;
                nh = Math.round(h * (float) max / w);
            } else {
                nh = max;
                nw = Math.round(w * (float) max / h);
            }
        }
        return new int[] {Math.max(2, nw & ~1), Math.max(2, nh & ~1)};
    }

    private static FrameReader.Snapshot warm(int[] d, int w, int h) {
        if (warmFail != null) return null;
        if (!Hidden.screenLit()) {
            FrameReader.shutdown();
            return null;
        }
        try {
            return FrameReader.grab(d[0], d[1], d[2], w, h);
        } catch (Frame.Unsupported u) {
            warmFail = u.getMessage();
            AgentLog.w("frame warm unsupported: " + u.getMessage());
            return null;
        } catch (InterruptedException e) {
            Thread.currentThread().interrupt();
            return null;
        } catch (Throwable t) {
            AgentLog.w("frame warm failed: " + t);
            return null;
        }
    }

    private static Bitmap fromRgba(FrameReader.Snapshot s) {
        Bitmap b = canvas;
        if (b == null || b.isRecycled() || b.getWidth() != s.w || b.getHeight() != s.h) {
            if (b != null) b.recycle();
            b = Bitmap.createBitmap(s.w, s.h, Bitmap.Config.ARGB_8888);
            canvas = b;
        }
        b.copyPixelsFromBuffer(ByteBuffer.wrap(s.rgba, 0, s.w * s.h * 4));
        return b;
    }

    private static byte[] encode(Bitmap bmp, int format, int quality) {
        if (format == FORMAT_RGBA) {
            ByteBuffer buf = ByteBuffer.allocate(bmp.getWidth() * bmp.getHeight() * 4);
            bmp.copyPixelsToBuffer(buf);
            return buf.array();
        }
        SINK.reset();
        Bitmap.CompressFormat cf = format == FORMAT_PNG ? Bitmap.CompressFormat.PNG : Bitmap.CompressFormat.JPEG;
        if (!bmp.compress(cf, quality, SINK)) throw new Frame.Fail(Frame.E_FAILED, "compress");
        return SINK.toByteArray();
    }
}
