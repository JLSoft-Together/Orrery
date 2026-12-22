package dev.orrery.agent;

import java.io.ByteArrayOutputStream;
import java.io.DataInputStream;
import java.io.EOFException;
import java.io.IOException;
import java.nio.charset.StandardCharsets;

final class Frame {
    static final int MAGIC = 0x4A4E4147;
    static final int VERSION = 1;
    static final int HEADER = 16;
    static final int MAX_BODY = 32 * 1024 * 1024;
    static final int PRE_AUTH_MAX_BODY = 4 * 1024;
    static final int FLAG_NO_REPLY = 1;
    static final int REPLY_BIT = 0x80;
    static final int TAG_ERROR = 0xFF;

    static final int HELLO = 0x01;
    static final int PING = 0x02;
    static final int SHUTDOWN = 0x03;
    static final int TAP = 0x10;
    static final int TOUCH = 0x11;
    static final int SWIPE = 0x12;
    static final int KEY = 0x13;
    static final int TEXT = 0x14;
    static final int SCROLL = 0x15;
    static final int DISPLAY_POWER = 0x16;
    static final int SET_CLIPBOARD = 0x18;
    static final int GET_CLIPBOARD = 0x19;
    static final int UI_TREE = 0x20;
    static final int UI_FIND = 0x21;
    static final int UI_WAIT_IDLE = 0x22;
    static final int UI_RELEASE = 0x23;
    static final int FRAME = 0x28;
    static final int SHELL = 0x30;
    static final int GETPROP = 0x31;
    static final int BATCH = 0x40;

    static final int E_BAD_FRAME = 1;
    static final int E_UNAUTHORIZED = 2;
    static final int E_UNKNOWN_TAG = 3;
    static final int E_UNSUPPORTED = 4;
    static final int E_TIMEOUT = 5;
    static final int E_FAILED = 6;
    static final int E_BUSY = 7;

    private Frame() {}

    static class Fail extends RuntimeException {
        final int code;

        Fail(int code, String msg) {
            super(msg);
            this.code = code;
        }
    }

    static final class Unsupported extends Fail {
        Unsupported(String what) {
            super(E_UNSUPPORTED, what);
        }
    }

    static final class Packet {
        final int tag;
        final int flags;
        final int reqId;
        final byte[] body;

        Packet(int tag, int flags, int reqId, byte[] body) {
            this.tag = tag;
            this.flags = flags;
            this.reqId = reqId;
            this.body = body;
        }

        boolean noReply() {
            return (flags & FLAG_NO_REPLY) != 0;
        }
    }

    static Packet read(DataInputStream in) throws IOException {
        return read(in, MAX_BODY);
    }

    static Packet read(DataInputStream in, int maxBody) throws IOException {
        int magic;
        try {
            magic = in.readInt();
        } catch (EOFException e) {
            return null;
        }
        if (magic != MAGIC) throw new Fail(E_BAD_FRAME, "bad magic");
        int ver = in.readUnsignedByte();
        if (ver != VERSION) throw new Fail(E_BAD_FRAME, "bad version " + ver);
        int tag = in.readUnsignedByte();
        int flags = in.readUnsignedByte();
        in.readUnsignedByte();
        int reqId = in.readInt();
        long len = in.readInt() & 0xFFFFFFFFL;
        if (len > maxBody) throw new Fail(E_BAD_FRAME, "body too large " + len);
        byte[] body = new byte[(int) len];
        in.readFully(body);
        return new Packet(tag, flags, reqId, body);
    }

    static Packet parse(Reader r) {
        int magic = r.i32();
        if (magic != MAGIC) throw new Fail(E_BAD_FRAME, "bad magic");
        int ver = r.u8();
        if (ver != VERSION) throw new Fail(E_BAD_FRAME, "bad version " + ver);
        int tag = r.u8();
        int flags = r.u8();
        r.u8();
        int reqId = r.i32();
        long len = r.u32();
        if (len > MAX_BODY) throw new Fail(E_BAD_FRAME, "body too large " + len);
        return new Packet(tag, flags, reqId, r.raw((int) len));
    }

