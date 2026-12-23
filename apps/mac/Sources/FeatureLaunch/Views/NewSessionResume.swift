import SwiftUI
import OrreryBridge
import OrreryUI

extension NewSessionSheet {
    @ViewBuilder var resumeGroup: some View {
        let view = model.resumeView
        if !view.isHidden {
            FieldGroup(L.s("launch.resume")) {
                if !view.loaded && model.resumeTimedOut {
                    HStack(spacing: Space.sm) {
                        InlineNote(L.s("launch.resume.error"), tone: .status(.error), icon: .error)
                        KitButton(L.s("action.retry"), variant: .ghost, size: .xs, id: "launch-resume-retry") { model.retryResume() }
                    }
                    .kitID("launch", "resume-error")
                } else if !view.loaded {
                    VStack(alignment: .leading, spacing: Space.md) {
                        Shimmer(width: 180)
                        Shimmer(width: 130)
                    }
                    .accessibilityLabel(L.s("state.loading"))
                    .kitID("launch", "resume-loading")
                    .task {
                        try? await Task.sleep(for: .seconds(LaunchResume.loadTimeout))
                        if !Task.isCancelled { model.resumeTimedOut = true }
                    }
                } else {
                    VStack(spacing: Space.xxs) {
                        ForEach(view.rows) { item in resumeRow(item) }
                        if view.more > 0 {
                            KitButton(L.f("launch.resume.more", view.more), variant: .ghost, size: .xs, id: "launch-resume-more") {
                                model.resumeExpanded = true
                            }
                        }
                    }
                }
            }
        }
    }

    private func resumeRow(_ item: LaunchResumeItem) -> some View {
        Button {
            if let request = model.resumeRequest(item) { create(request) }
        } label: {
            HStack(spacing: Space.sm) {
                KitIcon(.history, size: .sm, tone: .tertiary)
                KitText(item.title, .small, tone: .secondary, truncation: .tail)
                Spacer(minLength: 0)
                if let started = item.started { KitText(Format.age(started), .monoSmall, tone: .tertiary) }
            }
            .frame(height: Dim.Launch.recentRow)
            .contentShape(Rectangle())
        }
        .buttonStyle(.plain)
        .focusEffectDisabled()
        .kitFocusable(model.block == nil, outline: KitShape.control) {
            if let request = model.resumeRequest(item) { create(request) }
        }
        .disabled(model.block != nil)
        .accessibilityLabel(L.f("launch.resume.open", item.title))
        .kitID("launch", "resume-\(item.id)")
    }

    @ViewBuilder var quickGroup: some View {
        FieldGroup(L.s("launch.quick")) {
            VStack(spacing: Space.xxs) {
                ForEach(model.quickRows) { row in quickRow(row) }
                if model.urlField { urlField }
            }
        }
    }

    @ViewBuilder private var urlField: some View {
        VStack(alignment: .leading, spacing: Space.xs) {
            HStack(spacing: Space.sm) {
                KitTextField(L.s("launch.url.placeholder"), text: $model.urlDraft, icon: .globe, autoFocus: true, id: "launch-url") { submitURL() }
                KitButton(L.s("launch.url.open"), variant: .primary, size: .xs, disabled: model.urlDraft.isEmpty, id: "launch-url-open") { submitURL() }
            }
            if model.urlInvalid {
                InlineNote(L.s("launch.url.invalid"), tone: .status(.error), icon: .error)
            }
        }
        .kitID("launch", "url")
    }

    private func submitURL() {
        if let action = model.submitUrl() { quick(action) }
    }

    private func quickRow(_ row: LaunchQuickRow) -> some View {
        Button {
            if let action = model.quickAction(row.kind) { quick(action) }
        } label: {
            HStack(spacing: Space.sm) {
                KitIcon(Self.quickIcon(row.kind), size: .sm, tone: row.enabled ? .secondary : .tertiary)
                KitText(L.s(row.kind.titleKey), .small, tone: row.enabled ? .secondary : .tertiary)
                Spacer(minLength: 0)
                if let reason = row.reason {
                    KitText(L.s(reason), .small, tone: .tertiary, truncation: .tail)
                } else if row.kind == .devUrl, let url = model.devUrlValue {
                    KitText(LaunchWebURL.display(url), .monoSmall, tone: .tertiary, truncation: .middle)
                }
            }
            .frame(height: Dim.Launch.recentRow)
            .contentShape(Rectangle())
        }
        .buttonStyle(.plain)
        .focusEffectDisabled()
        .kitFocusable(row.enabled, outline: KitShape.control) {
            if let action = model.quickAction(row.kind) { quick(action) }
        }
        .disabled(!row.enabled)
        .accessibilityLabel(L.s(row.kind.titleKey))
        .kitID("launch", "quick-\(row.id)")
    }

    static func quickIcon(_ kind: LaunchQuickKind) -> Icon {
        switch kind {
        case .devUrl, .browser: .globe
        case .files: .file
        case .changes: .diff
        case .log: .branch
        case .browse, .home: .folder
        }
    }
}
