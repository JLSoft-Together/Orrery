import SwiftUI
import AppKit

struct SelectFace: View {
    @Environment(ThemeStore.self) private var theme
    @Environment(\.isEnabled) private var enabled
    let value: String?
    let placeholder: String
    let hovering: Bool
    let open: Bool

    var body: some View {
        let p = theme.palette
        HStack(spacing: Space.md) {
            KitText(value ?? placeholder, .body, tone: value == nil || !enabled ? .tertiary : .primary).frame(maxWidth: .infinity, alignment: .leading)
            KitIcon(.chevronDown, size: .xs, tone: .tertiary)
        }
        .padding(.horizontal, Space.lg)
        .frame(height: Size.button)
        .shapeChrome(KitShape.control, fill: hovering ? p.hover.over(p.surface) : p.surface, stroke: p.line2, focused: open)
    }
}

public struct KitSelect: View {
    @MainActor static var present: (NSMenu, NSMenuItem?, NSView) -> Void = { menu, item, view in
        menu.popUp(positioning: item, at: NSPoint(x: 0, y: view.isFlipped ? view.bounds.height : 0), in: view)
    }

    @Environment(\.isEnabled) private var enabled
    @State private var hovering = false
    @State private var spot = MenuSpot()
    let label: String
    let id: String
    let placeholder: String
    let options: [SelectOption]
    @Binding var selection: String?

    public init(_ label: String, id: String, placeholder: String, options: [SelectOption], selection: Binding<String?>) {
        self.label = label
        self.id = id
        self.placeholder = placeholder
        self.options = options
        self._selection = selection
    }

    public var body: some View {
        Button { pop() } label: {
            SelectFace(value: options.first { $0.value == selection }?.label, placeholder: placeholder, hovering: hovering, open: false)
        }
        .buttonStyle(.plain)
        .focusEffectDisabled()
        .background { MenuSpotReader(spot: spot) }
        .dialogStop(enabled && !options.isEmpty, outline: KitShape.control, opensMenu: true) {
            DispatchQueue.main.async { popAnchored() }
        }
        .onHover { hovering = $0 }
        .kitID("select", id)
        .accessibilityLabel(label)
        .accessibilityValue(options.first { $0.value == selection }?.label ?? placeholder)
        .accessibilityHint(L.s("select.hint"))
    }

    private func pop() {
        if let event = NSApp.currentEvent, [.leftMouseDown, .leftMouseUp].contains(event.type), let view = event.window?.contentView {
            NSMenu.popUpContextMenu(menu(), with: event, for: view)
        } else {
            popAnchored()
        }
    }

    private func popAnchored() {
        guard let view = spot.view, view.window != nil else { return }
        let built = menu()
        Self.present(built, built.items.first { $0.state == .on }, view)
    }

    private func menu() -> NSMenu {
        let menu = NSMenu()
        menu.autoenablesItems = false
        for o in options {
            let sink = SelectSink(o.value) { selection = $0 }
            let item = NSMenuItem(title: o.label, action: #selector(SelectSink.run(_:)), keyEquivalent: "")
            item.target = sink
            item.representedObject = sink
            item.isEnabled = !o.disabled
            item.state = o.value == selection ? .on : .off
            menu.addItem(item)
        }
        return menu
    }
}

final class SelectSink: NSObject {
    let value: String
    let handler: (String) -> Void

    init(_ value: String, _ handler: @escaping (String) -> Void) {
        self.value = value
        self.handler = handler
    }

    @objc func run(_ sender: Any?) {
        handler(value)
    }
}

public struct KitCombobox: View {
    @Environment(ThemeStore.self) private var theme
    @State private var hovering = false
    @State private var model: SelectModel
    @State private var query = ""
    let label: String
    let id: String
    let placeholder: String
    let searchPlaceholder: String
    @Binding var selection: String?

    public init(_ label: String, id: String, placeholder: String, searchPlaceholder: String, options: [SelectOption], selection: Binding<String?>) {
        self.label = label
        self.id = id
        self.placeholder = placeholder
        self.searchPlaceholder = searchPlaceholder
        self._selection = selection
        let at = options.firstIndex { $0.value == selection.wrappedValue }
        self._model = State(initialValue: SelectModel(options: options, selected: at, searchable: true))
    }

    public var body: some View {
        Button {
            model.open()
            query = ""
        } label: {
            SelectFace(value: model.selectedLabel, placeholder: placeholder, hovering: hovering, open: model.isOpen)
        }
        .buttonStyle(.plain)
        .focusEffectDisabled()
        .dialogStop(outline: KitShape.control, opensMenu: true) {
            model.open()
            query = ""
        }
        .onHover { hovering = $0 }
        .popover(isPresented: Binding(get: { model.isOpen }, set: { if !$0 { model.close() } }), arrowEdge: .bottom) { list }
        .kitID("combobox", id)
        .accessibilityLabel(label)
        .accessibilityValue(model.selectedLabel ?? placeholder)
        .accessibilityHint(L.s("select.hint"))
    }

    private func key(_ k: FieldKey) -> Bool {
        switch k {
        case .down: model.moveActive(1)
        case .up: model.moveActive(-1)
        case .pageDown: model.edge(last: true)
        case .pageUp: model.edge(last: false)
        case .submit:
            if model.commit() != nil { selection = model.options[model.selected ?? 0].value }
        case .cancel: model.close()
        default: return false
        }
        return true
    }

    private var list: some View {
        let p = theme.palette
        return VStack(spacing: 0) {
            KitTextField(searchPlaceholder, text: $query, icon: .search, autoFocus: true, appearance: .bare, onKey: key)
                .padding(.horizontal, Space.lg)
                .frame(height: Size.row)
                .hairline(.bottom)
            if model.noResults {
                KitText(L.s("select.noResults"), .small, tone: .tertiary).padding(Space.xl)
            } else {
                ScrollView {
                    LazyVStack(spacing: 0) {
                        ForEach(model.visible, id: \.self) { i in
                            let o = model.options[i]
                            Button {
                                model.active = i
                                if model.commit() != nil { selection = o.value }
                            } label: {
                                HStack(spacing: Space.md) {
                                    KitText(o.label, .body, tone: o.disabled ? .tertiary : .primary).frame(maxWidth: .infinity, alignment: .leading)
                                    if model.selected == i { KitIcon(.check, size: .sm, tone: .accent) }
                                }
                                .padding(.horizontal, Space.lg)
                                .frame(height: Size.row)
                                .background(model.active == i ? p.selected.color : Color.clear)
                                .contentShape(Rectangle())
                            }
                            .buttonStyle(.plain)
                            .disabled(o.disabled)
                            .accessibilityLabel(o.label)
                            .accessibilityAddTraits(model.selected == i ? [.isButton, .isSelected] : .isButton)
                        }
                    }
                }
                .frame(maxHeight: Size.paletteList)
            }
        }
        .frame(width: Size.selectList)
        .background(p.raised.color)
        .onChange(of: query) { _, q in
            model.filter = q
            model.active = model.visible.first { !model.options[$0].disabled }
        }
    }
}
