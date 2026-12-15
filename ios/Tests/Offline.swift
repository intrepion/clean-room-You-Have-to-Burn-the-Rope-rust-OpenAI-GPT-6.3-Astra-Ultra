import Foundation

@main
enum OfflineTest {
    static func main() async {
        let local = await discoveryStatus(base: nil)
        let unavailable = await discoveryStatus(base: "https://127.0.0.1:1")
        precondition(local == "LOCAL")
        precondition(unavailable == "OFFLINE")
        if let url = ProcessInfo.processInfo.environment["BELLWAKE_TEST_SERVER"] {
            let available = await discoveryStatus(base: url)
            precondition(available == "ONLINE")
        }
    }
}
