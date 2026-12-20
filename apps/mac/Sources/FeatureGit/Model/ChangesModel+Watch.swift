import Foundation
import OrreryBridge

extension ChangesModel {
    public var watching: Bool { watchHandle?.isActive == true }

    public func setVisible(_ on: Bool) {
        guard on != visible else { return }
        visible = on
        if on {
            startWatch()
            loadTask?.cancel()
            loadTask = Task { [weak self] in await self?.load() }
        } else {
            stopWatch()
        }
    }

    func startWatch() {
        if let h = watchHandle, !h.isActive {
            h.cancel()
            watchHandle = nil
        }
        guard watchHandle == nil, !repo.isEmpty else { return }
        let stream = AsyncStream<Void>.makeStream(bufferingPolicy: .bufferingNewest(1))
        guard let handle = watcher.watch(root: repo, onChange: { stream.continuation.yield() }) else { return }
        watchHandle = handle
        watchTask = Task { [weak self] in
            for await _ in stream.stream {
                guard let self, self.visible else { return }
                await self.load()
            }
        }
    }

    func stopWatch() {
        watchHandle?.cancel()
        watchHandle = nil
        watchTask?.cancel()
        watchTask = nil
        loadTask?.cancel()
        loadTask = nil
        numstatTask?.cancel()
        numstatTask = nil
    }
}
