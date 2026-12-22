import Foundation
import OrreryBridge

public enum SettingsFixtures {
    public static let replies: [String: JSONValue] = [
        "ccm:login-item": .bool(false),
        "ccm:full-access": .bool(false),
        "ccm:statusline-state": .string("other"),
        "ccm:hooks-state": .string("none"),
        "ccm:awake-state": .object(["mode": .string("plugged"), "active": .bool(true)]),
        "ccm:awake-mode": .object(["mode": .string("running"), "active": .bool(true)]),
        "ccm:telegram-state": .object([
            "configured": .bool(true), "enabled": .bool(true), "receiving": .bool(false),
            "owner": .object(["id": .number(1), "name": .string("Demo")]), "lastError": .null,
        ]),
        "ccm:phone-state": .object([
            "enabled": .bool(false), "channel": .string("telegram"), "idleMinutes": .number(10),
            "configured": .bool(true), "keychain": .bool(true), "lastError": .null,
        ]),
        "ccm:remote-status": .object([
            "enabled": .bool(true), "listening": .bool(true), "running": .bool(true),
            "addresses": .array([.string("192.168.1.20")]), "port": .number(4437), "relay": .string("online"),
            "devices": .array([
                .object(["deviceId": .string("p1"), "name": .string("Pixel 8"), "platform": .string("android"), "state": .string("connected"), "role": .string("full")]),
                .object(["deviceId": .string("m2"), "name": .string("Studio Mac"), "platform": .string("macos"), "state": .string("idle"), "role": .string("view")]),
            ]),
        ]),
        "ccm:remote-install": .object([
            "ok": .bool(true), "apk": .object(["name": .string("orrery-remote.apk"), "size": .number(18_874_368)]),
            "source": .string("bundled"), "version": .string("1.2.0"), "missing": .bool(false), "running": .bool(true),
        ]),
        "ccm:remote-guard": .object(["ok": .bool(true), "state": .object([
            "blocked": .array([
                .object(["key": .string("203.0.113.9"), "source": .string("relay"), "why": .string("code"), "count": .number(5), "until": .null]),
            ]),
            "trusted": .array([.string("192.168.1.0/24")]),
            "log": .array([
                .object([
                    "at": .number(1_765_800_000), "ip": .string("192.168.1.31"), "via": .string("lan"), "device": .string("Pixel 8"),
                    "dev": .string("p1"), "result": .string("ok"), "why": .string("session"), "n": .number(1),
                ]),
                .object([
                    "at": .number(1_765_799_000), "ip": .string("203.0.113.9"), "via": .string("relay"), "country": .string("VN"),
                    "result": .string("fail"), "why": .string("code"), "n": .number(5),
                ]),
            ]),
            "rev": .number(3),
        ])]),
        "ccm:dev-snapshot": .object([
            "adb": .string("35.0.2"), "autoConnect": .bool(true),
            "devices": .array([
                .object(["id": .string("emulator-5554"), "state": .string("ready"), "name": .string("Pixel 8 API 35"), "online": .bool(true)]),
                .object(["id": .string("192.168.1.31:5555"), "state": .string("ready"), "name": .string("Galaxy S23"), "online": .bool(true)]),
            ]),
        ]),
        "ccm:accounts-list": .object([
            "claude": .object(["pick": .string("auto"), "list": .array([
                .object(["id": .string("c1"), "email": .string("dev@example.com"), "plan": .string("max"), "loggedIn": .bool(true)]),
                .object(["id": .string("c2"), "email": .string("team@example.com"), "plan": .string("pro"), "loggedIn": .bool(false)]),
            ])]),
            "codex": .object(["pick": .string("auto"), "list": .array([
                .object(["id": .string("x1"), "email": .string("dev@example.com"), "plan": .string("plus"), "loggedIn": .bool(true)]),
            ])]),
        ]),
        "ccm:gh-accounts": .object([
            "ok": .bool(true),
            "accounts": .array([.object(["id": .string("g1"), "login": .string("demo-dev"), "name": .string("Demo"), "isDefault": .bool(true)])]),
        ]),
        "ccm:capture-get": .object(["config": .object(["enabled": .bool(false)]), "active": .bool(false), "problem": .null]),
        "ccm:agentdata-state": .object([
            "places": .array([
                .object(["agent": .string("claude"), "root": .string("~/.claude"), "exists": .bool(true)]),
                .object(["agent": .string("codex"), "root": .string("~/.codex"), "exists": .bool(true)]),
            ]),
        ]),
        "ccm:update-state": .object(["current": .string("0.120.0"), "phase": .string("idle"), "release": .null, "checkedAt": .number(1765800000000)]),
    ]
}
