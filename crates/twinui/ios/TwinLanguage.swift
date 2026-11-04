// twinui runtime: twinui::i18n on iOS. The app's language is the OS's per-app language
// (Settings › the app › Language, offered for the generated .lproj folders), read at launch
// through Bundle.main.preferredLocalizations. An in-app choice is saved as the app's
// AppleLanguages (the OS applies it from the next launch) and held by Rust until then.
// `revision` moves with every change of language, so `translated` text re-renders.

import Foundation
import Observation

@Observable
final class TwinLanguage: @unchecked Sendable {
    static let shared = TwinLanguage()
    var revision: UInt32 = 0

    static func install() {
        languagePlatform(platform: TwinLanguageAdapter())
    }
}

private final class TwinLanguageAdapter: LanguagePlatform, @unchecked Sendable {
    func setAppLanguage(language: String?) -> Bool {
        if let language {
            UserDefaults.standard.set([language], forKey: "AppleLanguages")
        } else {
            UserDefaults.standard.removeObject(forKey: "AppleLanguages")
        }
        return false
    }

    func changed(revision: UInt32) {
        DispatchQueue.main.async { TwinLanguage.shared.revision = revision }
    }
}

/// A view's static `t("ns:key")`: read again when the language changes.
func translated(_ key: String) -> String {
    _ = TwinLanguage.shared.revision
    return translate(key: key)
}
