// twinui-contacts on iOS: CNContactPickerViewController (no permission: it runs out of process).

import ContactsUI
import UIKit

// Every pick is answered exactly once, however the picker ends: Rust shows one picker at a time,
// and a lost answer would leave every later pick answered Cancelled.
final class TwinContacts: NSObject, ContactsPlatform, CNContactPickerDelegate, UIAdaptivePresentationControllerDelegate,
    @unchecked Sendable
{
    private static let shared = TwinContacts()

    static func install() {
        installContactsPlatform(platform: shared)
    }

    func pick() {
        DispatchQueue.main.async {
            let picker = CNContactPickerViewController()
            picker.delegate = self
            let scenes = UIApplication.shared.connectedScenes.compactMap { $0 as? UIWindowScene }
            var top = scenes.flatMap(\.windows).first(where: \.isKeyWindow)?.rootViewController
            while let presented = top?.presentedViewController { top = presented }
            guard let top else { return contactsPicked(pick: .failed) }
            picker.presentationController?.delegate = self
            // UIKit refuses to present from a controller that's going away or off screen, with only a
            // log line and no delegate call. (presentedViewController isn't set at once for a picker
            // that runs out of process, so it can't tell afterwards.)
            guard !top.isBeingDismissed, top.viewIfLoaded?.window != nil else { return contactsPicked(pick: .failed) }
            top.present(picker, animated: true)
        }
    }

    /// Swiped away.
    func presentationControllerDidDismiss(_ presentationController: UIPresentationController) {
        contactsPicked(pick: .cancelled)
    }

    func contactPicker(_ picker: CNContactPickerViewController, didSelect contact: CNContact) {
        let name = CNContactFormatter.string(from: contact, style: .fullName) ?? ""
        let phone = contact.phoneNumbers.first { !$0.value.stringValue.isEmpty }?.value.stringValue ?? ""
        contactsPicked(pick: .picked(name: name.trimmingCharacters(in: .whitespaces), phone: phone))
    }

    func contactPickerDidCancel(_ picker: CNContactPickerViewController) {
        contactsPicked(pick: .cancelled)
    }
}
