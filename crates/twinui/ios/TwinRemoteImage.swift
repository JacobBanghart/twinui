// The screen's Image(url:): a picture from an https: address, cropped to its square, as Android's
// TwinRemoteImage.kt draws it through Coil. A small loader rather than AsyncImage, which keeps
// nothing on disk and decodes the whole picture, or a library: URLSession (so ATS and the app's
// NSPinnedDomains hold), ImageIO's thumbnails at the size drawn, a memory cache that a row
// scrolling back finds in its first frame, files in Caches/, and one download per address that
// stops when the last row waiting for it leaves.

import CryptoKit
import Foundation
import ImageIO
import SwiftUI
import UIKit

/// What an Image(url:) shows in the picture's place: an asset (the catalog's name, or a WebP's
/// file name beside it), or an SF Symbol at half the size, centered, in a color (nil: an Icon's
/// without one).
enum TwinStand {
    case asset(String)
    case symbol(String, Color?)
}

struct TwinRemoteImage<S: Shape>: View {
    let url: String
    let size: CGFloat
    let shape: S
    let label: String?
    var placeholder: TwinStand? = nil
    /// Nil: the placeholder.
    var failure: TwinStand? = nil

    @Environment(\.displayScale) private var scale
    /// What the last load of `key` came to.
    @State private var loaded: (key: String, image: UIImage?)?

    var body: some View {
        let pixels = max(1, Int((size * scale).rounded(.up)))
        let key = "\(pixels)|\(url)"
        let https = url.lowercased().hasPrefix("https://")
        // From memory in the first frame: a row that scrolls back doesn't show its placeholder.
        let image = https ? TwinImages.shared.remembered(key) ?? (loaded?.key == key ? loaded?.image : nil) : nil
        let failed = (!url.isEmpty && !https) || (loaded?.key == key && loaded?.image == nil)
        ZStack {
            if let image {
                Image(uiImage: image)
                    .resizable()
                    .scaledToFill()
            } else if let stand = failed ? (failure ?? placeholder) : placeholder {
                Self.draw(stand, size: size)
            }
        }
        .frame(width: size, height: size)
        .clipShape(shape)
        .contentShape(shape)
        .accessibilityElement(children: .ignore)
        .modifier(TwinRemoteLabel(label: label))
        // Cancelled when the view goes (a row scrolled away), or when the address changes.
        .task(id: key) {
            guard image == nil, https, let address = URL(string: url) else {
                if !url.isEmpty, !https { NSLog("twinui: Image(url:) loads https: only, not %@", Self.shown(url)) }
                return
            }
            do {
                let picture = try await TwinImages.shared.image(address, key: key, pixels: pixels)
                loaded = (key, picture)
            } catch is CancellationError {
            } catch let error as URLError where error.code == .cancelled {
            } catch {
                NSLog("twinui: Image(url:) didn't load %@: %@", Self.shown(url), String(describing: error))
                loaded = (key, nil)
            }
        }
    }

    @ViewBuilder
    private static func draw(_ stand: TwinStand, size: CGFloat) -> some View {
        switch stand {
        case .asset(let name):
            let picture = name.hasSuffix(".webp") ? Image(uiImage: UIImage(named: name) ?? UIImage()) : Image(name)
            picture.resizable().scaledToFill()
        case .symbol(let name, let color):
            let symbol = Image(systemName: name).resizable().scaledToFit().frame(width: size / 2, height: size / 2)
            if let color {
                symbol.foregroundStyle(color)
            } else {
                symbol
            }
        }
    }

    /// An address for the log, without its query (which may hold a token).
    private static func shown(_ url: String) -> String {
        String(url.prefix { $0 != "?" })
    }
}

/// Read as one image with its label, or hidden (decorative).
private struct TwinRemoteLabel: ViewModifier {
    let label: String?

    func body(content: Content) -> some View {
        if let label {
            content.accessibilityLabel(label).accessibilityAddTraits(.isImage)
        } else {
            content.accessibilityHidden(true)
        }
    }
}

enum TwinImageError: Error, CustomStringConvertible {
    case status(Int)
    case notAPicture

    var description: String {
        switch self {
        case .status(let code): return "HTTP \(code)"
        case .notAPicture: return "not a picture"
        }
    }
}

/// The app's one loader: decoded pictures in memory (by address and size), the downloaded bytes
/// on disk (250 MB in Caches/twinui-images, the oldest used dropped first), and one download per
/// address at a time.
final class TwinImages: @unchecked Sendable {
    static let shared = TwinImages()

    private let memory = NSCache<NSString, UIImage>()
    private let session: URLSession
    private let directory: URL
    private let lock = NSLock()
    private var downloads: [String: Download] = [:]
    private static let diskLimit = 250 * 1024 * 1024

    private final class Waiter {
        var gone = false
    }

    private final class Download {
        let task: Task<Data, Error>
        var waiting = 0

        init(task: Task<Data, Error>) {
            self.task = task
        }
    }

    private init() {
        // An eighth of the phone's memory, at most 128 MB, counted in decoded bytes.
        memory.totalCostLimit = Int(min(ProcessInfo.processInfo.physicalMemory / 8, 128 * 1024 * 1024))
        let configuration = URLSessionConfiguration.default
        // The bytes are kept below, whatever the server's cache headers say (as Coil keeps them).
        configuration.urlCache = nil
        configuration.requestCachePolicy = .reloadIgnoringLocalCacheData
        configuration.httpMaximumConnectionsPerHost = 6
        session = URLSession(configuration: configuration, delegate: HttpsOnly(), delegateQueue: nil)
        directory = FileManager.default.urls(for: .cachesDirectory, in: .userDomainMask)[0].appendingPathComponent("twinui-images", isDirectory: true)
        try? FileManager.default.createDirectory(at: directory, withIntermediateDirectories: true)
        let directory = directory
        DispatchQueue.global(qos: .utility).async { Self.trim(directory) }
    }

