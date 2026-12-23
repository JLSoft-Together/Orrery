import Foundation

struct RelaunchCommand: Equatable {
    var executable: String
    var arguments: [String]
}

enum Relaunch {
    static let waitTicks = 300

    static let script = "n=0; while kill -0 \"$1\" 2>/dev/null; do n=$((n+1)); [ \"$n\" -gt \(waitTicks) ] && exit 1; sleep 0.2; done; shift; exec /usr/bin/open -n \"$@\""

    static func command(bundle: URL, pid: Int32, env: [String: String]) -> RelaunchCommand? {
        guard pid > 0, bundle.isFileURL, bundle.pathExtension == "app" else { return nil }
        var open: [String] = []
        if let dir = env["CCM_DATA_DIR"], !dir.isEmpty { open += ["--env", "CCM_DATA_DIR=\(dir)"] }
        open.append(bundle.path)
        return RelaunchCommand(executable: "/bin/sh", arguments: ["-c", script, "orrery-relaunch", String(pid)] + open)
    }

    static func spawn(_ command: RelaunchCommand) -> Bool {
        let p = Process()
        p.executableURL = URL(fileURLWithPath: command.executable)
        p.arguments = command.arguments
        p.standardInput = FileHandle.nullDevice
        p.standardOutput = FileHandle.nullDevice
        p.standardError = FileHandle.nullDevice
        do {
            try p.run()
            return true
        } catch {
            return false
        }
    }
}

@MainActor
struct RelaunchIntent {
    private(set) var armed = false
    var command: () -> RelaunchCommand?
    var spawn: (RelaunchCommand) -> Bool

    init(command: @escaping () -> RelaunchCommand?, spawn: @escaping (RelaunchCommand) -> Bool) {
        self.command = command
        self.spawn = spawn
    }

    static func system() -> RelaunchIntent {
        RelaunchIntent(
            command: { Relaunch.command(bundle: Bundle.main.bundleURL, pid: ProcessInfo.processInfo.processIdentifier, env: ProcessInfo.processInfo.environment) },
            spawn: Relaunch.spawn
        )
    }

    var possible: Bool { usable != nil || command() != nil }

    private var moved: (command: RelaunchCommand, ready: () -> Bool, opened: () -> Void)?

    private var usable: (command: RelaunchCommand, ready: () -> Bool, opened: () -> Void)? {
        moved.flatMap { $0.ready() ? $0 : nil }
    }

    var movedTo: URL? { usable?.command.arguments.last.map { URL(fileURLWithPath: $0) } }

    mutating func arm() {
        armed = true
    }

    mutating func arm(_ command: RelaunchCommand, ready: @escaping () -> Bool, opened: @escaping () -> Void) {
        moved = (command, ready, opened)
        armed = true
    }

    mutating func cancel() {
        armed = false
    }

    mutating func quitApproved() {
        guard armed else { return }
        let moved = usable
        armed = false
        self.moved = nil
        guard let command = moved?.command ?? command(), spawn(command) else { return }
        moved?.opened()
    }
}
