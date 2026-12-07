// The native half of the FFI cost benchmark on iOS (src/ffi.rs, docs/spikes/ffi-cost.md): the
// same probes as android/kotlin/FfiBench.kt, where Swift calls the C functions directly (no JNA).
// Logs one line per probe ("bench ffi").
import Foundation
import SwiftUI

struct FfiBench: View {
    @State private var status = "FFI: not run"

    var body: some View {
        HStack {
            Button("FFI") { FfiBenchRun.start { status = $0 } }
                .accessibilityIdentifier("ffi-bench")
            Text(status).accessibilityIdentifier("ffi-status")
        }
    }
}

/// A capability adapter's shape: asked from Rust, it answers back into Rust at once.
private final class FfiBenchAsker: FfiAsker, @unchecked Sendable {
    func ask(id: UInt32) { ffiAnswer(id: id) }
}

private final class FfiBenchSink: FfiSink, @unchecked Sendable {
    var last: UInt32 = 0
    var length = 0
    func ping(n: UInt32) { last = n }
    func label(label: String) { length = label.utf8.count }
}

enum FfiBenchRun {
    nonisolated(unsafe) private static var running = false
    nonisolated(unsafe) private static var sink: Int64 = 0
    private static let label = "a label of exactly 32 characters"
    private static let batches = 15
    private static let batchNs: UInt64 = 20_000_000

    @MainActor
    static func start(_ done: @escaping @MainActor (String) -> Void) {
        if running { return }
        running = true
        done("FFI: running")
        Thread.detachNewThread {
            let report = run()
            Task { @MainActor in
                running = false
                done(report)
            }
        }
    }

    private static func now() -> UInt64 { clock_gettime_nsec_np(CLOCK_UPTIME_RAW) }
    private static func line(_ text: String) { NSLog("bench ffi %@", text) }
    private static func fmt(_ v: Double) -> String { String(format: "%.0f", v) }

    @discardableResult
    private static func probe(_ name: String, _ body: (Int) -> Int64) -> Double {
        var count = 1
        while true {
            let t = now()
            for i in 0..<count { sink &+= body(i) }
            if now() - t >= batchNs || count >= 1 << 22 { break }
            count *= 2
        }
        var samples = (0..<batches).map { _ -> Double in
            let t = now()
            for i in 0..<count { sink &+= body(i) }
            return Double(now() - t) / Double(count)
        }
        samples.sort()
        let median = samples[batches / 2]
        line("name=\(name) ns_med=\(fmt(median)) ns_min=\(fmt(samples[0])) calls=\(batches * count)")
        return median
    }

    @discardableResult
    private static func callbacks(_ name: String, _ n: Int, _ drive: (UInt32) -> UInt64) -> Double {
        _ = drive(UInt32(n))
        var samples = (0..<batches).map { _ in Double(drive(UInt32(n))) / Double(n) }
        samples.sort()
        let median = samples[batches / 2]
        line("name=\(name) ns_med=\(fmt(median)) ns_min=\(fmt(samples[0])) calls=\(batches * n)")
        return median
    }

    private static func run() -> String {
        _ = ffiPrepare()
        let counter = FfiCounter()
        let noop = probe("uniffi_noop") { _ in ffiNoop(); return 0 }
        let add = probe("uniffi_add") { i in Int64(ffiAdd(a: UInt32(truncatingIfNeeded: i), b: 1)) }
        probe("uniffi_string_out") { _ in Int64(ffiLabel().utf8.count) }
        probe("uniffi_string_in") { _ in Int64(ffiTakeLabel(label: label)) }
        let row = probe("uniffi_row") { i in Int64(ffiRow(index: UInt32(truncatingIfNeeded: i)).title.utf8.count) }
        probe("uniffi_method") { _ in Int64(counter.bump()) }
        for n in [1, 10, 100, 1_000, 10_000] {
            let call = probe("uniffi_rows n=\(n)") { _ in Int64(ffiRows(n: UInt32(n)).count) }
            let rust = Double(ffiRowsRustNs(n: UInt32(n), reps: 31))
            line("name=rows_split n=\(n) total_ns=\(fmt(call)) rust_clone_lower_ns=\(fmt(rust)) crossing_and_lift_ns=\(fmt(call - rust)) per_row_ns=\(fmt(call / Double(n)))")
        }
        let s = FfiBenchSink()
        let cb = callbacks("callback_main_or_caller_thread", 20_000) { ffiDrive(sink: s, n: $0) }
        callbacks("callback_label_caller_thread", 20_000) { ffiDriveLabel(sink: s, n: $0) }
        let cbRust = callbacks("callback_rust_thread", 20_000) { ffiDriveThread(sink: s, n: $0) }
        let asker = FfiBenchAsker()
        callbacks("capability_round_trip_rust_thread", 20_000) { ffiRoundTrips(asker: asker, n: $0) }
        let first = Double(ffiDriveNewThreads(sink: s, n: 200))
        line("name=callback_new_rust_thread_first_call ns_med=\(fmt(first)) threads=200")
        line("done blackhole=\(sink)")
        return "FFI: noop \(fmt(noop)) · add \(fmt(add)) · row \(fmt(row)) · cb \(fmt(cb))/\(fmt(cbRust)) ns"
    }
}
