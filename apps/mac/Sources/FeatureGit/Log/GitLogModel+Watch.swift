import Foundation
import OrreryBridge

extension GitLogModel {
    public var watching: Bool { watchHandle != nil }

    public func setVisible(_ on: Bool) {
        guard on != visible else { return }
        visible = on
        if on {
            startWatch()
            if started { refreshIfMoved() }
        } else {
            stopWatch()
        }
    }

    func startWatch() {
        guard visible, watchHandle == nil, let root = watchRoot, !root.isEmpty else { return }
        let stream = AsyncStream<Void>.makeStream(bufferingPolicy: .bufferingNewest(1))
        guard let handle = watcher.watch(root: root, onChange: { stream.continuation.yield() }) else { return }
        watchHandle = handle
        watchTask = Task { [weak self] in
            for await _ in stream.stream {
                guard let self, self.visible else { return }
                self.refreshIfMoved()
            }
        }
    }

    func stopWatch() {
        watchHandle?.cancel()
        watchHandle = nil
        watchTask?.cancel()
        watchTask = nil
    }
}
