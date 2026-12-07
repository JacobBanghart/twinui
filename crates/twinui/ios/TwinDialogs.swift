// twinui runtime: twinui::dialog on iOS, the platform's UIAlertController.

import UIKit

final class TwinDialogs: DialogPresenter, @unchecked Sendable {
    static let shared = TwinDialogs()

    @MainActor
    static func install() {
        dialogPresenter(presenter: shared)
        clipboardPlatform(platform: TwinClipboard())
        TwinAppearance.install()
    }

    func present(request: DialogRequest) {
        DispatchQueue.main.async {
            let alert = UIAlertController(title: request.title, message: request.message, preferredStyle: .alert)
            for (index, button) in request.buttons.enumerated() {
                let style: UIAlertAction.Style = switch button.role {
                case "cancel": .cancel
                case "destructive": .destructive
                default: .default
                }
                alert.addAction(UIAlertAction(title: button.label, style: style) { _ in dialogAnswered(index: UInt32(index)) })
            }
            let scenes = UIApplication.shared.connectedScenes.compactMap { $0 as? UIWindowScene }
            var top = scenes.flatMap(\.windows).first(where: \.isKeyWindow)?.rootViewController
            while let presented = top?.presentedViewController { top = presented }
            top?.present(alert, animated: true)
        }
    }
}

extension TwinDialogs {
    /// twinui::dialog::date: a wheel UIDatePicker in a sheet, with the app's Cancel and Done.
    func presentDate(request: DateRequest) {
        DispatchQueue.main.async {
            let scenes = UIApplication.shared.connectedScenes.compactMap { $0 as? UIWindowScene }
            var top = scenes.flatMap(\.windows).first(where: \.isKeyWindow)?.rootViewController
            while let presented = top?.presentedViewController { top = presented }
            guard let top else { return dialogDateAnswered(day: nil) }
            top.present(TwinDateSheet(request: request), animated: true)
        }
    }
}

/// The date picker's sheet: Cancel and Done above the wheels.
private final class TwinDateSheet: UIViewController {
    private let request: DateRequest
    private let picker = UIDatePicker()
    private var answered = false

    init(request: DateRequest) {
        self.request = request
        super.init(nibName: nil, bundle: nil)
        if let sheet = sheetPresentationController {
            sheet.detents = [.medium()]
        }
    }

    @available(*, unavailable)
    required init?(coder: NSCoder) { fatalError("not from a storyboard") }

    override func viewDidLoad() {
        super.viewDidLoad()
        view.backgroundColor = .systemBackground
        picker.datePickerMode = .date
        picker.preferredDatePickerStyle = .wheels
        let calendar = Calendar.current
        picker.date = calendar.date(from: components(request.initial)) ?? Date()
        if let latest = request.latest { picker.maximumDate = calendar.date(from: components(latest)) }
        let cancel = UIButton(type: .system, primaryAction: UIAction(title: request.cancel) { [weak self] _ in self?.finish(nil) })
        let done = UIButton(type: .system, primaryAction: UIAction(title: request.done) { [weak self] _ in
            guard let self else { return }
            let picked = Calendar.current.dateComponents([.year, .month, .day], from: self.picker.date)
            self.finish(Day(year: Int32(picked.year ?? 0), month: UInt32(picked.month ?? 1), day: UInt32(picked.day ?? 1)))
        })
        done.titleLabel?.font = .preferredFont(forTextStyle: .headline)
        let bar = UIStackView(arrangedSubviews: [cancel, UIView(), done])
        let stack = UIStackView(arrangedSubviews: [bar, picker])
        stack.axis = .vertical
        stack.translatesAutoresizingMaskIntoConstraints = false
        view.addSubview(stack)
        NSLayoutConstraint.activate([
            stack.topAnchor.constraint(equalTo: view.topAnchor, constant: 12),
            stack.leadingAnchor.constraint(equalTo: view.layoutMarginsGuide.leadingAnchor),
            stack.trailingAnchor.constraint(equalTo: view.layoutMarginsGuide.trailingAnchor),
        ])
    }

    /// Swiped down: cancelled.
    override func viewDidDisappear(_ animated: Bool) {
        super.viewDidDisappear(animated)
        if !answered { dialogDateAnswered(day: nil) }
    }

    private func finish(_ day: Day?) {
        answered = true
        dismiss(animated: true)
        dialogDateAnswered(day: day)
    }

    private func components(_ day: Day) -> DateComponents {
        DateComponents(year: Int(day.year), month: Int(day.month), day: Int(day.day))
    }
}

/// twinui::clipboard on iOS.
final class TwinClipboard: ClipboardPlatform, @unchecked Sendable {
    func copy(text: String) -> Bool {
        UIPasteboard.general.string = text
        return true
    }
}
