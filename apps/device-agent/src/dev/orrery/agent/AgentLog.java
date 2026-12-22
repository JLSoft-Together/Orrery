package dev.orrery.agent;

import java.io.File;
import java.io.FileOutputStream;
import java.io.IOException;
import java.nio.charset.StandardCharsets;
import java.text.SimpleDateFormat;
import java.util.Date;
import java.util.Locale;

final class AgentLog {
    static final String DEFAULT_PATH = "/data/local/tmp/orrery-agent.log";
    static final long MAX_BYTES = 256 * 1024;

    private static volatile String path = DEFAULT_PATH;
    private static final Object LOCK = new Object();
    private static final SimpleDateFormat TIME = new SimpleDateFormat("MM-dd HH:mm:ss.SSS", Locale.US);

    private AgentLog() {}

    static void init(String p) {
        if (p != null && !p.isEmpty()) path = p;
    }

    static void w(String msg) {
        String p = path;
        if (p == null) return;
        synchronized (LOCK) {
            try {
                File f = new File(p);
                if (f.length() > MAX_BYTES) {
                    File old = new File(p + ".1");
                    old.delete();
                    f.renameTo(old);
                }
                String line = TIME.format(new Date()) + " " + msg + "\n";
                try (FileOutputStream out = new FileOutputStream(f, true)) {
                    out.write(line.getBytes(StandardCharsets.UTF_8));
                }
            } catch (IOException | RuntimeException ignored) {
            }
        }
    }
}
