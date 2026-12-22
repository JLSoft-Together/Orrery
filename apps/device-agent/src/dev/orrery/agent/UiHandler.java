package dev.orrery.agent;

final class UiHandler {
    private UiHandler() {}

    static boolean available() {
        return UiConn.available();
    }

    static void handle(int tag, Frame.Reader in, Frame.Writer out) throws Exception {
        switch (tag) {
            case Frame.UI_TREE: {
                int flags = (int) in.u32();
                int max = in.i32();
                UiTree.Result r = UiConn.with(u -> UiTree.tree(u, flags, max));
                out.str(r.pkg).bool(r.cached).str(r.json);
                return;
            }
            case Frame.UI_FIND: {
                UiTree.Selector sel = new UiTree.Selector();
                sel.text = in.str();
                sel.textContains = in.str();
                sel.resourceId = in.str();
                sel.desc = in.str();
                sel.descContains = in.str();
                sel.cls = in.str();
                sel.clickable = in.i32();
                int limit = in.i32();
                if (sel.empty()) throw new Frame.Fail(Frame.E_FAILED, "selector is empty");
                String json = UiConn.with(u -> UiTree.find(u, sel, limit));
                out.str(json);
                return;
            }
            case Frame.UI_WAIT_IDLE: {
                int idle = in.i32();
                int timeout = in.i32();
                out.bool(UiConn.waitIdle(idle, timeout));
                return;
            }
            case Frame.UI_RELEASE:
                UiConn.close();
                return;
            default:
                throw new Frame.Fail(Frame.E_UNKNOWN_TAG, "ui tag " + tag);
        }
    }
}
