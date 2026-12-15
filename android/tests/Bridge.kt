package dev.intrepion.bellwake

fun main() {
    Run().use { run ->
        check(run.width == 480 && run.height == 270)
        check(run.step(1_000_000) == 0L)
        run.press(Run.RIGHT)
        check(run.step(1_250_000) == 15L)
        check(run.time == "00:00.25")
        run.pause()
        check(run.step(11_250_000) == 15L)
        run.restart()
        check(run.step(11_500_000) == 0L)
        run.press(Run.JUMP)
        run.release(Run.JUMP)
        check(run.step(11_600_000) == 6L)
    }
}
