import Foundation
import Security

/// twinui-http on iOS: URLSession (HTTP/2 and 3, the system proxy and VPN, App Transport
/// Security, the URL cache). Each answer comes on the session's delegate queue, not the main
/// thread.
///
/// Certificate pins (twinui.toml `[[http.pins]]`) are in Info.plist's NSPinnedDomains, which ATS
/// enforces for URLSession; install() reads them back for the Rust client.
enum TwinHttp {
    static func install() {
        installHttpPlatform(platform: Adapter())
        installHttpPins(pins: pins)
    }

    /// NSAppTransportSecurity › NSPinnedDomains, as the CLI writes it: per domain,
    /// NSIncludesSubdomains and NSPinnedCAIdentities or NSPinnedLeafIdentities. iOS has no expiry.
    static let pins: [PinSet] = {
        guard let ats = Bundle.main.object(forInfoDictionaryKey: "NSAppTransportSecurity") as? [String: Any],
              let domains = ats["NSPinnedDomains"] as? [String: [String: Any]]
        else { return [] }
        return domains.flatMap { domain, config -> [PinSet] in
            let subdomains = config["NSIncludesSubdomains"] as? Bool ?? false
            func keys(_ name: String) -> [String] {
                (config[name] as? [[String: Any]] ?? []).compactMap { $0["SPKI-SHA256-BASE64"] as? String }
            }
            return [(keys("NSPinnedCAIdentities"), PinScope.ca), (keys("NSPinnedLeafIdentities"), PinScope.leaf)]
                .filter { !$0.0.isEmpty }
                .map { PinSet(domain: domain.lowercased(), includeSubdomains: subdomains, pins: $0.0, scope: $0.1, expires: "") }
        }
    }()

    /// Whether a pin set covers `host`.
    static func pinned(_ host: String) -> Bool {
        pins.contains { host == $0.domain || ($0.includeSubdomains && host.hasSuffix("." + $0.domain)) }
    }

    private final class Adapter: HttpPlatform, @unchecked Sendable {
        private let session: URLSession = {
            let configuration = URLSessionConfiguration.default
            // Fail at once when offline, as the Rust client does, rather than wait for a network.
            configuration.waitsForConnectivity = false
            return URLSession(configuration: configuration)
        }()

        func send(request: Request, answer: HttpAnswer) {
            guard let url = URL(string: request.url) else {
                return answer.fail(error: .other(message: "not a URL: \(request.url)"))
            }
            var urlRequest = URLRequest(url: url)
            urlRequest.httpMethod = request.method
            if request.timeoutMs > 0 {
                urlRequest.timeoutInterval = TimeInterval(request.timeoutMs) / 1000
            }
            for header in request.headers {
                urlRequest.addValue(header.value, forHTTPHeaderField: header.name)
            }
            if !request.body.isEmpty {
                urlRequest.httpBody = request.body
            }
            session.dataTask(with: urlRequest) { data, response, error in
                if let error {
                    return answer.fail(error: Self.map(error))
                }
                guard let http = response as? HTTPURLResponse else {
                    return answer.fail(error: .other(message: "not an HTTP response"))
                }
                let headers = http.allHeaderFields.map { Header(name: "\($0.key)", value: "\($0.value)") }
                let start = DispatchTime.now().uptimeNanoseconds
                let body = data ?? Data()
                answer.respond(response: Response(status: UInt16(http.statusCode), headers: headers, body: body))
                let micros = (DispatchTime.now().uptimeNanoseconds - start) / 1000
                NSLog("twinui-http: respond: %ld bytes into Rust in %llu µs", body.count, micros)
            }.resume()
        }

        private static func map(_ error: Error) -> HttpError {
            guard let error = error as? URLError else { return .other(message: "\(error)") }
            switch error.code {
            case .timedOut:
                return .timeout
            case .notConnectedToInternet, .cannotFindHost, .cannotConnectToHost, .dnsLookupFailed,
                 .networkConnectionLost, .internationalRoamingOff, .dataNotAllowed:
                return .unreachable(message: error.localizedDescription)
            case .secureConnectionFailed, .serverCertificateUntrusted, .serverCertificateHasBadDate,
                 .serverCertificateNotYetValid, .serverCertificateHasUnknownRoot, .clientCertificateRejected,
                 .clientCertificateRequired:
                if let pins = pinFailure(error) { return .pinning(message: pins) }
                return .tls(message: error.localizedDescription)
            case .appTransportSecurityRequiresSecureConnection:
                return .notPermitted(message: error.localizedDescription)
            default:
                return .other(message: error.localizedDescription)
            }
        }

        /// ATS refused a pinned host's certificate, and the server's chain is trusted on its own:
        /// what failed was the pins, and this says why. The trust the URLError carries fails
        /// again ("certificates do not meet pinning requirements", -9886), and so does any SSL
        /// trust for that host in this process (ATS applies its pins to them too): every pin
        /// failure read as TLS. So the chain is evaluated with no hostname, where no pins apply.
        /// (A pinned host's certificate for another name passes that too, and is reported here
        /// with the system's words for it.) ATS gives a pin failure secureConnectionFailed
        /// (-1200) on iOS 26; every TLS code is checked this way.
        private static func pinFailure(_ error: URLError) -> String? {
            guard let host = error.failingURL?.host?.lowercased(), TwinHttp.pinned(host),
                  let value = error.userInfo[NSURLErrorFailingURLPeerTrustErrorKey],
                  CFGetTypeID(value as CFTypeRef) == SecTrustGetTypeID()
            else { return nil }
            let pinned = value as! SecTrust
            var refused: CFError?
            guard !SecTrustEvaluateWithError(pinned, &refused),
                  let chain = SecTrustCopyCertificateChain(pinned) as? [SecCertificate]
            else { return nil }
            var plain: SecTrust?
            guard SecTrustCreateWithCertificates(chain as CFArray, SecPolicyCreateSSL(true, nil), &plain) == errSecSuccess,
                  let plain, SecTrustEvaluateWithError(plain, nil)
            else { return nil }
            return refused.map { CFErrorCopyDescription($0) as String } ?? error.localizedDescription
        }
    }
}
