import UIKit

/// twinui-links on iOS: UIApplication opens each URL, with iOS's spelling of a text's body.
enum TwinLinks {
    static func install() {
        installLinksPlatform(platform: Adapter())
    }

    private final class Adapter: LinksPlatform, @unchecked Sendable {
        func open(url: String) -> Bool {
            // iOS writes the body as sms:NUMBER&body=…, not ?body=.
            let spelled = url.hasPrefix("sms:") ? url.replacingOccurrences(of: "?body=", with: "&body=") : url
            guard let target = URL(string: spelled) else { return false }
            DispatchQueue.main.async { UIApplication.shared.open(target) }
            return true
        }
    }
}
