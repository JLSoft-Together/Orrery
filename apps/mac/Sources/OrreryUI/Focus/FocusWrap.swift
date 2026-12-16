public enum FocusWrap {
    public static func index(at: Int, step: Int, count: Int) -> Int {
        guard count > 0 else { return -1 }
        if at < 0 { return step >= 0 ? 0 : count - 1 }
        let next = at + step
        return ((next % count) + count) % count
    }
}