    /// The picture for `key` (pixels and address), if it's in memory.
    func remembered(_ key: String) -> UIImage? {
        memory.object(forKey: key as NSString)
    }

    /// The picture at `url`, decoded `pixels` across its shorter side (its square, filled).
    func image(_ url: URL, key: String, pixels: Int) async throws -> UIImage {
        let data = try await bytes(url)
        try Task.checkCancellation()
        guard let image = Self.decode(data, pixels: pixels) else { throw TwinImageError.notAPicture }
        let cost = image.cgImage.map { $0.bytesPerRow * $0.height } ?? data.count
        memory.setObject(image, forKey: key as NSString, cost: cost)
        return image
    }

    /// The address's bytes, from disk or downloaded (and kept). A download stops when every row
    /// waiting for it has gone.
    private func bytes(_ url: URL) async throws -> Data {
        let name = SHA256.hash(data: Data(url.absoluteString.utf8)).map { String(format: "%02x", $0) }.joined()
        let file = directory.appendingPathComponent(name)
        if let data = try? Data(contentsOf: file) {
            try? FileManager.default.setAttributes([.modificationDate: Date()], ofItemAtPath: file.path)
            return data
        }
        let download: Download = lock.withLock {
            if let download = downloads[name] {
                download.waiting += 1
                return download
            }
            let session = session
            let download = Download(task: Task.detached {
                var request = URLRequest(url: url)
                request.timeoutInterval = 30
                let (data, response) = try await session.data(for: request)
                let status = (response as? HTTPURLResponse)?.statusCode ?? 0
                guard (200..<300).contains(status) else { throw TwinImageError.status(status) }
                try? data.write(to: file, options: .atomic)
                return data
            })
            download.waiting = 1
            downloads[name] = download
            return download
        }
        // Each row waiting leaves once: when its load is cancelled (it scrolled away), or when the
        // download ends. The last to leave stops a download still running (closing its connection).
        let waiter = Waiter()
        let leave = { [self] in
            lock.withLock {
                guard !waiter.gone else { return }
                waiter.gone = true
                download.waiting -= 1
                if download.waiting == 0 {
                    download.task.cancel()
                    if downloads[name] === download { downloads[name] = nil }
                }
            }
        }
        return try await withTaskCancellationHandler {
            defer { leave() }
            return try await download.task.value
        } onCancel: {
            leave()
        }
    }

    /// A thumbnail with its shorter side `pixels` long (no bigger than the picture), turned
    /// upright, decoded now (off the main thread) rather than when it's first drawn.
    private static func decode(_ data: Data, pixels: Int) -> UIImage? {
        guard let source = CGImageSourceCreateWithData(data as CFData, [kCGImageSourceShouldCache: false] as CFDictionary) else { return nil }
        var longest = pixels
        if let properties = CGImageSourceCopyPropertiesAtIndex(source, 0, nil) as? [CFString: Any],
           let width = properties[kCGImagePropertyPixelWidth] as? Int, let height = properties[kCGImagePropertyPixelHeight] as? Int,
           min(width, height) > 0 {
            let long = max(width, height), short = min(width, height)
            longest = min(long, Int((Double(pixels) * Double(long) / Double(short)).rounded(.up)))
        }
        let options = [
            kCGImageSourceCreateThumbnailFromImageAlways: true,
            kCGImageSourceCreateThumbnailWithTransform: true,
            kCGImageSourceShouldCacheImmediately: true,
            kCGImageSourceThumbnailMaxPixelSize: longest,
        ] as CFDictionary
        return CGImageSourceCreateThumbnailAtIndex(source, 0, options).map { UIImage(cgImage: $0) }
    }

    /// Drops the least recently used files past the limit.
    private static func trim(_ directory: URL) {
        let keys: [URLResourceKey] = [.contentModificationDateKey, .totalFileAllocatedSizeKey]
        guard let files = try? FileManager.default.contentsOfDirectory(at: directory, includingPropertiesForKeys: keys) else { return }
        var entries = files.compactMap { file -> (URL, Date, Int)? in
            guard let values = try? file.resourceValues(forKeys: Set(keys)) else { return nil }
            return (file, values.contentModificationDate ?? .distantPast, values.totalFileAllocatedSize ?? 0)
        }
        var total = entries.reduce(0) { $0 + $1.2 }
        entries.sort { $0.1 < $1.1 }
        for (file, _, size) in entries where total > diskLimit {
            try? FileManager.default.removeItem(at: file)
            total -= size
        }
    }
}

/// A redirect is followed only to https: (ATS refuses http: anyway, unless an app allows it).
private final class HttpsOnly: NSObject, URLSessionTaskDelegate {
    func urlSession(_ session: URLSession, task: URLSessionTask, willPerformHTTPRedirection response: HTTPURLResponse, newRequest request: URLRequest, completionHandler: @escaping (URLRequest?) -> Void) {
        completionHandler(request.url?.scheme?.lowercased() == "https" ? request : nil)
    }
}
