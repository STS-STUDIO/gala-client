import Cocoa
import WebKit

final class CheckoutDelegate: NSObject, NSApplicationDelegate, WKNavigationDelegate, NSWindowDelegate {
    let urlString: String
    var window: NSWindow!
    var webView: WKWebView!

    init(urlString: String) {
        self.urlString = urlString
    }

    func applicationDidFinishLaunching(_ notification: Notification) {
        NSApp.setActivationPolicy(.accessory)
        let rect = NSRect(x: 0, y: 0, width: 980, height: 720)
        window = NSWindow(
            contentRect: rect,
            styleMask: [.titled, .closable, .resizable],
            backing: .buffered,
            defer: false
        )
        window.title = "Gala Client — PayNow Checkout"
        window.minSize = NSSize(width: 840, height: 600)
        window.appearance = NSAppearance(named: .darkAqua)
        window.backgroundColor = NSColor(calibratedRed: 0.08, green: 0.09, blue: 0.12, alpha: 1.0)
        window.isReleasedWhenClosed = false
        window.delegate = self
        window.center()
        window.level = .floating
        window.collectionBehavior = [.moveToActiveSpace, .fullScreenAuxiliary]

        let config = WKWebViewConfiguration()
        webView = WKWebView(frame: rect, configuration: config)
        webView.navigationDelegate = self
        webView.autoresizingMask = [.width, .height]
        window.contentView = webView

        if let url = URL(string: urlString) {
            webView.load(URLRequest(url: url))
        }
        window.makeKeyAndOrderFront(nil)
        window.orderFrontRegardless()
        NSApp.activate(ignoringOtherApps: true)
    }

    func webView(_ webView: WKWebView, didFinish navigation: WKNavigation!) {
        guard let current = webView.url?.absoluteString else { return }
        if current.contains("galaclient.com/store") && current.contains("checkout=success") {
            DispatchQueue.main.asyncAfter(deadline: .now() + 0.6) {
                NSApp.terminate(nil)
            }
        } else if current.contains("galaclient.com/store") && current.contains("checkout=cancel") {
            NSApp.terminate(nil)
        }
    }

    func windowWillClose(_ notification: Notification) {
        NSApp.terminate(nil)
    }
}

guard CommandLine.arguments.count > 1 else {
    fputs("Usage: gala-checkout-webview <url>\n", stderr)
    exit(1)
}

let app = NSApplication.shared
let delegate = CheckoutDelegate(urlString: CommandLine.arguments[1])
app.delegate = delegate
app.run()
