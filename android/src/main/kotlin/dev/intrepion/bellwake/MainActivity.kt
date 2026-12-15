package dev.intrepion.bellwake

import android.app.Activity
import android.content.pm.PackageManager
import android.graphics.*
import android.os.Bundle
import android.view.Gravity
import android.view.MotionEvent
import android.view.View
import android.widget.Button
import android.widget.LinearLayout
import android.widget.TextView
import kotlin.concurrent.thread

class MainActivity : Activity() {
    private val game = Run()
    private lateinit var surface: Surface
    private lateinit var timer: TextView
    private var resumed = false
    private val gold = 0xffffcd75.toInt()
    private val ink = 0xff171735.toInt()
    private val cream = 0xfffff3dd.toInt()

    private fun dp(value: Int) = (resources.displayMetrics.density * value).toInt()
    private fun cell(weight: Float = 1f) = LinearLayout.LayoutParams(0, -1, weight)
    private fun label(value: String, color: Int) = TextView(this).apply {
        text = value
        gravity = Gravity.CENTER
        typeface = Typeface.MONOSPACE
        textSize = 14f
        setTextColor(color)
    }

    private fun control(title: String, bit: Int) = Button(this).apply {
        text = title
        textSize = if (bit == Run.JUMP) 18f else 26f
        setTextColor(ink)
        background.setTint(if (bit == Run.JUMP) gold else cream)
        setOnTouchListener { _, event ->
            when (event.actionMasked) {
                MotionEvent.ACTION_DOWN -> game.press(bit)
                MotionEvent.ACTION_UP, MotionEvent.ACTION_CANCEL -> game.release(bit)
            }
            false // Keep native press feedback. The game receives both edges above.
        }
    }

    override fun onCreate(state: Bundle?) {
        super.onCreate(state)
        val root = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            setBackgroundColor(ink)
            setOnApplyWindowInsetsListener { v, i ->
                @Suppress("DEPRECATION")
                v.setPadding(i.systemWindowInsetLeft, i.systemWindowInsetTop,
                    i.systemWindowInsetRight, i.systemWindowInsetBottom)
                i
            }
        }
        val header = LinearLayout(this)
        timer = label(game.time, cream)
        val status = label("LOCAL", gold)
        header.addView(label("BELLWAKE", gold), cell())
        header.addView(timer, cell())
        header.addView(status, cell())
        header.addView(Button(this).apply {
            text = "Restart"
            setTextColor(cream)
            textSize = 12f
            setOnClickListener { game.restart() }
        }, cell())
        root.addView(header, -1, dp(48))

        surface = Surface()
        root.addView(surface, LinearLayout.LayoutParams(-1, 0, 1f))
        val controls = LinearLayout(this).apply {
            isMotionEventSplittingEnabled = true
            addView(control("◀", Run.LEFT), cell())
            addView(control("▶", Run.RIGHT), cell())
            addView(View(context), cell())
            addView(control("Jump", Run.JUMP), cell(1.4f))
        }
        root.addView(controls, -1, dp(62))
        setContentView(root)

        @Suppress("DEPRECATION")
        val base = packageManager.getApplicationInfo(packageName, PackageManager.GET_META_DATA)
            .metaData?.getString("bellwake.server")
        if (!base.isNullOrBlank() && base != "local") {
            thread(name = "GetCapabilities") {
                val result = discoveryStatus(base)
                runOnUiThread { if (!isDestroyed) status.text = result }
            }
        }
    }

    private fun updateFocus() {
        if (resumed && hasWindowFocus()) {
            surface.postInvalidateOnAnimation()
        } else {
            game.pause()
        }
    }

    override fun onResume() {
        super.onResume()
        resumed = true
        updateFocus()
    }

    override fun onPause() {
        resumed = false
        updateFocus()
        super.onPause()
    }

    override fun onWindowFocusChanged(focused: Boolean) {
        super.onWindowFocusChanged(focused)
        if (!isDestroyed) updateFocus()
    }

    override fun onDestroy() {
        game.close()
        super.onDestroy()
    }

    private inner class Surface : View(this@MainActivity) {
        private val bitmap = Bitmap.createBitmap(game.width, game.height, Bitmap.Config.ARGB_8888)
        private val bounds = Rect()
        private val paint = Paint().apply { isFilterBitmap = false }
        private var displayedTicks = 0L

        override fun onSizeChanged(w: Int, h: Int, oldw: Int, oldh: Int) {
            val scale = minOf(w.toFloat() / bitmap.width, h.toFloat() / bitmap.height)
            val x = (w - (bitmap.width * scale).toInt()) / 2
            val y = (h - (bitmap.height * scale).toInt()) / 2
            bounds.set(x, y, w - x, h - y)
        }

        override fun onDraw(canvas: Canvas) {
            if (resumed && hasWindowFocus()) {
                val ticks = game.step(System.nanoTime() / 1000)
                if (ticks != displayedTicks) {
                    displayedTicks = ticks
                    timer.text = game.time
                }
                game.render(bitmap)
                postInvalidateOnAnimation()
            }
            canvas.drawBitmap(bitmap, null, bounds, paint)
        }
    }
}
