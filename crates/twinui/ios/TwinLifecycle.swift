// twinui runtime: when a screen's hooks run (`screen!`'s `view(on_enter:, on_start:, …)`).

import SwiftUI

/// Where a screen is in its lifecycle; the same steps as Android's (TwinLifecycle.kt):
/// - entered: on top of the navigation stack (pushed, uncovered by a pop, the first screen);
/// - started: and the app not in the background;
/// - resumed: and the scene active. Notification Center, the app switcher or a system alert
///   (.inactive) pauses it, but it's still started.
enum TwinPhase: Int, Comparable {
    case gone, entered, started, resumed

    static func < (a: TwinPhase, b: TwinPhase) -> Bool { a.rawValue < b.rawValue }
}

/// The actions a screen gave for each step; any may be missing.
struct TwinHooks {
    var onEnter, onExit, onStart, onStop, onResume, onPause: (@MainActor () -> Void)?
}

/// Each screen's phase, by its navigation entry (`Contact#7`: two visits to a screen are two
/// entries), for the process (as Android keeps it across a recreated activity): a view SwiftUI
/// makes again for the same screen calls nothing.
@MainActor
@Observable
final class TwinLifecycle {
    static let shared = TwinLifecycle()

    private(set) var phases: [String: TwinPhase] = [:]

    func phase(_ route: String) -> TwinPhase { phases[route] ?? .gone }

    /// Up or down to `target` a step at a time, calling each step's action: enter, start,
    /// resume … pause, stop, exit.
    func move(_ route: String, to target: TwinPhase, hooks: TwinHooks) {
        var phase = self.phase(route)
        while phase != target {
            let from = phase
            phase = TwinPhase(rawValue: phase.rawValue + (phase < target ? 1 : -1))!
            phases[route] = phase == .gone ? nil : phase
            switch (from, phase) {
            case (.gone, .entered): hooks.onEnter?()
            case (.entered, .started): hooks.onStart?()
            case (.started, .resumed): hooks.onResume?()
            case (.resumed, .started): hooks.onPause?()
            case (.started, .entered): hooks.onStop?()
            case (.entered, .gone): hooks.onExit?()
            default: break
            }
        }
    }
}

extension View {
    /// Runs a screen's hooks (see TwinPhase) from the navigation stack and the scene's phase,
    /// and `onTick` every second while the screen is started (the first at the start).
    func twinLifecycle(
        route: String,
        onEnter: (@MainActor () -> Void)? = nil,
        onExit: (@MainActor () -> Void)? = nil,
        onStart: (@MainActor () -> Void)? = nil,
        onStop: (@MainActor () -> Void)? = nil,
        onResume: (@MainActor () -> Void)? = nil,
        onPause: (@MainActor () -> Void)? = nil,
        onTick: (@MainActor () -> Void)? = nil
    ) -> some View {
        let hooks = TwinHooks(onEnter: onEnter, onExit: onExit, onStart: onStart, onStop: onStop, onResume: onResume, onPause: onPause)
        return modifier(TwinScreenLifecycle(name: route, hooks: hooks, onTick: onTick))
    }
}

private struct TwinScreenLifecycle: ViewModifier {
    let name: String
    let hooks: TwinHooks
    let onTick: (@MainActor () -> Void)?
    @Environment(\.scenePhase) private var scenePhase
    /// The host says which visit this is; a tab switched away covers it, as a push does.
    @Environment(\.twinEntry) private var entry
    @State private var navigation = TwinNavigation.shared
    @State private var lifecycle = TwinLifecycle.shared

    /// Where the screen should be now. Covered by a full-screen cover (the camera) it stays
    /// entered and started, as onDisappear alone doesn't move it: only the stack does.
    private var route: String { entry ?? name }

    private var target: TwinPhase {
        // Outside a TwinNavRoot (a preview), the screen is the top.
        guard navigation.state.stack.isEmpty || navigation.showing(route) else { return .gone }
        switch scenePhase {
        case .active: return .resumed
        case .inactive: return .started
        default: return .entered
        }
    }

    private var ticking: Bool { onTick != nil && lifecycle.phase(route) >= .started }

    func body(content: Content) -> some View {
        content
            .onAppear { lifecycle.move(route, to: target, hooks: hooks) }
            .onChange(of: target) { _, target in lifecycle.move(route, to: target, hooks: hooks) }
            // Popped by a swipe: the stack can change only as the view goes.
            .onDisappear { if target == .gone { lifecycle.move(route, to: .gone, hooks: hooks) } }
            .task(id: ticking) {
                guard ticking, let onTick else { return }
                while !Task.isCancelled {
                    onTick()
                    try? await Task.sleep(for: .seconds(1))
                }
            }
    }
}
