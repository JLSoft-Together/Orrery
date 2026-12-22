package dev.orrery.agent;

import android.net.LocalSocket;
import android.os.Build;

import java.io.BufferedInputStream;
import java.io.BufferedOutputStream;
import java.io.DataInputStream;
import java.io.IOException;
import java.io.OutputStream;
import java.nio.charset.StandardCharsets;
import java.security.MessageDigest;
import java.util.concurrent.ExecutionException;
import java.util.concurrent.ExecutorService;
import java.util.concurrent.Executors;
import java.util.concurrent.Future;
import java.util.concurrent.RejectedExecutionException;
import java.util.concurrent.TimeUnit;
import java.util.concurrent.TimeoutException;

final class Dispatcher {
    static final int PROTO = 1;
    static final String AGENT_VER = "1.0.0";
    static final int CAP_INPUT = 1;
    static final int CAP_CLIPBOARD = 1 << 1;
    static final int CAP_UI = 1 << 2;
    static final int CAP_FRAME = 1 << 3;
    static final int CAP_SHELL = 1 << 4;
    static final int HELLO_TIMEOUT_MS = 3000;
    static final long BATCH_MAX_MS = 120_000L;
    static final long FRAME_STALE_MS = 5_000L;

    private final String token;
    private final String sha;
    private final ExecutorService input = Executors.newSingleThreadExecutor(r -> daemon(r, "orrery-input"));
    private final ExecutorService slow = Executors.newSingleThreadExecutor(r -> daemon(r, "orrery-slow"));
    private final ExecutorService frame = Executors.newSingleThreadExecutor(r -> daemon(r, "orrery-frame"));
    private final ExecutorService batchQ = Executors.newSingleThreadExecutor(r -> daemon(r, "orrery-batch"));

    Dispatcher(String token, String sha) {
        this.token = token;
        this.sha = sha;
    }

    private static Thread daemon(Runnable r, String name) {
        Thread t = new Thread(r, name);
        t.setDaemon(true);
        return t;
    }

    void serve(LocalSocket sock) {
        boolean entered = false;
        try (LocalSocket s = sock) {
            entered = Lifetime.enter();
            if (!entered) return;
            DataInputStream in = new DataInputStream(new BufferedInputStream(s.getInputStream(), 64 * 1024));
            OutputStream out = new BufferedOutputStream(s.getOutputStream(), 64 * 1024);
            s.setSoTimeout(HELLO_TIMEOUT_MS);
            loop(s, in, out);
        } catch (Throwable ignored) {
            return;
        } finally {
            if (entered) Lifetime.exit();
        }
    }

    private void loop(LocalSocket s, DataInputStream in, OutputStream out) throws IOException {
        boolean authed = false;
        while (true) {
            Frame.Packet read;
            try {
                read = Frame.read(in, authed ? Frame.MAX_BODY : Frame.PRE_AUTH_MAX_BODY);
            } catch (Frame.Fail f) {
                send(out, Frame.error(0, f.code, f.getMessage()));
                return;
            }
            if (read == null) return;
            final Frame.Packet p = read;
            if (!authed) {
                if (p.tag != Frame.HELLO) {
                    send(out, Frame.error(p.reqId, Frame.E_UNAUTHORIZED, "hello first"));
                    return;
                }
                byte[] reply = hello(p);
                send(out, reply);
                if (reply[5] == (byte) Frame.TAG_ERROR) return;
                authed = true;
                s.setSoTimeout(0);
                continue;
            }
            switch (p.tag) {
                case Frame.HELLO:
                    send(out, hello(p));
                    break;
                case Frame.PING:
                    if (!p.noReply()) send(out, inline(p, () -> new Frame.Writer().i64(new Frame.Reader(p.body).i64())));
                    break;
                case Frame.SHUTDOWN:
                    send(out, Frame.encode(Frame.SHUTDOWN | Frame.REPLY_BIT, 0, p.reqId, new byte[0]));
                    Lifetime.leave();
                    return;
                case Frame.BATCH:
                    submitBatch(p, out);
                    break;
                default:
                    submit(p, out);
            }
        }
    }

    private interface Body {
        Frame.Writer run() throws Exception;
    }

