// twinui runtime: the Rust navigation for SwiftUI.

import SwiftUI

/// The Rust navigation; the generated TwinNavRoot binds a NavigationStack to the root stack, and
/// a tab screen's TwinTabs one to each tab's. Each entry is a key: the screen's name, `#`, and
/// what tells two visits apart (`Contact#7`).
@MainActor
@Observable
final class TwinNavigation {
    static let shared = TwinNavigation()

    private(set) var state = NavigationState(stack: [], tabs: [], top: "", back: false)
    /// Counts changes: what the scene's saved navigation follows.
    private(set) var version = 0
    private var observing = false

    /// The names of the screens showing, root first.
    var stack: [String] {
        let bar = state.tabs.first { $0.key == state.stack.last }
        let keys = state.stack + (bar.map { $0.stacks[Int($0.selected)] } ?? [])
        return keys.map(TwinNavigation.screen)
    }

    /// At launch: each tab screen's tabs, then what the scene saved (the system ended the app in
    /// the background), then the app's root, unless Rust has a stack already.
    func start(root: String, tabs: [String: [String]] = [:], saved: String? = nil) {
        if !observing {
            navigationHost(host: TwinNavigationRelay { [weak self] state in
                self?.state = state
                self?.version += 1
            })
            observing = true
        }
        for (screen, roots) in tabs {
            navigationDeclareTabs(screen: screen, tabs: roots)
        }
        if let saved, !saved.isEmpty {
            navigationRestore(saved: saved)
        }
        navigationStart(root: root)
        state = navigationState()
    }

    /// Whether the entry `key` is showing: the top, or the tab screen whose tab it's in.
    func showing(_ key: String) -> Bool {
        key == state.top || key == state.stack.last
    }

    /// A tab screen's entry: its tabs.
    func tabs(_ key: String) -> NavigationTabs? {
        state.tabs.first { $0.key == key }
    }

    /// The root stack's pushed entries, for NavigationStack(path:): a swipe back shortens it, and
    /// Rust follows.
    var path: Binding<[String]> {
        Binding(get: { Array(self.state.stack.dropFirst()) }, set: { navigationPopStackTo(root: self.state.stack.first ?? "", depth: UInt32($0.count + 1)) })
    }

    /// Where the navigation waits while the app is in the background (twinui.toml
    /// `restore-navigation`): written as the scene goes to the background, removed as it's active
    /// again, so it's there at a launch only when the app ended in the background.
    private static var savedFile: URL {
        FileManager.default.urls(for: .cachesDirectory, in: .userDomainMask)[0].appendingPathComponent("twinui-navigation.txt")
    }

    /// At launch: the navigation the app left in the background, if it ended there.
    static func takeSaved() -> String? {
        defer { try? FileManager.default.removeItem(at: savedFile) }
        return try? String(contentsOf: savedFile, encoding: .utf8)
    }

    /// The scene's phase, for `restore-navigation`.
    func scene(_ phase: ScenePhase) {
        switch phase {
        case .background: try? navigationSave().write(to: Self.savedFile, atomically: true, encoding: .utf8)
        case .active: try? FileManager.default.removeItem(at: Self.savedFile)
        default: break
        }
    }

    nonisolated static func screen(_ key: String) -> String {
        String(key.split(separator: "#", maxSplits: 1).first ?? Substring(key))
    }
}

private final class TwinNavigationRelay: NavigationHost, @unchecked Sendable {
    private let onChange: @MainActor (NavigationState) -> Void

    init(_ onChange: @escaping @MainActor (NavigationState) -> Void) {
        self.onChange = onChange
    }

    func navigated(state: NavigationState) {
        if Thread.isMainThread {
            MainActor.assumeIsolated { onChange(state) }
        } else {
            Task { @MainActor in self.onChange(state) }
        }
    }
}

private struct TwinEntryKey: EnvironmentKey {
    static let defaultValue: String? = nil
}

extension EnvironmentValues {
    /// The navigation entry a screen is shown for (its key), given by the host around it.
    var twinEntry: String? {
        get { self[TwinEntryKey.self] }
        set { self[TwinEntryKey.self] = newValue }
    }
}
