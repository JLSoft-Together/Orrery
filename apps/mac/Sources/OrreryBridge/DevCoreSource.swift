import Foundation

public actor DevCoreSource: SessionSource {
    public nonisolated let label: String
    public nonisolated let url: URL
    private var socket: URLSessionWebSocketTask?

    public init(url: URL) {
        self.url = url
        self.label = url.host().map { "\($0):\(url.port ?? 80)" } ?? url.absoluteString
    }

    public static func backoff(_ attempt: Int) -> Int {
        [1, 2, 5, 10, 15][min(max(attempt, 0), 4)]
    }

    public nonisolated func updates() -> AsyncStream<SourceUpdate> {
        AsyncStream(bufferingPolicy: .unbounded) { cont in
            let runner = Task { await self.run(cont) }
            cont.onTermination = { _ in runner.cancel() }
        }
    }

    public func send(_ text: String) async {
        try? await socket?.send(.string(text))
    }

    private func run(_ cont: AsyncStream<SourceUpdate>.Continuation) async {
        var attempt = 0
        while !Task.isCancelled {
            cont.yield(.state(.connecting))
            let session = URLSession(configuration: .ephemeral)
            let ws = session.webSocketTask(with: url)
            ws.maximumMessageSize = 64 << 20
            socket = ws
            ws.resume()
            var live = false
            await withTaskCancellationHandler {
                do {
                    while !Task.isCancelled {
                        let message = try await ws.receive()
                        let data: Data
                        switch message {
                        case .string(let s): data = Data(s.utf8)
                        case .data(let d): data = d
                        @unknown default: continue
                        }
                        if !live {
                            live = true
                            attempt = 0
                            cont.yield(.state(.live))
                        }
                        if let parsed = MonitorWire.parse(data) { cont.yield(.message(parsed)) }
                    }
                } catch {}
            } onCancel: {
                ws.cancel(with: .goingAway, reason: nil)
            }
            ws.cancel(with: .goingAway, reason: nil)
            session.invalidateAndCancel()
            socket = nil
            if Task.isCancelled { break }
            let delay = Self.backoff(attempt)
            attempt += 1
            cont.yield(.state(.offline(retryIn: delay)))
            try? await Task.sleep(for: .seconds(delay))
        }
        cont.finish()
    }
}
