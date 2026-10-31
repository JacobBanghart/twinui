import SwiftUI

/// The whole app: the screen twinui generated from the Rust `screen!`.
@main
struct NotesApp: App {
    var body: some Scene {
        WindowGroup {
            NotesScreen()
        }
    }
}
