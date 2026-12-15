import Foundation

/// One UI-thread-owned Rust session. Consume pixels before the next session call.
final class Run {
    private let session = bellwake_create()!
    private var held: UInt8 = 0

    deinit { bellwake_destroy(session) }

    func step(at microseconds: UInt64) {
        bellwake_step(session, microseconds)
    }

    var ticks: UInt32 { bellwake_ticks(session) }
    var pixels: UnsafePointer<UInt8> { bellwake_pixels(session)! }

    var time: String {
        let parts = Int(ticks) * 100 / 60
        return String(format: "%02d:%02d.%02d", parts / 6000, parts / 100 % 60, parts % 100)
    }

    func press(_ bit: UInt8) {
        held |= bit
        bellwake_buttons(session, held)
    }

    func release(_ bit: UInt8) {
        held &= ~bit
        bellwake_buttons(session, held)
    }

    func restart() {
        press(UInt8(BELLWAKE_RESTART))
        release(UInt8(BELLWAKE_RESTART))
    }

    func pause() {
        held = 0
        bellwake_pause(session)
    }
}
