import Foundation

public enum AgentMask {
    static let hidden = "••••"

    private static let rules: [(NSRegularExpression, String)] = [
        (regex(#"-----BEGIN [A-Z ]*PRIVATE KEY-----[\s\S]*?(-----END [A-Z ]*PRIVATE KEY-----|$)"#), "••••"),
        (regex(#"\b(sk-|gh[pousr]_|github_pat_|glpat-|xox[abprs]-|AKIA|AIza)[A-Za-z0-9_\-]{8,}"#), "$1••••"),
        (regex(#"\b(Bearer|Basic|token)(\s+)(?=[A-Za-z._~+/=\-]{0,200}[0-9])[A-Za-z0-9._~+/=\-]{8,}"#, [.caseInsensitive]), "$1$2••••"),
        (regex(#"(\b(?:authorization|x-api-key|api-key|cookie|private-token)\b["']?\s*[:=]\s*["']?(?:(?:Bearer|Basic|token)\s+)?)(?!Bearer\b|Basic\b|token\b|••••|\$\{)[^\s"',}]+"#, [.caseInsensitive]), "$1••••"),
        (regex(#"([A-Za-z0-9_]*(?:token|secret|password|passwd|api[_\-]?key|access[_\-]?key|private[_\-]?key|credential|_PAT(?![A-Za-z]))[A-Za-z0-9_]*["']?\s*[:=]\s*["']?)(?!••••|\$\{|-[a-z]{1,8}\})[^\s"',}&]+"#, [.caseInsensitive]), "$1••••"),
        (regex(#"(--(?:token|secret|password|api-key|apikey|key)(?:\s+|=)["']?)(?!••••|\$\{)[^\s"']+"#, [.caseInsensitive]), "$1••••"),
        (regex(#"(://)[^/\s:@"']+(?::[^/\s@"']*)?@"#), "$1••••@"),
        (regex(#"([?&](?:key|token|access_token|api_key|apikey|secret|sig|signature|auth|code|password)=)[^&\s"']+"#, [.caseInsensitive]), "$1••••"),
    ]

    private static func regex(_ pattern: String, _ options: NSRegularExpression.Options = []) -> NSRegularExpression {
        try! NSRegularExpression(pattern: pattern, options: options)
    }

    public static func mask(_ text: String) -> String {
        var out = text
        for (rule, template) in rules {
            out = rule.stringByReplacingMatches(in: out, range: NSRange(out.startIndex..., in: out), withTemplate: template)
        }
        return out
    }
}
