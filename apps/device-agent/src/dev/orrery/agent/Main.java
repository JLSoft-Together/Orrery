package dev.orrery.agent;

import android.net.LocalServerSocket;
import android.net.LocalSocket;
import android.os.Looper;

import java.io.IOException;

public final class Main {
    static final String SOCKET = "orrery_agent_v1";

    private Main() {}

    public static void main(String[] args) {
        String sha = "";
        String socket = SOCKET;
        for (int i = 0; i + 1 < args.length; i += 2) {
            if ("--sha".equals(args[i])) sha = args[i + 1];
            else if ("--socket".equals(args[i]) && !args[i + 1].isEmpty()) socket = args[i + 1];
            else if ("--log".equals(args[i])) AgentLog.init(args[i + 1]);
        }
        Thread.setDefaultUncaughtExceptionHandler((th, e) -> AgentLog.w("uncaught " + th.getName() + ": " + e));
        AgentLog.w("start sdk=" + android.os.Build.VERSION.SDK_INT + " socket=" + socket + " sha=" + sha);
        String token;
        try {
            token = TokenFile.loadOrCreate();
        } catch (IOException e) {
            System.err.println("orrery-agent: " + e.getMessage());
            AgentLog.w(e.getMessage());
            System.exit(2);
            return;
        }
        try {
            Looper.prepareMainLooper();
        } catch (RuntimeException e) {
            System.err.println("orrery-agent: looper: " + e.getMessage());
        }
        LocalServerSocket server;
        try {
            server = new LocalServerSocket(socket);
        } catch (IOException e) {
            System.err.println("orrery-agent: bind " + socket + ": " + e.getMessage());
            AgentLog.w("bind " + socket + " failed: " + e.getMessage());
            System.exit(1);
            return;
        }
        Dispatcher d = new Dispatcher(token, sha);
        Lifetime.watch();
        while (true) {
            LocalSocket s;
            try {
                s = server.accept();
            } catch (IOException e) {
                System.err.println("orrery-agent: accept: " + e.getMessage());
                System.exit(1);
                return;
            }
            Thread t = new Thread(() -> d.serve(s), "orrery-client");
            t.setDaemon(true);
            t.start();
        }
    }
}
