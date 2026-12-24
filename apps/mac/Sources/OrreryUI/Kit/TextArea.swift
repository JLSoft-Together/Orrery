import SwiftUI
import AppKit

public enum TextAreaMetrics {
    public static func height(content: CGFloat, lineHeight: CGFloat, inset: CGFloat, minLines: Int, maxLines: Int) -> CGFloat {
        let lo = lineHeight * CGFloat(max(minLines, 1)) + inset * 2
        let hi = lineHeight * CGFloat(max(maxLines, minLines, 1)) + inset * 2
        return min(max(content + inset * 2, lo), hi)
    }
}

public enum TextAreaHistory: Sendable, Equatable {
    case older, newer
}

public struct KitTextArea: View {
    @Environment(ThemeStore.self) private var theme
    @State private var content: CGFloat = 0
    let placeholder: String
    @Binding var text: String
    let disabled: Bool
    let id: String
    let minLines: Int
    let maxLines: Int
    let enterSubmits: Bool
    let onPasteImage: ((NSImage) -> Void)?
    let onHistory: ((TextAreaHistory) -> Bool)?
    let submit: () -> Void

    public init(
        _ placeholder: String, text: Binding<String>, disabled: Bool = false, id: String = "textarea", minLines: Int = 2, maxLines: Int = 6, enterSubmits: Bool = false,
        onPasteImage: ((NSImage) -> Void)? = nil, onHistory: ((TextAreaHistory) -> Bool)? = nil, submit: @escaping () -> Void
    ) {
        self.placeholder = placeholder
        self._text = text
        self.disabled = disabled
        self.id = id
        self.minLines = minLines
        self.maxLines = maxLines
        self.enterSubmits = enterSubmits
        self.onPasteImage = onPasteImage
        self.onHistory = onHistory
        self.submit = submit
    }

    public var body: some View {
        let lineHeight = ceil(TypeStyle.body.nsFont.boundingRectForFont.height)
        let h = TextAreaMetrics.height(content: content, lineHeight: lineHeight, inset: Space.sm, minLines: minLines, maxLines: maxLines)
        ZStack(alignment: .topLeading) {
            if text.isEmpty {
                KitText(placeholder, .body, tone: .tertiary, lines: 2)
                    .padding(.horizontal, Space.md + Space.xs)
                    .padding(.vertical, Space.sm)
                    .allowsHitTesting(false)
                    .accessibilityHidden(true)
            }
            AreaRepresentable(
                text: $text, palette: theme.palette, label: placeholder, id: KitID.part("textarea", id, "input"), disabled: disabled, enterSubmits: enterSubmits,
                onHeight: { if abs($0 - content) > 0.5 { content = $0 } }, onPasteImage: onPasteImage, onHistory: onHistory, submit: submit
            )
        }
        .frame(height: h)
        .elevation(.hairline, surface: .sunken, radius: Radius.control)
        .opacity(disabled ? 0.6 : 1)
        .accessibilityElement(children: .contain)
        .kitID("textarea", id)
    }
}

struct AreaRepresentable: NSViewRepresentable {
    @Environment(\.dialogRing) private var ring
    @Binding var text: String
    let palette: Palette
    let label: String
    let id: String
    let disabled: Bool
    let enterSubmits: Bool
    let onHeight: (CGFloat) -> Void
    let onPasteImage: ((NSImage) -> Void)?
    let onHistory: ((TextAreaHistory) -> Bool)?
    let submit: () -> Void

    func makeCoordinator() -> AreaCoordinator { AreaCoordinator() }

    func makeNSView(context: Context) -> NSScrollView {
        let scroll = NSScrollView()
        scroll.drawsBackground = false
        scroll.hasVerticalScroller = true
        scroll.hasHorizontalScroller = false
        scroll.autohidesScrollers = true
        scroll.borderType = .noBorder
        let tv = SubmitTextView()
        tv.isRichText = false
        tv.allowsUndo = true
        tv.drawsBackground = false
        tv.font = TypeStyle.body.nsFont
        tv.isVerticallyResizable = true
        tv.isHorizontallyResizable = false
        tv.autoresizingMask = [.width]
        tv.textContainer?.widthTracksTextView = true
        tv.textContainerInset = NSSize(width: Space.md, height: Space.sm)
        tv.isAutomaticQuoteSubstitutionEnabled = false
        tv.isAutomaticDashSubstitutionEnabled = false
        tv.delegate = context.coordinator
        scroll.documentView = tv
        context.coordinator.view = tv
        return scroll
    }

    func updateNSView(_ scroll: NSScrollView, context: Context) {
        guard let tv = scroll.documentView as? SubmitTextView else { return }
        let c = context.coordinator
        c.text = $text
        c.onHeight = onHeight
        tv.submit = submit
        tv.enterSubmits = enterSubmits
        tv.onPasteImage = onPasteImage
        tv.onHistory = onHistory
        tv.isEditable = !disabled
        tv.isSelectable = true
        tv.textColor = palette.ink.nsColor
        tv.insertionPointColor = palette.accent.nsColor
        tv.setAccessibilityLabel(label)
        tv.setAccessibilityIdentifier(id)
        if tv.string != text, !tv.hasMarkedText() { tv.string = text }
        ring?.add(tv)
        c.report()
    }
}

@MainActor
final class AreaCoordinator: NSObject, NSTextViewDelegate {
    var text: Binding<String> = .constant("")
    var onHeight: (CGFloat) -> Void = { _ in }
    weak var view: SubmitTextView?

    func textDidChange(_ notification: Notification) {
        guard let tv = notification.object as? NSTextView else { return }
        if !tv.hasMarkedText() { text.wrappedValue = tv.string }
        report()
    }

    func report() {
        guard let tv = view, let lm = tv.layoutManager, let tc = tv.textContainer else { return }
        lm.ensureLayout(for: tc)
        let h = lm.usedRect(for: tc).height
        DispatchQueue.main.async { [onHeight] in onHeight(h) }
    }
}

final class SubmitTextView: NSTextView, DialogStopping {
    var stopEnabled: Bool { isEditable }
    var holdsFocus: Bool { window?.firstResponder === self }
    var press: (() -> Void)? { nil }

    func takeFocus() {
        window?.makeFirstResponder(self)
    }

    var submit: () -> Void = {}
    var enterSubmits = false
    var onPasteImage: ((NSImage) -> Void)?
    var onHistory: ((TextAreaHistory) -> Bool)?

    override func keyDown(with event: NSEvent) {
        let flags = event.modifierFlags.intersection(.deviceIndependentFlagsMask)
        if !hasMarkedText(), event.keyCode == 36 || event.keyCode == 76, flags.contains(.command) {
            submit()
            return
        }
        if enterSubmits, !hasMarkedText(), event.keyCode == 36 || event.keyCode == 76 {
            if flags.isDisjoint(with: [.shift, .control, .option]) { submit() } else { insertNewline(nil) }
            return
        }
        if !hasMarkedText(), flags.isEmpty, let history = onHistory {
            let atStart = selectedRange().location == 0 && selectedRange().length == 0
            let atEnd = selectedRange().location == (string as NSString).length
            if event.keyCode == 126, atStart, history(.older) { return }
            if event.keyCode == 125, atEnd, history(.newer) { return }
        }
        super.keyDown(with: event)
    }

    override func paste(_ sender: Any?) {
        if let onPasteImage, let img = NSPasteboard.general.readObjects(forClasses: [NSImage.self])?.first as? NSImage,
           NSPasteboard.general.string(forType: .string) == nil {
            onPasteImage(img)
            return
        }
        pasteAsPlainText(sender)
    }
}
