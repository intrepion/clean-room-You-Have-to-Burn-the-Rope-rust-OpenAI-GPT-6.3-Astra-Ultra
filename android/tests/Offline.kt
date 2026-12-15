package dev.intrepion.bellwake

import com.sun.net.httpserver.HttpServer
import java.net.InetSocketAddress

private fun probe(reply: String): String {
    val server = HttpServer.create(InetSocketAddress("127.0.0.1", 0), 0)
    server.createContext("/bellwake.v1.GameService/GetCapabilities") { request ->
        val body = reply.toByteArray()
        request.responseHeaders.set("Content-Type", "application/json")
        request.sendResponseHeaders(200, body.size.toLong())
        request.responseBody.use { it.write(body) }
    }
    server.start()
    return try {
        discoveryStatus("http://127.0.0.1:${server.address.port}")
    } finally {
        server.stop(0)
    }
}

fun main() {
    check(discoveryStatus(null) == "LOCAL")
    check(discoveryStatus("https://127.0.0.1:1") == "OFFLINE")
    check(probe("""{"apiVersion":1}""") == "ONLINE")
    check(probe("""{"apiVersion":1.9}""") == "OFFLINE")
    check(probe("""{"apiVersion":"1"}""") == "OFFLINE")
    val limit = """{"apiVersion":1}""".padEnd(4096)
    check(probe(limit) == "ONLINE")
    check(probe(limit + " ") == "OFFLINE")
    System.getenv("BELLWAKE_TEST_SERVER")?.let { check(discoveryStatus(it) == "ONLINE") }
}
