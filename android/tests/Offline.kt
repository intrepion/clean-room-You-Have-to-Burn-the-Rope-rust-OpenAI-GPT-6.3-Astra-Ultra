package dev.intrepion.bellwake

fun main() {
    check(discoveryStatus(null) == "LOCAL")
    check(discoveryStatus("https://127.0.0.1:1") == "OFFLINE")
    System.getenv("BELLWAKE_TEST_SERVER")?.let { check(discoveryStatus(it) == "ONLINE") }
}
