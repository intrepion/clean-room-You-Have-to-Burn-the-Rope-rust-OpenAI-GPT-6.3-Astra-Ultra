import Foundation
#if canImport(FoundationNetworking)
import FoundationNetworking
#endif

private struct Capabilities: Decodable {
    let apiVersion: Int
}

func discoveryStatus(base: String?) async -> String {
    guard let base, !base.isEmpty else { return "LOCAL" }
    guard let server = URL(string: base), server.host != nil,
          ["https", "http"].contains(server.scheme) else { return "OFFLINE" }
    let url = server.appendingPathComponent("bellwake.v1.GameService/GetCapabilities")
    var request = URLRequest(url: url, timeoutInterval: 3)
    request.httpMethod = "POST"
    request.setValue("application/json", forHTTPHeaderField: "Content-Type")
    request.setValue("1", forHTTPHeaderField: "Connect-Protocol-Version")
    request.httpBody = Data("{}".utf8)
    do {
        let limit = 4096
        #if canImport(FoundationNetworking)
        // Linux host tests lack URLSession.AsyncBytes.
        let (data, response) = try await URLSession.shared.data(for: request)
        guard (response as? HTTPURLResponse)?.statusCode == 200, data.count <= limit
        else { return "OFFLINE" }
        #else
        let (bytes, response) = try await URLSession.shared.bytes(for: request)
        guard (response as? HTTPURLResponse)?.statusCode == 200 else { return "OFFLINE" }
        var data = Data()
        for try await byte in bytes {
            guard data.count < limit else { return "OFFLINE" }
            data.append(byte)
        }
        #endif
        guard try JSONDecoder().decode(Capabilities.self, from: data).apiVersion == 1
        else { return "OFFLINE" }
        return "ONLINE"
    } catch {
        return "OFFLINE"
    }
}
