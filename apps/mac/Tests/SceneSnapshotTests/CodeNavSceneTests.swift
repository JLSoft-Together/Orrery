import XCTest
import SwiftUI
import OrreryBridge
@testable import OrreryUI
@testable import FeatureFiles
@testable import FeatureGit

@MainActor
final class CodeNavSceneTests: XCTestCase {
    override func setUp() async throws {
        FontRegistry.registerBundled()
    }

    func testFindInFolder() async {
        let hit: (String, Int, String) -> JSONValue = { path, line, text in
            .object(["path": .string(path), "line": .number(Double(line)), "col": .number(1), "text": .string(text)])
        }
        let channels = FakeChannels(["ccm:search": .object(["ok": .bool(true), "truncated": .bool(true), "matches": .array([
            hit("src/fold.rs", 3, "pub struct FoldState {"), hit("src/fold.rs", 16, "pub fn toggle(&mut self, id: &str) -> bool {"), hit("src/prefs.rs", 8, "let fold = load();"),
        ])])])
        await SceneHarness.run(SceneSpec(id: "files-find", width: 1000, height: 560, themes: [.orreryLight, .orreryDark])) { _, _ in
            let root = WorkspaceSceneTests.repo
            let hub = ChannelHub(channels: channels)
            let model = FilesModel(root: root, source: SampleFileSource(), desk: EditorDesk(hub: hub))
            await model.start()
            await model.open(root + "/src/fold.rs")
            await model.show(.search)
            model.finder.text = "fold"
            await model.finder.search()
            return FilesView(model: model)
        }
    }

    func testCompareWorktrees() async {
        let channels = FakeChannels([
            "ccm:wt-diff": .object(["ok": .bool(true), "files": .array([
                .object(["path": .string("src/fold.rs"), "status": .string("M"), "added": .number(2), "removed": .number(1), "binary": .bool(false)]),
                .object(["path": .string("docs/ghi chú.md"), "status": .string("A"), "added": .number(8), "removed": .number(0), "binary": .bool(false)]),
            ]), "truncated": .bool(false)]),
            "ccm:wt-file-diff": .object(["ok": .bool(true), "tooLarge": .bool(false), "text": .string("@@ -1,3 +1,4 @@\n pub struct FoldState {\n-    open: bool,\n+    open: HashSet<String>,\n+    pinned: bool,\n }")]),
        ])
        await SceneHarness.run(SceneSpec(id: "git-wt-compare", width: 1000, height: 720, themes: [.orreryLight, .orreryDark])) { _, _ in
            let model = WorktreeModel(channels: channels, git: SampleGitSource())
            model.setRepo("/Users/dev/work/orrery")
            await model.show()
            model.toggleCross()
            await model.cross?.start()
            if let first = model.cross?.files.value?.files.first { await model.cross?.select(first) }
            return WorktreeDialog(model: model)
        }
    }

    func testTextCompare() async {
        await SceneHarness.run(SceneSpec(id: "text-compare", width: 1000, height: 720, themes: [.orreryLight, .orreryDark])) { _, _ in
            let model = TextCompareModel()
            model.left = "alpha\nbeta\ngamma\n"
            model.right = "alpha\nbeta 2\ngamma\ndelta\n"
            await model.run()
            return TextCompareDialog(model: model) {}
        }
    }

    func testOutline() async throws {
        let dir = FileManager.default.temporaryDirectory.appendingPathComponent("m8-scene")
        try? FileManager.default.removeItem(at: dir)
        try FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: dir) }
        let text = "# Ghi chú\n\nĐoạn **đậm** và [liên kết](https://example.com).\n\n## Việc cần làm\n\n- một\n- hai\n\n## Kết\n"
        try text.write(to: dir.appendingPathComponent("notes.md"), atomically: true, encoding: .utf8)
        await SceneHarness.run(SceneSpec(id: "files-outline", width: 1100, height: 520, themes: [.orreryLight, .orreryDark], settle: 0.8)) { _, _ in
            let model = FilesModel(root: dir.path, source: LocalFileSource())
            await model.start()
            await model.open(dir.path + "/notes.md")
            await model.show(.outline)
            await model.refreshOutline()
            return FilesView(model: model)
        }
    }

    func testTodoList() async {
        let channels = FakeChannels(["ccm:search": .object(["ok": .bool(true), "matches": .array([
            .object(["path": .string("src/fold.rs"), "line": .number(12), "col": .number(4), "text": .string("// TODO: save fold state")]),
            .object(["path": .string("src/prefs.rs"), "line": .number(40), "col": .number(4), "text": .string("// FIXME: migrate old keys")]),
        ])])])
        await SceneHarness.run(SceneSpec(id: "files-todo", width: 1000, height: 440, themes: [.orreryLight, .orreryDark])) { _, _ in
            let root = WorkspaceSceneTests.repo
            let model = FilesModel(root: root, source: SampleFileSource(), desk: EditorDesk(hub: ChannelHub(channels: channels)))
            await model.start()
            await model.show(.todo)
            return FilesView(model: model)
        }
    }

    func testMarkdownAndJsonPreview() async {
        let markdown = DocPreview.build(.markdown, "# Ghi chú\n\nĐoạn **đậm** và [liên kết](https://example.com).\n\n## Việc cần làm\n\n- một\n- hai\n")
        let json = DocPreview.build(.json, #"{"name": "orrery", "tags": ["a", "b"], "on": true}"#)
        await SceneHarness.run(SceneSpec(id: "files-preview", width: 900, height: 360, themes: [.orreryLight, .orreryDark])) { _, _ in
            HStack(spacing: 0) {
                DocPreviewPane(kind: .markdown, source: { nil }, stamp: "m", preset: markdown)
                DocPreviewPane(kind: .json, source: { nil }, stamp: "j", preset: json).hairline(.leading)
            }
        }
    }
}
