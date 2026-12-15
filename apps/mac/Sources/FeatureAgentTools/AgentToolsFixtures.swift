import OrreryBridge

public enum AgentToolsFixtures {
    static func prompt(_ id: String, _ title: String, _ body: String, _ updated: Double) -> JSONValue {
        .object(["id": .string(id), "title": .string(title), "body": .string(body), "scope": .string("all"), "updatedAt": .number(updated)])
    }

    public static let replies: [String: JSONValue] = [
        "ccm:prompts-get": .object(["items": .array([
            prompt("a", "Review branch", "Review the diff on {branch} and list risks.", 1),
            prompt("b", "Write tests", "Add unit tests for the last change in {project}.", 2),
        ])]),
    ]
}