    private byte[] inline(Frame.Packet p, Body b) {
        try {
            return Frame.encode(p.tag | Frame.REPLY_BIT, 0, p.reqId, b.run().toByteArray());
        } catch (Frame.Fail f) {
            return Frame.error(p.reqId, f.code, f.getMessage());
        } catch (Throwable t) {
            return Frame.error(p.reqId, Frame.E_FAILED, String.valueOf(t));
        }
    }

    private byte[] hello(Frame.Packet p) {
        Frame.Reader r = new Frame.Reader(p.body);
        int proto;
        String tok;
        try {
            proto = r.u16();
            tok = r.str();
        } catch (Frame.Fail f) {
            return Frame.error(p.reqId, f.code, f.getMessage());
        }
        if (!sameToken(tok)) return Frame.error(p.reqId, Frame.E_UNAUTHORIZED, "bad token");
        if (proto != PROTO) return Frame.error(p.reqId, Frame.E_BAD_FRAME, "proto " + proto + " != " + PROTO);
        int[] d = Hidden.display();
        Frame.Writer w = new Frame.Writer();
        w.str(AGENT_VER).str(sha).i32(Build.VERSION.SDK_INT).u32(caps()).i32(d[0]).i32(d[1]).i32(d[2]);
        return Frame.encode(Frame.HELLO | Frame.REPLY_BIT, 0, p.reqId, w.toByteArray());
    }

    private boolean sameToken(String tok) {
        byte[] a = token.getBytes(StandardCharsets.UTF_8);
        byte[] b = tok == null ? new byte[0] : tok.getBytes(StandardCharsets.UTF_8);
        return MessageDigest.isEqual(a, b);
    }

    static int caps() {
        int c = 0;
        if (safe(InputHandler::available)) c |= CAP_INPUT;
        if (safe(ClipboardHandler::available)) c |= CAP_CLIPBOARD;
        if (safe(UiHandler::available)) c |= CAP_UI;
        if (safe(FrameHandler::available)) c |= CAP_FRAME;
        if (safe(Shell::available)) c |= CAP_SHELL;
        return c;
    }

    private interface Probe {
        boolean ok();
    }

    private static boolean safe(Probe p) {
        try {
            return p.ok();
        } catch (Throwable t) {
            return false;
        }
    }

    private ExecutorService queueFor(int tag) {
        switch (tag) {
            case Frame.TAP:
            case Frame.TOUCH:
            case Frame.SWIPE:
            case Frame.KEY:
            case Frame.TEXT:
            case Frame.SCROLL:
            case Frame.SET_CLIPBOARD:
            case Frame.GET_CLIPBOARD:
            case Frame.DISPLAY_POWER:
                return input;
            case Frame.UI_TREE:
            case Frame.UI_FIND:
            case Frame.UI_WAIT_IDLE:
            case Frame.UI_RELEASE:
            case Frame.SHELL:
            case Frame.GETPROP:
                return slow;
            case Frame.FRAME:
                return frame;
            default:
                return null;
        }
    }

    private void submit(Frame.Packet p, OutputStream out) throws IOException {
        ExecutorService q = queueFor(p.tag);
        if (q == null) {
            if (!p.noReply()) send(out, Frame.error(p.reqId, Frame.E_UNKNOWN_TAG, "tag " + p.tag));
            return;
        }
        long queued = System.nanoTime();
        try {
            q.execute(() -> {
                byte[] reply = stale(p, queued) ? Frame.error(p.reqId, Frame.E_TIMEOUT, "stale request") : execute(p);
                if (!p.noReply()) reply(out, reply);
            });
        } catch (RejectedExecutionException e) {
            if (!p.noReply()) send(out, Frame.error(p.reqId, Frame.E_BUSY, "queue closed"));
        }
    }

    private static boolean stale(Frame.Packet p, long queuedNanos) {
        return p.tag == Frame.FRAME && TimeUnit.NANOSECONDS.toMillis(System.nanoTime() - queuedNanos) > FRAME_STALE_MS;
    }

    private void submitBatch(Frame.Packet p, OutputStream out) throws IOException {
        long deadline = System.nanoTime() + TimeUnit.MILLISECONDS.toNanos(BATCH_MAX_MS);
        try {
            batchQ.execute(() -> {
                byte[] b = inline(p, () -> batch(p.body, deadline));
                if (!p.noReply()) reply(out, b);
            });
        } catch (RejectedExecutionException e) {
            if (!p.noReply()) send(out, Frame.error(p.reqId, Frame.E_BUSY, "batch queue closed"));
        }
    }

