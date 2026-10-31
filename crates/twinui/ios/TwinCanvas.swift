// twinui runtime: the GPU canvas a screen embeds (Canvas elements).

import QuartzCore
import SwiftUI
import UIKit

/// What a generated canvas object does; the UniFFI class already has these methods, so the
/// generated code conforms it with an empty extension. TwinCanvas drives it.
protocol TwinSurfaceTarget: AnyObject {
    func attachApple(layer: UInt64, width: UInt32, height: UInt32) -> Bool
    func resize(width: UInt32, height: UInt32)
    /// Draws if there's something new; returns whether to keep asking for frames.
    func render(time: Double) -> Bool
    func detach()
}

/// A GPU surface Rust draws into (wgpu on Metal), redrawn on every display refresh while it's
/// in a window.
struct TwinCanvas: UIViewRepresentable {
    let target: TwinSurfaceTarget
    let gate: TwinFrameGate

    func makeUIView(context: Context) -> TwinMetalView {
        TwinMetalView(target: target, gate: gate)
    }

    func updateUIView(_ view: TwinMetalView, context: Context) {}

    static func dismantleUIView(_ view: TwinMetalView, coordinator: ()) {
        view.stop()
    }
}

/// Wakes a canvas that paused its display link because nothing it shows was changing. The
/// generated store opens it on every state change.
final class TwinFrameGate {
    fileprivate var onOpen: (() -> Void)?

    func open() {
        onOpen?()
    }
}

final class TwinMetalView: UIView {
    override class var layerClass: AnyClass { CAMetalLayer.self }

    private let target: TwinSurfaceTarget
    private var link: CADisplayLink?
    private var attached = false
    private var pixels: (UInt32, UInt32) = (0, 0)

    init(target: TwinSurfaceTarget, gate: TwinFrameGate) {
        self.target = target
        super.init(frame: .zero)
        isOpaque = true
        gate.onOpen = { [weak self] in self?.link?.isPaused = false }
    }

    @available(*, unavailable)
    required init?(coder: NSCoder) {
        fatalError("init(coder:) is not used")
    }

    override func didMoveToWindow() {
        super.didMoveToWindow()
        if let window {
            contentScaleFactor = window.screen.scale
            start()
        } else {
            stop()
        }
    }

    override func layoutSubviews() {
        super.layoutSubviews()
        let size = pixelSize()
        guard size != pixels else { return }
        pixels = size
        if attached {
            target.resize(width: size.0, height: size.1)
            link?.isPaused = false
        } else {
            start()
        }
    }

    func stop() {
        link?.invalidate()
        link = nil
        if attached {
            target.detach()
            attached = false
        }
    }

    private func pixelSize() -> (UInt32, UInt32) {
        (UInt32(max(1, bounds.width * contentScaleFactor)), UInt32(max(1, bounds.height * contentScaleFactor)))
    }

    private func start() {
        guard window != nil, !attached, bounds.width > 0, bounds.height > 0 else { return }
        let size = pixelSize()
        let layer = UInt64(UInt(bitPattern: Unmanaged.passUnretained(self.layer).toOpaque()))
        attached = target.attachApple(layer: layer, width: size.0, height: size.1)
        guard attached else { return }
        pixels = size
        // The link holds the view until stop() invalidates it (leaving the window, dismantle).
        let link = CADisplayLink(target: self, selector: #selector(step(_:)))
        link.add(to: .main, forMode: .common)
        self.link = link
    }

    @objc private func step(_ link: CADisplayLink) {
        // While Rust asks for more frames; otherwise paused until the gate opens.
        if !target.render(time: link.timestamp) {
            link.isPaused = true
        }
    }
}
