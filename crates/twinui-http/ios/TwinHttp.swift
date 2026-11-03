import Foundation

/// twinui-http on iOS: URLSession (HTTP/2 and 3, the system proxy and VPN, App Transport
/// Security, the URL cache). Each answer comes on the session's delegate queue, not the main
/// thread.
enum TwinHttp {
    static func install() {
        installHttpPlatform(platform: Adapter())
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
                return .tls(message: error.localizedDescription)
            case .appTransportSecurityRequiresSecureConnection:
                return .notPermitted(message: error.localizedDescription)
            default:
                return .other(message: error.localizedDescription)
            }
        }
    }
}
