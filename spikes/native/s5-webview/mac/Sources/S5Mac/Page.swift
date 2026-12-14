import Foundation

enum Page {
    static let origin = URL(string: "http://127.0.0.1:4317/")!

    static func html(title: String = "app", color: String = "#2a6df4", badgeFlag: Bool = false) -> String {
        """
        <!doctype html><html><head><meta charset="utf-8"><title>\(title)</title></head>
        <body style="margin:0;font:14px -apple-system;background:\(color);color:#fff">
        <div style="padding:8px"><input id="inp" style="width:240px" placeholder="web input"><button id="btn">btn</button>
        <span id="st"></span></div>
        <div id="tall" style="height:8000px;background:linear-gradient(\(color),#fff)"></div>
        <script>
        window.__s = {keys: 0, last: '', clicks: 0, wheel: 0, frames: 0, recv: [], raf: false};
        addEventListener('keydown', e => { __s.keys++; __s.last = e.key + (e.metaKey ? '+meta' : '') + (e.ctrlKey ? '+ctrl' : ''); }, true);
        addEventListener('click', () => { __s.clicks++; }, true);
        addEventListener('wheel', () => { __s.wheel++; }, {passive: true, capture: true});
        window.__raf = on => { __s.raf = on; if (on) (function f() { __s.frames++; if (__s.raf) requestAnimationFrame(f); })(); };
        window.__ev = b => { for (let i = 0; i < b.length; i++) __s.recv.push(b[i]); };
        window.__evReset = () => { __s.recv = []; };
        window.__invokes = async n => {
          const lat = new Float64Array(n);
          for (let i = 0; i < n; i++) {
            const t = performance.now();
            await webkit.messageHandlers.bridge.postMessage({op: 'echo', i});
            lat[i] = performance.now() - t;
          }
          return Array.from(lat);
        };
        window.__frame = id => requestAnimationFrame(() => webkit.messageHandlers.bridge.postMessage({op: 'frame', id}));
        window.__state = () => ({y: scrollY, v: document.getElementById('inp').value, focus: document.hasFocus(),
          active: document.activeElement ? document.activeElement.id : '', dpr: devicePixelRatio, w: innerWidth, h: innerHeight});
        \(badgeFlag ? "" : "if (!(window.__ccmShell && __ccmShell.native && __ccmShell.native.badge)) webkit.messageHandlers.bridge.postMessage({op: 'badge', src: 'fallback'});")
        </script></body></html>
        """
    }
}
