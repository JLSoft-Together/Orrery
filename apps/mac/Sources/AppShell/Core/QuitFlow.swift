import AppKit

@MainActor
final class QuitFlow {
    struct Ports {
        var flush: () async -> Bool
        var ask: (@escaping @MainActor @Sendable (Bool) -> Void) -> Bool
        var marks: () -> [String: UInt64]
        var fallback: () -> Bool
        var settle: (Bool) -> Void
    }

    nonisolated static let tick: Duration = .seconds(1)
    nonisolated static let maxTicks = 45

    private(set) var asking = false
    private let ports: Ports
    private let tick: Duration
    private let maxTicks: Int
    private var token = 0
    private var stuck = false
    private var deadline: Task<Void, Never>?

    init(ports: Ports, tick: Duration = QuitFlow.tick, maxTicks: Int = QuitFlow.maxTicks) {
        self.ports = ports
        self.tick = tick
        self.maxTicks = maxTicks
    }

    func begin() -> Bool {
        guard !asking else { return false }
        asking = true
        run()
        return true
    }

    func approve() {
        guard asking else { return }
        finish(true)
    }

    private func run() {
        token += 1
        let mine = token
        arm(mine)
        Task {
            let known = await ports.flush()
            guard mine == token, asking else { return }
            guard known else {
                finish(ports.fallback())
                return
            }
            let before = ports.marks()
            let accepted = ports.ask { [self] ok in answered(ok, mine, before) }
            if !accepted { finish(stuck ? ports.fallback() : false) }
        }
    }

    private func answered(_ ok: Bool, _ mine: Int, _ before: [String: UInt64]) {
        stuck = false
        guard mine == token, asking else { return }
        if ok, ports.marks().contains(where: { before[$0.key] != $0.value }) {
            run()
            return
        }
        finish(ok)
    }

    private func arm(_ mine: Int) {
        deadline?.cancel()
        deadline = Task {
            for _ in 0..<maxTicks {
                try? await Task.sleep(for: tick)
                guard !Task.isCancelled, mine == token, asking else { return }
            }
            stuck = true
            finish(ports.fallback())
        }
    }

    private func finish(_ ok: Bool) {
        token += 1
        asking = false
        deadline?.cancel()
        deadline = nil
        ports.settle(ok)
    }
}

enum AppQuit {
    @MainActor
    static func request() {
        RunLoop.main.perform(inModes: [.common]) {
            MainActor.assumeIsolated { NSApp.terminate(nil) }
        }
    }

    @MainActor
    static func reply(_ ok: Bool) {
        RunLoop.main.perform(inModes: [.common]) {
            MainActor.assumeIsolated { NSApp.reply(toApplicationShouldTerminate: ok) }
        }
    }
}
