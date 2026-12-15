package dev.intrepion.bellwake

import android.graphics.Bitmap

/** All calls, including close, belong to the UI thread. */
internal class Run : AutoCloseable {
    companion object {
        const val LEFT = 1
        const val RIGHT = 2
        const val JUMP = 4
        private const val RESTART = 8

        init { System.loadLibrary("bellwake") }
    }

    private external fun frameWidth(): Int
    private external fun frameHeight(): Int
    private external fun create(): Long
    private external fun destroy(session: Long)
    private external fun buttons(session: Long, held: Int)
    private external fun suspendInput(session: Long)
    private external fun advance(session: Long, nowUs: Long): Long
    private external fun copyFrame(session: Long, output: Bitmap): Boolean

    val width = frameWidth()
    val height = frameHeight()
    private var session = create()
    private var held = 0
    private var ticks = 0L
    private val active get() = session.also { check(it != 0L) }

    fun step(nowUs: Long): Long {
        ticks = advance(active, nowUs)
        return ticks
    }

    fun render(output: Bitmap) = check(copyFrame(active, output))

    val time: String
        get() {
            val parts = ticks * 100 / 60
            fun pair(n: Long) = n.toString().padStart(2, '0')
            return "${pair(parts / 6000)}:${pair(parts / 100 % 60)}.${pair(parts % 100)}"
        }

    fun press(bit: Int) {
        held = held or bit
        buttons(active, held)
    }

    fun release(bit: Int) {
        held = held and bit.inv()
        buttons(active, held)
    }

    fun restart() {
        press(RESTART)
        release(RESTART)
    }

    fun pause() {
        held = 0
        suspendInput(active)
    }

    override fun close() {
        if (session != 0L) {
            destroy(session)
            session = 0
        }
    }
}
