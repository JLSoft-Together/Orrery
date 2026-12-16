import Foundation
@preconcurrency import OrreryFFI

public enum CoreLog {
    public static func line(_ level: String, _ text: String) {
        logLine(level: level, tag: "mac", text: text)
    }

    public static func adoptLoginShellPath() {
        macAdoptLoginShellPath()
    }
}
