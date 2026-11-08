// twinui runtime: a screen whose view is `Tabs` (screen! Tabs { Tab(…) }).

import SwiftUI

/// One tab: the screen at the root of its stack, and its item in the tab bar.
struct TwinTab {
    let screen: String
    let title: String
    /// An SF Symbol's name.
    let icon: String
    let badge: String?
}

/// A tab screen: a TabView, each tab a NavigationStack bound to its stack in Rust
/// (twinui::navigation). A tap on another tab shows its stack as it was left; a tap on the chosen
/// one pops it to its root. The swipe back pops within a tab; there's no back across tabs on
/// iOS. The tab switched away from is covered, as a push covers a screen: its top exits, and
/// enters again when it's chosen.
struct TwinTabs<Screen: View>: View {
    let route: String
    let tabs: [TwinTab]
    let screen: (String) -> Screen
    @Environment(\.twinEntry) private var entry
    @State private var navigation = TwinNavigation.shared

    init(route: String, tabs: [TwinTab], @ViewBuilder screen: @escaping (String) -> Screen) {
        self.route = route
        self.tabs = tabs
        self.screen = screen
    }

    var body: some View {
        let key = entry ?? route
        if let bar = navigation.tabs(key), bar.stacks.count == tabs.count {
            // Set with the tab already chosen too: that's a tap on it, back to its root.
            TabView(selection: Binding(get: { Int(bar.selected) }, set: { navigationSelectTab(key: key, index: UInt32($0)) })) {
                ForEach(Array(tabs.enumerated()), id: \.offset) { index, tab in
                    let stack = bar.stacks[index]
                    NavigationStack(path: Binding(get: { Array(stack.dropFirst()) }, set: { navigationPopStackTo(root: stack[0], depth: UInt32($0.count + 1)) })) {
                        screen(stack[0])
                            .environment(\.twinEntry, stack[0])
                            .toolbar(.hidden, for: .navigationBar)
                            .navigationDestination(for: String.self) {
                                screen($0)
                                    .environment(\.twinEntry, $0)
                                    .toolbar(.hidden, for: .navigationBar)
                            }
                    }
                    .tabItem {
                        Label(tab.title, systemImage: tab.icon)
                            .accessibilityIdentifier("tab-\(tab.screen)")
                    }
                    .badge(shown(tab.badge) ? Text(tab.badge ?? "") : nil)
                    .tag(index)
                }
            }
        } else {
            // Reached by name before Rust knew its tabs: they come with the next state.
            Color.clear.onAppear { navigationDeclareTabs(screen: route, tabs: tabs.map(\.screen)) }
        }
    }

    /// A badge shows unless it's empty or a count of none.
    private func shown(_ badge: String?) -> Bool {
        guard let badge else { return false }
        return !badge.isEmpty && badge != "0"
    }
}
