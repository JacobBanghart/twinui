import MessageUI
import UIKit

/// twinui-links on iOS: UIApplication opens each URL, with iOS's spelling of a text's body; a
/// text to several people goes through the message sheet (MFMessageComposeViewController).
enum TwinLinks {
    static func install() {
        installLinksPlatform(platform: Adapter())
    }

    private final class Adapter: LinksPlatform, @unchecked Sendable {
        func openUrl(id: UInt64, url: String) {
            guard let target = URL(string: Self.spelled(url)) else { return linksOpenFinished(id: id, opened: false) }
            // Only open's answer knows: an iPad takes the call and has no dialer.
            DispatchQueue.main.async {
                UIApplication.shared.open(target) { opened in linksOpenFinished(id: id, opened: opened) }
            }
        }

        /// iOS writes a text's body as sms:NUMBER&body=…, not ?body=, and has no geo: scheme (a place
        /// is Apple Maps' URL, which opens the app, or the web where it's gone).
        private static func spelled(_ url: String) -> String {
            if url.hasPrefix("sms:") { return url.replacingOccurrences(of: "?body=", with: "&body=") }
            if let query = url.range(of: "?q=").map({ url[$0.upperBound...] }), url.hasPrefix("geo:") {
                return "https://maps.apple.com/?q=\(query)"
            }
            return url
        }

        func composeText(recipients: [String], body: String) {
            DispatchQueue.main.async {
                let scenes = UIApplication.shared.connectedScenes.compactMap { $0 as? UIWindowScene }
                var top = scenes.flatMap(\.windows).first(where: \.isKeyWindow)?.rootViewController
                while let presented = top?.presentedViewController { top = presented }
                guard MFMessageComposeViewController.canSendText(), let top else {
                    return linksTextFinished(result: .unavailable)
                }
                let composer = MFMessageComposeViewController()
                composer.recipients = recipients
                composer.body = body
                composer.messageComposeDelegate = Composer.shared
                composer.presentationController?.delegate = Composer.shared
                // UIKit refuses to present from a controller that's going away or off screen, with only a
                // log line and no delegate call. (presentedViewController isn't set at once for a sheet
                // that runs out of process, so it can't tell afterwards.)
                guard !top.isBeingDismissed, top.viewIfLoaded?.window != nil else { return linksTextFinished(result: .failed) }
                top.present(composer, animated: true)
            }
        }
    }

    /// The sheet's delegate: dismisses it and reports how it ended, exactly once (Rust shows one
    /// composer at a time, and a lost answer would leave every later text answered Cancelled).
    private final class Composer: NSObject, MFMessageComposeViewControllerDelegate,
        UIAdaptivePresentationControllerDelegate
    {
        static let shared = Composer()

        /// Swiped away.
        func presentationControllerDidDismiss(_ presentationController: UIPresentationController) {
            linksTextFinished(result: .cancelled)
        }

        func messageComposeViewController(
            _ controller: MFMessageComposeViewController, didFinishWith result: MessageComposeResult
        ) {
            controller.dismiss(animated: true)
            switch result {
            case .sent: linksTextFinished(result: .sent)
            case .cancelled: linksTextFinished(result: .cancelled)
            default: linksTextFinished(result: .failed)
            }
        }
    }
}
