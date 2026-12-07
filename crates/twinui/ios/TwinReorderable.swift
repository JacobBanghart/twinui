// twinui runtime: `for row, index in rows, reorder: moved { … }` in SwiftUI.

import SwiftUI
import UIKit

/// Long-press a row and drag it; it swaps with each neighbour it passes the middle of, and
/// `onMove` gets (from, to) when it's dropped somewhere new. The rows are a plain VStack (inside
/// the screen's scroll): for the handful of rows such lists have. `row` gets each row's index in
/// `items`, which is Rust's until the move.
struct TwinReorderable<Item, Row: View>: View {
    let items: [Item]
    let onMove: (Int, Int) -> Void
    @ViewBuilder let row: (Int, Item) -> Row
    /// The order on screen while a row is dragged, as indices into items.
    @State private var order: [Int]? = nil
    @State private var dragging: Int? = nil
    @State private var offset: CGFloat = 0
    @State private var consumed: CGFloat = 0
    @State private var heights: [Int: CGFloat] = [:]
    /// True while a long press or drag is under way; SwiftUI resets it when the gesture ends or
    /// is cancelled (onEnded isn't called on a cancel: a scroll takes over, a call comes in).
    @GestureState private var pressing = false

    init(items: [Item], onMove: @escaping (Int, Int) -> Void, @ViewBuilder row: @escaping (Int, Item) -> Row) {
        self.items = items
        self.onMove = onMove
        self.row = row
    }

    var body: some View {
        // A list that changed under a drag (Rust's) shows as it is.
        let current = (order?.count == items.count ? order : nil) ?? Array(items.indices)
        VStack(spacing: 0) {
            ForEach(current.filter { $0 < items.count }, id: \.self) { index in
                let lifted = index == dragging
                row(index, items[index])
                    // A lifted row's taps are off, so its Button (the row's `action:`) doesn't
                    // fire where it's put down.
                    .disabled(lifted)
                    .background(GeometryReader { geometry in
                        Color.clear
                            .onAppear { heights[index] = geometry.size.height }
                            .onChange(of: geometry.size.height) { _, height in heights[index] = height }
                    })
                    .scaleEffect(lifted ? 1.02 : 1)
                    .opacity(lifted ? 0.98 : 1)
                    .offset(y: lifted ? offset : 0)
                    .zIndex(lifted ? 1 : 0)
                    // Beside the row's own gestures, not under them: a `.gesture` loses to a
                    // Button in the row (its `action:`), so a press on a tappable row never
                    // lifted it; a high-priority one would take the row's taps.
                    .simultaneousGesture(
                        // Global coordinates: the row moves in the layout at each swap, and a
                        // local translation would jump by the row's height.
                        LongPressGesture(minimumDuration: 0.5).sequenced(before: DragGesture(minimumDistance: 0, coordinateSpace: .global))
                            .updating($pressing) { _, state, _ in state = true }
                            .onChanged { value in
                                guard case .second(true, let drag) = value else { return }
                                if dragging != index {
                                    UIImpactFeedbackGenerator(style: .medium).impactOccurred()
                                    dragging = index
                                    order = Array(items.indices)
                                    offset = 0
                                    consumed = 0
                                }
                                if let drag { move(index, drag.translation.height) }
                            }
                            .onEnded { _ in end() }
                    )
            }
        }
        // Ended or cancelled: put the row down (end() does nothing if onEnded already did).
        .onChange(of: pressing) { _, now in if !now { end() } }
        .onChange(of: items.count) { _, _ in
            order = nil
            dragging = nil
        }
    }

    private func move(_ index: Int, _ translation: CGFloat) {
        guard var list = order, let at = list.firstIndex(of: index) else { return }
        offset = translation - consumed
        if offset > 0, at < list.count - 1, let next = heights[list[at + 1]], offset > next / 2 {
            list.insert(list.remove(at: at), at: at + 1)
            consumed += next
            offset -= next
        } else if offset < 0, at > 0, let previous = heights[list[at - 1]], -offset > previous / 2 {
            list.insert(list.remove(at: at), at: at - 1)
            consumed -= previous
            offset += previous
        }
        order = list
    }

    private func end() {
        guard dragging != nil else { return }
        UIImpactFeedbackGenerator(style: .light).impactOccurred()
        let from = dragging
        let to = from.flatMap { order?.firstIndex(of: $0) }
        dragging = nil
        offset = 0
        consumed = 0
        order = nil
        if let from, let to, from != to { onMove(from, to) }
    }
}
