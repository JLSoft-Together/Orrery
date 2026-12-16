import AppKit
import SwiftUI
import SwiftTerm
import OrreryUI

@MainActor
@Observable
final class TermFindModel {
    var text = ""
    var caseSensitive = false
    var regex = false
    var status: TerminalFindStatus = .none
    var focusTick = 0
    var onChange: (() -> Void)?
    var onNext: ((Bool) -> Void)?
    var onClose: (() -> Void)?

    var options: SearchOptions { SearchOptions(caseSensitive: caseSensitive, regex: regex, wholeWord: false) }

    var statusText: String? { TermFindModel.label(status) }

    static func label(_ status: TerminalFindStatus) -> String? {
        switch status {
        case .none, .found: nil
        case .notFound: L.s("find.none")
        case .matches(let current, let total, let capped):
            capped ? L.f("find.count", current, total) + "+" : L.f("find.count", current, total)
        case .message(let m): m
        }
    }

    func handle(_ key: FieldKey) -> Bool {
        switch key {
        case .submit: onNext?(true)
        case .altSubmit: onNext?(false)
        case .cancel: onClose?()
        case .up: onNext?(false)
        case .down: onNext?(true)
        default: return false
        }
        return true
    }
}

struct TermFindBarView: View {
    @Bindable var model: TermFindModel

    var body: some View {
        HStack(spacing: Space.xs) {
            FindBar(
                L.s("find.placeholder"), query: $model.text, status: model.statusText,
                onKey: { model.handle($0) }, previous: { model.onNext?(false) }, next: { model.onNext?(true) }
            )
            FilterChip("Aa", selected: model.caseSensitive) {
                model.caseSensitive.toggle()
                model.onChange?()
            }
            .help(L.s("terminal.find.case"))
            FilterChip(".*", selected: model.regex) {
                model.regex.toggle()
                model.onChange?()
            }
            .help(L.s("terminal.find.regex"))
            IconButton(.close, label: L.s("terminal.find.close")) { model.onClose?() }
        }
    }
}

@MainActor
final class TermFindBar: NSView, TerminalFindBar {
    weak var findBarDelegate: (any TerminalFindBarDelegate)?
    let model = TermFindModel()
    private var host: NSHostingView<AnyView>?
    private var last = ""

    init(theme: ThemeStore?) {
        super.init(frame: NSRect(x: 0, y: 0, width: 440, height: Size.button))
        if let theme {
            let h = NSHostingView(rootView: AnyView(TermFindBarView(model: model).environment(theme)))
            h.frame = bounds
            h.autoresizingMask = [.width, .height]
            addSubview(h)
            host = h
        }
        model.onChange = { [weak self] in self.map { $0.findBarDelegate?.findBarOptionsChanged($0) } }
        model.onNext = { [weak self] forward in self.map { $0.findBarDelegate?.findBar($0, findNext: forward) } }
        model.onClose = { [weak self] in self.map { $0.findBarDelegate?.findBarClose($0) } }
        observeText()
    }

    required init?(coder: NSCoder) { nil }

    var searchText: String {
        get { model.text }
        set { model.text = newValue }
    }

    var options: SearchOptions { model.options }
    var showsMatchCount: Bool { true }

    func setFindStatus(_ status: TerminalFindStatus) {
        model.status = status
    }

    func focusSearchField() {
        guard let field = host.flatMap({ Self.textField(in: $0) }) else { return }
        window?.makeFirstResponder(field)
    }

    private func observeText() {
        withObservationTracking {
            _ = model.text
        } onChange: { [weak self] in
            Task { @MainActor in
                guard let self else { return }
                if self.model.text != self.last {
                    self.last = self.model.text
                    self.findBarDelegate?.findBarSearchTextChanged(self)
                }
                self.observeText()
            }
        }
    }

    private static func textField(in view: NSView) -> NSTextField? {
        if let f = view as? NSTextField, f.isEditable { return f }
        for s in view.subviews { if let f = textField(in: s) { return f } }
        return nil
    }
}
