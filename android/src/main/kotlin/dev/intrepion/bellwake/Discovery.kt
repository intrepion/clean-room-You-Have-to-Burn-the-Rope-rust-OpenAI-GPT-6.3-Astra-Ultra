package dev.intrepion.bellwake

import java.net.HttpURLConnection
import java.net.URI
import org.json.JSONObject

private const val MAX_RESPONSE_BYTES = 4096

/** Called on a worker thread. Optional server discovery never gates gameplay. */
internal fun discoveryStatus(base: String?): String {
    if (base.isNullOrBlank()) return "LOCAL"
    return try {
        val url = URI(base.trimEnd('/') + "/bellwake.v1.GameService/GetCapabilities")
        if (url.scheme != "https" && url.scheme != "http") return "OFFLINE"
        val connection = url.toURL().openConnection() as HttpURLConnection
        try {
            connection.connectTimeout = 3000
            connection.readTimeout = 3000
            connection.requestMethod = "POST"
            connection.doOutput = true
            connection.setRequestProperty("Content-Type", "application/json")
            connection.setRequestProperty("Connect-Protocol-Version", "1")
            connection.outputStream.use { it.write("{}".toByteArray()) }
            if (connection.responseCode != 200) return "OFFLINE"
            val data = connection.inputStream.use { stream ->
                // Probe one byte beyond the limit, including for chunked responses.
                val bytes = ByteArray(MAX_RESPONSE_BYTES + 1)
                var size = 0
                while (size < bytes.size) {
                    val read = stream.read(bytes, size, bytes.size - size)
                    if (read < 0) break
                    size += read
                }
                if (size > MAX_RESPONSE_BYTES) return "OFFLINE"
                bytes.decodeToString(endIndex = size)
            }
            if (JSONObject(data).opt("apiVersion") == 1) "ONLINE" else "OFFLINE"
        } finally {
            connection.disconnect()
        }
    } catch (_: Exception) {
        "OFFLINE"
    }
}
