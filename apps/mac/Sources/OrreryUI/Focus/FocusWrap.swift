import OrreryBridge

public enum FocusWrap {
    public static func index(at: Int, step: Int, count: Int) -> Int {
        guard count > 0 else { return -1 }
        guard at >= 0 else { return ShortcutsBridge.wrapIndex(at: at, step: step, count: count) }
        let folded = ((step % count) + count) % count
        return ShortcutsBridge.wrapIndex(at: at, step: folded, count: count)
    }
}