    private static byte[] execute(Frame.Packet p) {
        Frame.Writer w = new Frame.Writer();
        try {
            Frame.Reader r = new Frame.Reader(p.body);
            route(p.tag, r, w);
            return Frame.encode(p.tag | Frame.REPLY_BIT, 0, p.reqId, w.toByteArray());
        } catch (Frame.Fail f) {
            return Frame.error(p.reqId, f.code, f.getMessage());
        } catch (Throwable t) {
            return Frame.error(p.reqId, Frame.E_FAILED, String.valueOf(t));
        }
    }

    private static void route(int tag, Frame.Reader r, Frame.Writer w) throws Exception {
        switch (tag) {
            case Frame.TAP:
            case Frame.TOUCH:
            case Frame.SWIPE:
            case Frame.KEY:
            case Frame.TEXT:
            case Frame.SCROLL:
                InputHandler.handle(tag, r, w);
                return;
            case Frame.SET_CLIPBOARD:
            case Frame.GET_CLIPBOARD:
                ClipboardHandler.handle(tag, r, w);
                return;
            case Frame.DISPLAY_POWER:
                DisplayPower.handle(tag, r, w);
                return;
            case Frame.UI_TREE:
            case Frame.UI_FIND:
            case Frame.UI_WAIT_IDLE:
            case Frame.UI_RELEASE:
                UiHandler.handle(tag, r, w);
                return;
            case Frame.FRAME:
                FrameHandler.handle(tag, r, w);
                return;
            case Frame.SHELL:
            case Frame.GETPROP:
                Shell.handle(tag, r, w);
                return;
            default:
                throw new Frame.Fail(Frame.E_UNKNOWN_TAG, "tag " + tag);
        }
    }

    private Frame.Writer batch(byte[] body, long deadline) throws InterruptedException {
        Frame.Reader r = new Frame.Reader(body);
        int count = r.u16();
        Frame.Packet[] subs = new Frame.Packet[count];
        for (int i = 0; i < count; i++) subs[i] = Frame.parse(r);
        boolean stopOnError = r.bool();
        Frame.Writer w = new Frame.Writer();
        int done = 0;
        Frame.Writer replies = new Frame.Writer();
        for (Frame.Packet p : subs) {
            byte[] reply = runSub(p, deadline);
            replies.raw(reply);
            done++;
            if (stopOnError && reply[5] == (byte) Frame.TAG_ERROR) break;
        }
        w.u16(done);
        w.raw(replies.toByteArray());
        return w;
    }

    private byte[] runSub(Frame.Packet p, long deadline) throws InterruptedException {
        if (p.tag == Frame.PING) {
            return inline(p, () -> new Frame.Writer().i64(new Frame.Reader(p.body).i64()));
        }
        ExecutorService q = queueFor(p.tag);
        if (q == null) return Frame.error(p.reqId, Frame.E_UNKNOWN_TAG, "tag " + p.tag + " in batch");
        long remaining = deadline - System.nanoTime();
        if (remaining <= 0) return Frame.error(p.reqId, Frame.E_TIMEOUT, "batch deadline");
        Future<byte[]> f;
        try {
            f = q.submit(() -> execute(p));
        } catch (RejectedExecutionException e) {
            return Frame.error(p.reqId, Frame.E_BUSY, "queue closed");
        }
        try {
            return f.get(remaining, TimeUnit.NANOSECONDS);
        } catch (TimeoutException e) {
            f.cancel(true);
            return Frame.error(p.reqId, Frame.E_TIMEOUT, "batch deadline");
        } catch (ExecutionException e) {
            return Frame.error(p.reqId, Frame.E_FAILED, String.valueOf(e.getCause()));
        }
    }

    private static void reply(OutputStream out, byte[] frame) {
        try {
            send(out, frame);
        } catch (IOException ignored) {
            return;
        }
    }

    private static void send(OutputStream out, byte[] frame) throws IOException {
        synchronized (out) {
            out.write(frame);
            out.flush();
        }
    }
}
