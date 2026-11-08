
import XCTest

/// The app's performance tests (`twinui build ios --perf`), measured by XCTest on whatever runs
/// them (`xcodebuild test-without-building`): each test's iterations are in the result bundle.
/// TWINUI_PERF_ITERATIONS sets how many (TEST_RUNNER_TWINUI_PERF_ITERATIONS through xcodebuild);
/// XCTest runs one more first, which it doesn't count.
final class PerfTests: XCTestCase {
    /// The `id:`s tapped in turn from the root screen to reach the screen scrolled, from
    /// twinui.toml's `[bench] scroll-through`.
    static let scrollThrough: [String] = [/* scroll-through */]

    private var iterations: Int {
        Int(ProcessInfo.processInfo.environment["TWINUI_PERF_ITERATIONS"] ?? "") ?? 10
    }

    /// Cold launch until the app's first frame. (XCTest records nothing for two launch metrics in
    /// one measure, or for an app whose Info.plist has UIRequiresFullScreen.)
    @MainActor
    func testLaunch() {
        let options = XCTMeasureOptions()
        options.iterationCount = iterations
        measure(metrics: [XCTApplicationLaunchMetric()], options: options) {
            XCUIApplication().launch()
        }
    }

    /// Cold launch until the app responds to input.
    @MainActor
    func testLaunchResponsive() {
        let options = XCTMeasureOptions()
        options.iterationCount = iterations
        measure(metrics: [XCTApplicationLaunchMetric(waitUntilResponsive: true)], options: options) {
            XCUIApplication().launch()
        }
    }

    /// A fast swipe up and its deceleration: hitch time ratio, frame rate and the rest of
    /// XCTest's scroll metrics, which only a device records (a simulator signposts no scrolling).
    /// Between iterations the screen is swiped back, unmeasured.
    @MainActor
    func testScroll() throws {
        continueAfterFailure = false
        let app = XCUIApplication()
        app.launch()
        for id in Self.scrollThrough {
            let element = app.descendants(matching: .any).matching(identifier: id).firstMatch
            XCTAssertTrue(element.waitForExistence(timeout: 10), "nothing on screen has the id \(id)")
            element.tap()
        }
        let scrollView = try scrolled(app)
        let options = XCTMeasureOptions()
        options.iterationCount = iterations
        options.invocationOptions = [.manuallyStop]
        measure(metrics: [XCTOSSignpostMetric.scrollingAndDecelerationMetric], options: options) {
            scrollView.swipeUp(velocity: .fast)
            stopMeasuring()
            scrollView.swipeDown(velocity: .fast)
            scrollView.swipeDown(velocity: .fast)
        }
    }

    /// The scroll view of the screen on top: the last one that can be tapped once the push has
    /// settled (a pushed screen leaves the one below it in the tree).
    @MainActor
    private func scrolled(_ app: XCUIApplication) throws -> XCUIElement {
        let deadline = Date().addingTimeInterval(10)
        while Date() < deadline {
            let views = app.scrollViews.allElementsBoundByIndex.filter { $0.exists && $0.isHittable }
            if let view = views.last, Self.scrollThrough.last.map({ !app.descendants(matching: .any).matching(identifier: $0).firstMatch.isHittable }) ?? true {
                return view
            }
            RunLoop.current.run(until: Date().addingTimeInterval(0.2))
        }
        throw XCTSkip("no scroll view on the screen [bench] scroll-through reaches")
    }
}
