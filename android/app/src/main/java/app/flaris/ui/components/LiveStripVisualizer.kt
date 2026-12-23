package app.flaris.ui.components

import androidx.compose.foundation.Canvas
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.runtime.Composable
import androidx.compose.runtime.State
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp

/**
 * Zero-recomposition 60/120 FPS LED strip visualizer.
 * Reads `pixelsState.value` exclusively inside the GPU draw phase (`Canvas`),
 * avoiding any Compose tree recompositions or per-diode Brush allocations.
 */
@Composable
fun LiveStripVisualizer(
    pixelsState: State<List<UInt>>,
    modifier: Modifier = Modifier,
    height: Dp = 46.dp,
    powerOn: Boolean = true,
) {
    Canvas(
        modifier = modifier
            .fillMaxWidth()
            .height(height)
    ) {
        val pixelsArgb = pixelsState.value
        val count = pixelsArgb.size.coerceAtLeast(1)
        val stripTrackHeight = size.height * 0.30f
        val trackTop = (size.height - stripTrackHeight) / 2f

        drawRoundRect(
            color = Color(0xFF0A0D17).copy(alpha = 0.72f),
            topLeft = Offset(0f, trackTop),
            size = Size(size.width, stripTrackHeight),
            cornerRadius = CornerRadius(stripTrackHeight / 2f, stripTrackHeight / 2f)
        )

        val step = size.width / count.toFloat()
        val ledRadius = (step * 0.36f).coerceIn(3f, size.height * 0.19f)
        val haloOuter = (ledRadius * 2.4f).coerceAtMost(size.height * 0.48f)
        val haloInner = (ledRadius * 1.55f).coerceAtMost(size.height * 0.34f)
        val centerY = size.height / 2f

        for (i in 0 until count) {
            val argb = pixelsArgb[i].toInt()
            val color = if (powerOn) Color(argb) else Color(0xFF1C2133)
            val cx = step * i + step / 2f
            val center = Offset(cx, centerY)

            if (powerOn) {
                // Lightweight concentric glow (zero Brush shader allocations per frame!)
                drawCircle(color = color.copy(alpha = 0.14f), radius = haloOuter, center = center)
                drawCircle(color = color.copy(alpha = 0.30f), radius = haloInner, center = center)
            }
            drawCircle(color = color, radius = ledRadius, center = center)
            if (powerOn) {
                drawCircle(color = Color.White.copy(alpha = 0.42f), radius = ledRadius * 0.36f, center = center)
            }
        }
    }
}
