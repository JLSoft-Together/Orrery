import CoreGraphics

extension Dim {
    public enum RailRows {
        public static let worktree: CGFloat = 42
        public static let worktreeTitleGap: CGFloat = 2
        public static let projectRadius: CGFloat = 8
    }

    public enum StatusMark {
        public static let stepMs = 100
        public static let arc: Double = 0.25
        public static let idleRing: CGFloat = AgentMark.errorDotLarge
        public static let framePad: CGFloat = 4
    }

    public enum TermFit {
        public static let maxSpacing: CGFloat = 1.3
        public static let step: CGFloat = 0.01
        public static let probe = "ẨẬẲỀỂỄỆỔỘỞỠỢỬỮỰỴ"
        public static let minContrast: Double = 4.5
        public static let spacingUnset = 1.0
    }

    public enum ChatSend {
        public static let button: CGFloat = 28
        public static let icon: CGFloat = 14
        public static let chipGap: CGFloat = 4
    }
}
