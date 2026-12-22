package dev.orrery.agent;

import android.system.ErrnoException;
import android.system.Os;
import android.system.OsConstants;

import java.io.File;
import java.io.FileDescriptor;
import java.io.FileInputStream;
import java.io.IOException;
import java.io.InputStream;
import java.nio.charset.StandardCharsets;
import java.security.SecureRandom;

final class TokenFile {
    static final String PATH = "/data/local/tmp/orrery-agent.token";
    static final int LENGTH = 32;
    static final int MODE = 0600;

    private TokenFile() {}

    static String loadOrCreate() throws IOException {
        String known = read();
        try {
            if (known != null) {
                Os.chmod(PATH, MODE);
                return known;
            }
            String fresh = random();
            write(fresh);
            return fresh;
        } catch (ErrnoException e) {
            throw new IOException("token file: " + e.getMessage());
        }
    }

    private static String read() {
        try (InputStream in = new FileInputStream(PATH)) {
            byte[] buf = new byte[LENGTH + 2];
            int n = 0;
            while (n < buf.length) {
                int r = in.read(buf, n, buf.length - n);
                if (r < 0) break;
                n += r;
            }
            String t = new String(buf, 0, n, StandardCharsets.US_ASCII).trim();
            return t.matches("[0-9a-f]{" + LENGTH + "}") ? t : null;
        } catch (IOException e) {
            return null;
        }
    }

    private static void write(String token) throws ErrnoException, IOException {
        String tmp = PATH + "." + Os.getpid();
        new File(tmp).delete();
        FileDescriptor fd = Os.open(tmp, OsConstants.O_WRONLY | OsConstants.O_CREAT | OsConstants.O_EXCL, MODE);
        try {
            Os.fchmod(fd, MODE);
            byte[] b = token.getBytes(StandardCharsets.US_ASCII);
            int off = 0;
            while (off < b.length) off += Os.write(fd, b, off, b.length - off);
        } finally {
            Os.close(fd);
        }
        Os.rename(tmp, PATH);
    }

    private static String random() {
        byte[] b = new byte[LENGTH / 2];
        new SecureRandom().nextBytes(b);
        StringBuilder sb = new StringBuilder(LENGTH);
        for (byte x : b) sb.append(Character.forDigit((x >> 4) & 15, 16)).append(Character.forDigit(x & 15, 16));
        return sb.toString();
    }
}
