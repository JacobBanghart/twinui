// twinui runtime: the Rust navigation stack for SwiftUI.

import SwiftUI

/// The Rust navigation stack; the generated TwinNavRoot binds a NavigationStack to it.
@MainActor
@Observable
final class TwinNavigation {
    static let shared = TwinNavigation()

    private(set) var stack: [String] = []
    private var observing = false

    /// At launch: the app's root, unless Rust has a stack already.
    func start(root: String) {
        if !observing {
            navigationObserve(observer: TwinNavigationRelay { [weak self] stack in self?.stack = stack })
            observing = true
        }
        navigationStart(root: root)
        stack = navigationStack()
    }

    /// The pushed routes, for NavigationStack(path:): a swipe back shortens it, and Rust follows.
    var path: Binding<[String]> {
        Binding(get: { Array(self.stack.dropFirst()) }, set: { navigationPopTo(depth: UInt32($0.count + 1)) })
    }
}

private final class TwinNavigationRelay: NavigationObserver, @unchecked Sendable {
    private let onChange: @MainActor ([String]) -> Void

    init(_ onChange: @escaping @MainActor ([String]) -> Void) {
        self.onChange = onChange
    }

    func changed(stack: [String]) {
        if Thread.isMainThread {
            MainActor.assumeIsolated { onChange(stack) }
        } else {
            Task { @MainActor in self.onChange(stack) }
        }
    }
}
