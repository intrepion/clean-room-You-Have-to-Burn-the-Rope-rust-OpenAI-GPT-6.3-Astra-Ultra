import Foundation
#if canImport(FoundationNetworking)
import FoundationNetworking
#endif

private final class Response: URLProtocol {
    override class func canInit(with request: URLRequest) -> Bool {
        request.url?.host == "fixture.invalid"
    }

    override class func canonicalRequest(for request: URLRequest) -> URLRequest { request }

    override func startLoading() {
        let url = request.url!
        precondition(request.httpMethod == "POST")
        precondition(request.value(forHTTPHeaderField: "Connect-Protocol-Version") == "1")
        precondition(url.path.hasSuffix("/bellwake.v1.GameService/GetCapabilities"))
        let status = url.path.hasPrefix("/error/") ? 503 : 200
        let response = HTTPURLResponse(url: url, statusCode: status, httpVersion: nil, headerFields: nil)!
        client?.urlProtocol(self, didReceive: response, cacheStoragePolicy: .notAllowed)
        let size = url.path.hasPrefix("/oversized/") ? 4097 : 4096
        let json = switch url.pathComponents[1] {
        case "wrong-version": #"{"apiVersion":2}"#
        case "malformed": "{"
        default: #"{"apiVersion":1}"#
        }
        let body = json.padding(toLength: size, withPad: " ", startingAt: 0)
        client?.urlProtocol(self, didLoad: Data(body.utf8))
        client?.urlProtocolDidFinishLoading(self)
    }

    override func stopLoading() {}
}

@main
enum OfflineTest {
    static func main() async {
        precondition(URLProtocol.registerClass(Response.self))
        for base in [nil, ""] {
            let local = await discoveryStatus(base: base)
            precondition(local == "LOCAL")
        }
        for base in ["https://127.0.0.1:1", "relative/path", "file://fixture.invalid/",
                     "https://fixture.invalid/error/", "https://fixture.invalid/oversized/",
                     "https://fixture.invalid/wrong-version/", "https://fixture.invalid/malformed/"] {
            let result = await discoveryStatus(base: base)
            precondition(result == "OFFLINE", "Unexpected discovery status for \(base)")
        }
        let atLimit = await discoveryStatus(base: "https://fixture.invalid/")
        precondition(atLimit == "ONLINE")
        if let url = ProcessInfo.processInfo.environment["BELLWAKE_TEST_SERVER"] {
            let available = await discoveryStatus(base: url)
            precondition(available == "ONLINE")
        }
    }
}
