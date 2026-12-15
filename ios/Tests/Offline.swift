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
        let response = HTTPURLResponse(url: url, statusCode: 200, httpVersion: nil, headerFields: nil)!
        client?.urlProtocol(self, didReceive: response, cacheStoragePolicy: .notAllowed)
        let size = url.path.hasPrefix("/oversized/") ? 4097 : 4096
        let body = #"{"apiVersion":1}"#.padding(toLength: size, withPad: " ", startingAt: 0)
        client?.urlProtocol(self, didLoad: Data(body.utf8))
        client?.urlProtocolDidFinishLoading(self)
    }

    override func stopLoading() {}
}

@main
enum OfflineTest {
    static func main() async {
        precondition(URLProtocol.registerClass(Response.self))
        let local = await discoveryStatus(base: nil)
        let unavailable = await discoveryStatus(base: "https://127.0.0.1:1")
        precondition(local == "LOCAL")
        precondition(unavailable == "OFFLINE")
        let atLimit = await discoveryStatus(base: "https://fixture.invalid/")
        let oversized = await discoveryStatus(base: "https://fixture.invalid/oversized/")
        precondition(atLimit == "ONLINE")
        precondition(oversized == "OFFLINE")
        if let url = ProcessInfo.processInfo.environment["BELLWAKE_TEST_SERVER"] {
            let available = await discoveryStatus(base: url)
            precondition(available == "ONLINE")
        }
    }
}
