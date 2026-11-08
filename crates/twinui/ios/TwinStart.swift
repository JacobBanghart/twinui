// twinui runtime: the app's `start` (twinui.toml) off the main thread, with
// `start-in-background = true`. The generated app begins it after the capabilities are
// installed, and the main thread goes on to show the first frame (the background) meanwhile.
// What touches the app waits for it: the first screen (`await`), a link or a tapped notification
// (`afterStart`), and what Rust or an adapter posts to the main queue (`post`). Without a
// background start, each is what it was: now, or on the main queue's next turn.
//
// What waited runs on the main thread in the order it came, after the start and before the first
// screen, as it would have after a start on the main thread.

import Foundation

final class TwinStart: @unchecked Sendable {
    private static let shared = TwinStart()
    private let lock = NSLock()
    /// Set while a background start hasn't finished on the main thread: what waits for it.
    private var waiting: [@MainActor () -> Void]?
    private var running: DispatchGroup?

    /// The generated app, on the main thread: runs `start` on a queue of its own.
    @MainActor
    static func begin(_ start: @escaping @Sendable () -> Void) {
        let group = DispatchGroup()
        shared.lock.withLock {
            shared.waiting = []
            shared.running = group
        }
        group.enter()
        // As urgent as the UI: the first screen waits for it.
        DispatchQueue.global(qos: .userInteractive).async {
            start()
            group.leave()
            // What waited runs even if nothing on the main thread waits for the start itself.
            DispatchQueue.main.async { MainActor.assumeIsolated { finish() } }
        }
    }

    /// Blocks until the start has finished (at once if there's none, or it has), then runs what
    /// waited for it.
    @MainActor
    static func await() {
        shared.lock.withLock { shared.running }?.wait()
        finish()
    }

    /// `action` now, or after the start if one is running.
    @MainActor
    static func afterStart(_ action: @escaping @MainActor () -> Void) {
        if !queued(action) { action() }
    }

    /// From any thread: `action` on the main queue's next turn, and after the start if one is
    /// running.
    static func post(_ action: @escaping @MainActor @Sendable () -> Void) {
        if !queued(action) {
            DispatchQueue.main.async { MainActor.assumeIsolated { action() } }
        }
    }

    private static func queued(_ action: @escaping @MainActor () -> Void) -> Bool {
        shared.lock.withLock {
            guard shared.waiting != nil else { return false }
            shared.waiting?.append(action)
            return true
        }
    }

    /// Once the start is done: what waited, until nothing more does.
    @MainActor
    private static func finish() {
        while true {
            let batch: [@MainActor () -> Void]? = shared.lock.withLock {
                guard let batch = shared.waiting else { return nil }
                shared.waiting = batch.isEmpty ? nil : []
                return batch.isEmpty ? nil : batch
            }
            guard let batch else { return }
            for action in batch {
                action()
            }
        }
    }
}
