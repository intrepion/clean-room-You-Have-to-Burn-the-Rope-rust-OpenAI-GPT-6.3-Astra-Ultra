@main
enum BridgeTest {
    static func main() {
        let run = Run()
        run.step(at: 5_000_000)
        precondition(run.time == "00:00.00")
        run.press(UInt8(BELLWAKE_RIGHT))
        run.step(at: 5_250_000)
        precondition(run.time == "00:00.25")
        run.pause()
        run.step(at: 10_000_000)
        precondition(run.time == "00:00.25")
        run.restart()
        run.step(at: 10_500_000)
        precondition(run.time == "00:00.00")
        precondition(run.pixels[4 * Int(BELLWAKE_WIDTH * BELLWAKE_HEIGHT) - 1] == 255)
    }
}
