import Foundation
import OrreryBridge

extension RunModel {
    func scheduleScan(_ session: String) {
        scanDirty.insert(session)
        guard scanTasks[session] == nil else { return }
        scanTasks[session] = Task { [weak self] in
            while let self, self.scanDirty.contains(session) {
                try? await Task.sleep(for: self.scanDelay)
                self.scanDirty.remove(session)
                guard let input = self.problems.scanInput(session) else { continue }
                let scan = self.scanner
                let found = await Task.detached(priority: .utility) { scan(input.lines, input.cwd) }.value
                let mask = self.mask
                self.problems.setScanned(session, found.map {
                    BuildProblem(file: $0.file, line: $0.line, col: $0.col, message: mask($0.message), severity: $0.severity)
                }, input: input)
            }
            self?.scanTasks[session] = nil
        }
    }

    public func finishScans() async {
        while let task = scanTasks.values.first { await task.value }
    }
}