    static byte[] encode(int tag, int flags, int reqId, byte[] body) {
        if (body.length > MAX_BODY) throw new Fail(E_FAILED, "reply too large");
        byte[] out = new byte[HEADER + body.length];
        putInt(out, 0, MAGIC);
        out[4] = (byte) VERSION;
        out[5] = (byte) tag;
        out[6] = (byte) flags;
        out[7] = 0;
        putInt(out, 8, reqId);
        putInt(out, 12, body.length);
        System.arraycopy(body, 0, out, HEADER, body.length);
        return out;
    }

    static byte[] error(int reqId, int code, String msg) {
        AgentLog.w("error req=" + reqId + " code=" + code + " " + msg);
        Writer w = new Writer();
        w.u16(code);
        w.str(msg == null ? "" : msg);
        return encode(TAG_ERROR, 0, reqId, w.toByteArray());
    }

    private static void putInt(byte[] b, int off, int v) {
        b[off] = (byte) (v >>> 24);
        b[off + 1] = (byte) (v >>> 16);
        b[off + 2] = (byte) (v >>> 8);
        b[off + 3] = (byte) v;
    }

    static final class Reader {
        private final byte[] b;
        private int pos;

        Reader(byte[] b) {
            this.b = b;
        }

        private void need(int n) {
            if (n < 0 || b.length - pos < n) throw new Fail(E_BAD_FRAME, "truncated body");
        }

        boolean done() {
            return pos >= b.length;
        }

        int remaining() {
            return b.length - pos;
        }

        int u8() {
            need(1);
            return b[pos++] & 0xFF;
        }

        int u16() {
            need(2);
            int v = ((b[pos] & 0xFF) << 8) | (b[pos + 1] & 0xFF);
            pos += 2;
            return v;
        }

        int i32() {
            need(4);
            int v = ((b[pos] & 0xFF) << 24) | ((b[pos + 1] & 0xFF) << 16) | ((b[pos + 2] & 0xFF) << 8) | (b[pos + 3] & 0xFF);
            pos += 4;
            return v;
        }

        long u32() {
            return i32() & 0xFFFFFFFFL;
        }

        long i64() {
            long hi = i32() & 0xFFFFFFFFL;
            long lo = i32() & 0xFFFFFFFFL;
            return (hi << 32) | lo;
        }

        float f32() {
            return Float.intBitsToFloat(i32());
        }

        boolean bool() {
            return u8() != 0;
        }

        byte[] raw(int n) {
            need(n);
            byte[] out = new byte[n];
            System.arraycopy(b, pos, out, 0, n);
            pos += n;
            return out;
        }

        byte[] bytes() {
            long n = u32();
            if (n > MAX_BODY) throw new Fail(E_BAD_FRAME, "field too large");
            return raw((int) n);
        }

        String str() {
            return new String(bytes(), StandardCharsets.UTF_8);
        }
    }

    static final class Writer {
        private final ByteArrayOutputStream out = new ByteArrayOutputStream();

        Writer u8(int v) {
            out.write(v & 0xFF);
            return this;
        }

        Writer u16(int v) {
            out.write((v >>> 8) & 0xFF);
            out.write(v & 0xFF);
            return this;
        }

        Writer i32(int v) {
            out.write((v >>> 24) & 0xFF);
            out.write((v >>> 16) & 0xFF);
            out.write((v >>> 8) & 0xFF);
            out.write(v & 0xFF);
            return this;
        }

        Writer u32(long v) {
            return i32((int) v);
        }

        Writer i64(long v) {
            i32((int) (v >>> 32));
            return i32((int) v);
        }

        Writer f32(float v) {
            return i32(Float.floatToIntBits(v));
        }

        Writer bool(boolean v) {
            return u8(v ? 1 : 0);
        }

        Writer raw(byte[] v) {
            out.write(v, 0, v.length);
            return this;
        }

        Writer bytes(byte[] v) {
            i32(v.length);
            return raw(v);
        }

        Writer str(String v) {
            return bytes(v.getBytes(StandardCharsets.UTF_8));
        }

        int size() {
            return out.size();
        }

        byte[] toByteArray() {
            return out.toByteArray();
        }
    }
}
