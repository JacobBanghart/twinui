// twinui runtime: twinui::dialog on iOS, the platform's UIAlertController.

import UIKit

final class TwinDialogs: DialogPresenter, @unchecked Sendable {
    static let shared = TwinDialogs()

    @MainActor
    static func install() {
        dialogPresenter(presenter: shared)
        clipboardPlatform(platform: TwinClipboard())
    }

    func present(request: DialogRequest) {
        DispatchQueue.main.async {
            let alert = UIAlertController(title: request.title, message: request.message, preferredStyle: .alert)
            for (index, button) in request.buttons.enumerated() {
                let style: UIAlertAction.Style = switch button.role {
                case "cancel": .cancel
                case "destructive": .destructive
                default: .default
                }
                alert.addAction(UIAlertAction(title: button.label, style: style) { _ in dialogAnswered(index: UInt32(index)) })
            }
            let scenes = UIApplication.shared.connectedScenes.compactMap { $0 as? UIWindowScene }
            var top = scenes.flatMap(\.windows).first(where: \.isKeyWindow)?.rootViewController
            while let presented = top?.presentedViewController { top = presented }
            top?.present(alert, animated: true)
        }
    }
}

/// twinui::clipboard on iOS.
final class TwinClipboard: ClipboardPlatform, @unchecked Sendable {
    func copy(text: String) -> Bool {
        UIPasteboard.general.string = text
        return true
    }
}
