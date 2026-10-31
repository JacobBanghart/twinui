// twinui's iOS runtime, written by twinui-gen next to the generated screens. Do not edit.

import QuartzCore
import SwiftUI
import UIKit

/// What a generated canvas object does; the UniFFI class already has these methods, so the
/// generated code conforms it with an empty extension. TwinCanvas drives it.
protocol TwinSurfaceTarget: AnyObject {
    func attachApple(layer: UInt64, width: UInt32, height: UInt32) -> Bool
    func resize(width: UInt32, height: UInt32)
    func render(time: Double)
    func detach()
}

/// A GPU surface Rust draws into (wgpu on Metal), redrawn on every display refresh while it's
/// in a window.
struct TwinCanvas: UIViewRepresentable {
    let target: TwinSurfaceTarget

    func makeUIView(context: Context) -> TwinMetalView {
        TwinMetalView(target: target)
    }

    func updateUIView(_ view: TwinMetalView, context: Context) {}

    static func dismantleUIView(_ view: TwinMetalView, coordinator: ()) {
        view.stop()
    }
}

final class TwinMetalView: UIView {
    override class var layerClass: AnyClass { CAMetalLayer.self }

    private let target: TwinSurfaceTarget
    private var link: CADisplayLink?
    private var attached = false
    private var pixels: (UInt32, UInt32) = (0, 0)

    init(target: TwinSurfaceTarget) {
        self.target = target
        super.init(frame: .zero)
        isOpaque = true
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
        target.render(time: link.timestamp)
    }
}
