import AppKit
import COrrery
import S2Core

setvbuf(stdout, nil, _IOLBF, 0)
let opts = Opts.parse()
nonisolated(unsafe) var keep: (Harness, Runner)?
let app = NSApplication.shared
app.setActivationPolicy(.regular)
DispatchQueue.main.async {
    MainActor.assumeIsolated {
        let harness = Harness(opts)
        let runner = Runner(harness)
        keep = (harness, runner)
        harness.build()
        runner.run()
    }
}
app.run()
