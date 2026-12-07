import SwiftUI

extension View {
    /// A Modal with `sheet: true`: a sheet at its content's height with the drag indicator.
    /// Dragged down, it calls `onDismiss` (which sets the screen's `shown:` false); with
    /// `dismissOutside` false it stays up until the app hides it.
    func twinSheet<Content: View>(isPresented: Bool, dismissOutside: Bool, onDismiss: @escaping () -> Void, @ViewBuilder content: @escaping () -> Content) -> some View {
        sheet(isPresented: Binding(get: { isPresented }, set: { if !$0 { onDismiss() } })) {
            TwinSheetContent(content: content())
                .interactiveDismissDisabled(!dismissOutside)
        }
    }
}

/// The sheet's content, measured: its height is the sheet's one detent.
private struct TwinSheetContent<Content: View>: View {
    let content: Content
    @State private var height: CGFloat = 0

    var body: some View {
        content
            .fixedSize(horizontal: false, vertical: true)
            .onGeometryChange(for: CGFloat.self) { $0.size.height } action: { height = $0 }
            .presentationDetents(height > 0 ? [.height(height)] : [.medium])
            .presentationDragIndicator(.visible)
    }
}
