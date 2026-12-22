import SwiftUI
import OrreryBridge
import Router

public protocol DropSink: Sendable {
    func dropped(paths: [String], into target: PaneTarget) async -> PaneInputResult
}

public struct PaneDropSink: DropSink {
    private let input: any PaneInput

    public init(input: any PaneInput) {
        self.input = input
    }

    public func dropped(paths: [String], into target: PaneTarget) async -> PaneInputResult {
        let text = DropPaths.text(paths)
        guard !text.isEmpty else { return .unavailable }
        return await input.insert(text, into: target)
    }
}

public struct FileDropModifier: ViewModifier {
    let target: PaneTarget
    let sink: any DropSink
    @Binding var targeted: Bool

    public func body(content: Content) -> some View {
        content.dropDestination(for: URL.self) { urls, _ in
            let paths = DropPaths.extract(urls)
            guard !paths.isEmpty else { return false }
            Task { _ = await sink.dropped(paths: paths, into: target) }
            return true
        } isTargeted: { targeted = $0 }
    }
}

struct WindowFileDrop: ViewModifier {
    let app: AppModel

    func body(content: Content) -> some View {
        content.dropDestination(for: URL.self) { urls, _ in
            app.pasteDroppedFiles(DropPaths.text(DropPaths.extract(urls)))
        }
    }
}

public extension View {
    func fileDrop(into target: PaneTarget, sink: any DropSink, targeted: Binding<Bool>) -> some View {
        modifier(FileDropModifier(target: target, sink: sink, targeted: targeted))
    }
}
