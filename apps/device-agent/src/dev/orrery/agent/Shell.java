package dev.orrery.agent;

import java.io.ByteArrayOutputStream;
import java.io.IOException;
import java.io.InputStream;
import java.io.OutputStream;
import java.nio.charset.StandardCharsets;
import java.security.SecureRandom;
import java.util.concurrent.LinkedBlockingQueue;
import java.util.concurrent.TimeUnit;

final class Shell {
    static final int MAX_OUT = 4 * 1024 * 1024;
    private static final int DEFAULT_TIMEOUT_MS = 10_000;
    private static final int MAX_TIMEOUT_MS = 600_000;
    private static final byte[] EOF = new byte[0];
    private static final Object LOCK = new Object();
    private static final String MARK = "__orrery_sh_" + Long.toHexString(new SecureRandom().nextLong()) + "_";

    private static Process proc;
    private static OutputStream stdin;
    private static LinkedBlockingQueue<byte[]> queue;
    private static long seq;

    private Shell() {}

    static boolean available() {
        return true;
    }

    static void handle(int tag, Frame.Reader in, Frame.Writer out) throws Exception {
        if (tag == Frame.GETPROP) {
            out.str(Hidden.prop(in.str()));
            return;
        }
        if (tag != Frame.SHELL) throw new Frame.Fail(Frame.E_UNKNOWN_TAG, "shell tag " + tag);
        String cmd = in.str();
        int timeout = in.i32();
        Result r = run(cmd, timeout);
        out.i32(r.exit);
        out.str(r.out);
        out.bool(r.truncated);
    }

    static final class Result {
        final int exit;
        final String out;
        final boolean truncated;

        Result(int exit, String out, boolean truncated) {
            this.exit = exit;
            this.out = out;
            this.truncated = truncated;
        }
    }

    static Result run(String cmd, int timeoutMs) throws IOException, InterruptedException {
        int t = timeoutMs <= 0 ? DEFAULT_TIMEOUT_MS : Math.min(timeoutMs, MAX_TIMEOUT_MS);
        synchronized (LOCK) {
            ensure();
            String marker = MARK + (seq++) + " ";
            byte[] mk = marker.getBytes(StandardCharsets.UTF_8);
            String script = "(\n" + cmd + "\n) </dev/null 2>&1; echo \"" + marker + "$?\"\n";
            try {
                stdin.write(script.getBytes(StandardCharsets.UTF_8));
                stdin.flush();
            } catch (IOException e) {
                kill();
                throw new Frame.Fail(Frame.E_FAILED, "sh write: " + e.getMessage());
            }
            return collect(mk, System.nanoTime() + TimeUnit.MILLISECONDS.toNanos(t));
        }
    }

    private static Result collect(byte[] mk, long deadline) throws InterruptedException {
        ByteArrayOutputStream acc = new ByteArrayOutputStream();
        boolean truncated = false;
        byte[] pending = new byte[0];
        int keep = mk.length + 16;
        LinkedBlockingQueue<byte[]> q = queue;
        while (true) {
            long left = deadline - System.nanoTime();
            if (left <= 0) {
                kill();
                throw new Frame.Fail(Frame.E_TIMEOUT, "shell timeout");
            }
            byte[] chunk = q.poll(left, TimeUnit.NANOSECONDS);
            if (chunk == null) continue;
            if (chunk == EOF) {
                kill();
                throw new Frame.Fail(Frame.E_FAILED, "sh exited");
            }
            pending = concat(pending, chunk);
            int idx = indexOf(pending, mk);
            if (idx < 0) {
                int flush = pending.length - keep;
                if (flush > 0) {
                    truncated |= append(acc, pending, 0, flush);
                    pending = slice(pending, flush, pending.length);
                }
                continue;
            }
            int nl = -1;
            for (int i = idx + mk.length; i < pending.length; i++) {
                if (pending[i] == '\n') {
                    nl = i;
                    break;
                }
            }
            if (nl < 0) {
                if (idx > 0) {
                    truncated |= append(acc, pending, 0, idx);
                    pending = slice(pending, idx, pending.length);
                }
                continue;
            }
            truncated |= append(acc, pending, 0, idx);
            String code = new String(pending, idx + mk.length, nl - idx - mk.length, StandardCharsets.UTF_8).trim();
            int exit;
            try {
                exit = Integer.parseInt(code);
            } catch (NumberFormatException e) {
                exit = -1;
            }
            return new Result(exit, new String(acc.toByteArray(), StandardCharsets.UTF_8), truncated);
        }
    }

    private static boolean append(ByteArrayOutputStream acc, byte[] b, int from, int to) {
        int room = MAX_OUT - acc.size();
        int n = to - from;
        if (room <= 0) return n > 0;
        int take = Math.min(room, n);
        acc.write(b, from, take);
        return take < n;
    }

    private static byte[] concat(byte[] a, byte[] b) {
        if (a.length == 0) return b;
        byte[] out = new byte[a.length + b.length];
        System.arraycopy(a, 0, out, 0, a.length);
        System.arraycopy(b, 0, out, a.length, b.length);
        return out;
    }

    private static byte[] slice(byte[] a, int from, int to) {
        byte[] out = new byte[to - from];
        System.arraycopy(a, from, out, 0, out.length);
        return out;
    }

    static int indexOf(byte[] hay, byte[] needle) {
        outer:
        for (int i = 0; i + needle.length <= hay.length; i++) {
            for (int j = 0; j < needle.length; j++) {
                if (hay[i + j] != needle[j]) continue outer;
            }
            return i;
        }
        return -1;
    }

    private static void ensure() throws IOException {
        if (proc != null && proc.isAlive()) return;
        ProcessBuilder pb = new ProcessBuilder("/system/bin/sh");
        pb.redirectErrorStream(true);
        Process p = pb.start();
        LinkedBlockingQueue<byte[]> q = new LinkedBlockingQueue<>();
        InputStream src = p.getInputStream();
        Thread pump = new Thread(() -> pump(src, q), "orrery-sh-pump");
        pump.setDaemon(true);
        pump.start();
        proc = p;
        stdin = p.getOutputStream();
        queue = q;
    }

    private static void pump(InputStream src, LinkedBlockingQueue<byte[]> q) {
        byte[] buf = new byte[64 * 1024];
        try {
            int n;
            while ((n = src.read(buf)) > 0) {
                byte[] c = new byte[n];
                System.arraycopy(buf, 0, c, 0, n);
                q.offer(c);
            }
        } catch (IOException ignored) {
            q.offer(EOF);
            return;
        }
        q.offer(EOF);
    }

    private static void kill() {
        Process p = proc;
        proc = null;
        stdin = null;
        queue = null;
        if (p != null) p.destroyForcibly();
    }
}
