// twinui-contacts on iOS: CNContactPickerViewController (no permission: it runs out of process).

import ContactsUI
import UIKit

final class TwinContacts: NSObject, ContactsPlatform, CNContactPickerDelegate, @unchecked Sendable {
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
            top.present(picker, animated: true)
        }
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
