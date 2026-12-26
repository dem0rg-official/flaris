package app.flaris.ui.screens

import android.graphics.Color as AndroidColor
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.gestures.detectDragGestures
import androidx.compose.foundation.gestures.detectTapGestures
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.LazyRow
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.FilterChip
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Slider
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.State
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.unit.dp
import app.flaris.FlarisUiState
import app.flaris.i18n.LocalFlarisStrings
import app.flaris.ui.components.HexColorInputRow
import app.flaris.ui.components.LiveStripVisualizer
import app.flaris.ui.components.argbToHsv
import app.flaris.ui.frosted.FrostedCard
import kotlin.math.atan2
import kotlin.math.cos
import kotlin.math.hypot
import kotlin.math.sin

@Composable
fun ColorScreen(
    state: FlarisUiState,
    livePixels: State<List<UInt>>,
    onSelectColor: (UInt, Boolean) -> Unit,
    onCommitRecentColor: (UInt) -> Unit,
    onClearRecentColors: () -> Unit,
    onSelectCct: (Int) -> Unit,
    onBrightnessChange: (Int) -> Unit,
    contentPadding: PaddingValues,
) {
    val str = LocalFlarisStrings.current
    val activeDevice = remember(state.devices, state.activeDeviceId) {
        state.devices.find { it.id == state.activeDeviceId }
    }
    val supportsCct = activeDevice?.supportsCct == true

    var modeCct by remember(state.activeDeviceId) { mutableStateOf(false) }
    val initHsv = remember(state.activeDeviceId) { argbToHsv(state.selectedColorArgb) }
    var hue by remember(state.activeDeviceId) { mutableFloatStateOf(initHsv[0]) }
    var sat by remember(state.activeDeviceId) { mutableFloatStateOf(initHsv[1]) }

    LaunchedEffect(supportsCct) {
        if (!supportsCct && modeCct) modeCct = false
    }

    val presets = remember(str.isRu) {
        if (str.isRu) {
            listOf(
                "Коралл" to 0xFFFF4D79u,
                "Янтарь" to 0xFFFFB84Du,
                "Бирюза" to 0xFF38E8FFu,
                "Неон" to 0xFF9D6BFFu,
                "Изумруд" to 0xFF32E875u,
                "Закат" to 0xFFFF5E3Au,
                "Тёплый" to 0xFFFFD199u,
                "Лёд" to 0xFFC7EEFFu,
            )
        } else {
            listOf(
                "Coral" to 0xFFFF4D79u,
                "Amber" to 0xFFFFB84Du,
                "Cyan" to 0xFF38E8FFu,
                "Neon" to 0xFF9D6BFFu,
                "Emerald" to 0xFF32E875u,
                "Sunset" to 0xFFFF5E3Au,
                "Warm" to 0xFFFFD199u,
                "Ice" to 0xFFC7EEFFu,
            )
        }
    }

    LazyColumn(
        modifier = Modifier.fillMaxSize(),
        contentPadding = contentPadding,
        verticalArrangement = Arrangement.spacedBy(16.dp),
    ) {
        item {
            Text(str.colorTitle, style = MaterialTheme.typography.headlineMedium)
            if (activeDevice != null) {
                Text(
                    text = "${activeDevice.name} · ${activeDevice.protocol}",
                    style = MaterialTheme.typography.bodyMedium,
                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                )
            }
            if (supportsCct) {
                Spacer(Modifier.height(8.dp))
                Row(horizontalArrangement = Arrangement.spacedBy(10.dp)) {
                    FilterChip(
                        selected = !modeCct,
                        onClick = { modeCct = false },
                        label = { Text(str.modeRgbHsv, maxLines = 1, softWrap = false) },
                    )
                    FilterChip(
                        selected = modeCct,
                        onClick = { modeCct = true },
                        label = { Text(str.modeCct, maxLines = 1, softWrap = false) },
                    )
                }
            }
        }

        item {
            FrostedCard(
                shape = RoundedCornerShape(26.dp),
                modifier = Modifier.fillMaxWidth(),
            ) {
                Column(
                    modifier = Modifier.padding(18.dp),
                    horizontalAlignment = Alignment.CenterHorizontally,
                ) {
                    LiveStripVisualizer(pixelsState = livePixels, height = 44.dp)
                    Spacer(Modifier.height(16.dp))

                    if (!modeCct || !supportsCct) {
                        HsvColorWheel(
                            hue = hue,
                            sat = sat,
                            onChange = { h, s ->
                                hue = h
                                sat = s
                                val argb = AndroidColor.HSVToColor(floatArrayOf(h, s, 1f)).toUInt()
                                onSelectColor(argb, false)
                            },
                            onFinish = { h, s ->
                                val argb = AndroidColor.HSVToColor(floatArrayOf(h, s, 1f)).toUInt()
                                onCommitRecentColor(argb)
                            },
                            modifier = Modifier.size(226.dp),
                        )
                        Spacer(Modifier.height(14.dp))
                        HexColorInputRow(
                            currentArgb = state.selectedColorArgb,
                            onApplyColor = { argb ->
                                val hsv = argbToHsv(argb)
                                hue = hsv[0]
                                sat = hsv[1]
                                onSelectColor(argb, true)
                            },
                        )
                    } else {
                        Column(modifier = Modifier.fillMaxWidth()) {
                            Text(
                                text = "${state.cctKelvin} K",
                                style = MaterialTheme.typography.displaySmall,
                                modifier = Modifier.align(Alignment.CenterHorizontally),
                            )
                            Spacer(Modifier.height(10.dp))
                            Box(
                                modifier = Modifier
                                    .fillMaxWidth()
                                    .height(22.dp)
                                    .clip(RoundedCornerShape(11.dp))
                                    .background(
                                        Brush.horizontalGradient(
                                            listOf(
                                                Color(0xFFFFAE66),
                                                Color(0xFFFFF4E0),
                                                Color(0xFFD6ECFF),
                                            )
                                        )
                                    )
                            )
                            Slider(
                                value = state.cctKelvin.toFloat(),
                                onValueChange = { onSelectCct(it.toInt()) },
                                valueRange = 2700f..6500f,
                            )
                            Row(
                                modifier = Modifier.fillMaxWidth(),
                                horizontalArrangement = Arrangement.SpaceBetween,
                            ) {
                                Text(str.warm, style = MaterialTheme.typography.labelSmall)
                                Text(str.neutral, style = MaterialTheme.typography.labelSmall)
                                Text(str.cool, style = MaterialTheme.typography.labelSmall)
                            }
                        }
                    }

                    Spacer(Modifier.height(16.dp))
                    Row(
                        modifier = Modifier.fillMaxWidth(),
                        horizontalArrangement = Arrangement.SpaceBetween,
                    ) {
                        Text("${str.brightnessGamma} (γ ${String.format("%.1f", state.settings.gamma)})", style = MaterialTheme.typography.labelLarge)
                        Text("${(state.brightness * 100) / 255}%", style = MaterialTheme.typography.labelLarge)
                    }
                    Slider(
                        value = state.brightness.toFloat(),
                        onValueChange = { onBrightnessChange(it.toInt()) },
                        valueRange = 5f..255f,
                    )
                }
            }
        }

        item {
            Text(str.quickPresets, style = MaterialTheme.typography.titleMedium)
            Spacer(Modifier.height(8.dp))
            LazyRow(horizontalArrangement = Arrangement.spacedBy(10.dp)) {
                items(presets) { (label, argb) ->
                    FrostedCard(
                        shape = RoundedCornerShape(18.dp),
                        modifier = Modifier
                            .clip(RoundedCornerShape(18.dp))
                            .clickable {
                                modeCct = false
                                val hsv = argbToHsv(argb)
                                hue = hsv[0]
                                sat = hsv[1]
                                onSelectColor(argb, true)
                            }
                    ) {
                        Row(
                            modifier = Modifier.padding(horizontal = 12.dp, vertical = 10.dp),
                            verticalAlignment = Alignment.CenterVertically,
                            horizontalArrangement = Arrangement.spacedBy(8.dp),
                        ) {
                            Box(
                                modifier = Modifier
                                    .size(20.dp)
                                    .clip(CircleShape)
                                    .background(Color(argb.toInt()))
                            )
                            Text(label, style = MaterialTheme.typography.labelLarge, maxLines = 1, softWrap = false)
                        }
                    }
                }
            }
        }

        if (state.settings.recentColorsArgb.isNotEmpty()) {
            item {
                Row(
                    modifier = Modifier.fillMaxWidth(),
                    horizontalArrangement = Arrangement.SpaceBetween,
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    Text(str.recentColors, style = MaterialTheme.typography.titleMedium)
                    TextButton(onClick = onClearRecentColors) {
                        Text(str.clear, maxLines = 1, softWrap = false)
                    }
                }
                LazyRow(horizontalArrangement = Arrangement.spacedBy(10.dp)) {
                    items(state.settings.recentColorsArgb) { argb ->
                        Box(
                            modifier = Modifier
                                .size(40.dp)
                                .clip(CircleShape)
                                .background(Color(argb.toInt()))
                                .border(
                                    width = if (argb == state.selectedColorArgb) 2.5.dp else 1.dp,
                                    color = if (argb == state.selectedColorArgb) Color.White else Color.White.copy(alpha = 0.25f),
                                    shape = CircleShape,
                                )
                                .clickable {
                                    modeCct = false
                                    val hsv = argbToHsv(argb)
                                    hue = hsv[0]
                                    sat = hsv[1]
                                    onSelectColor(argb, true)
                                }
                        )
                    }
                }
            }
        }
    }
}

@Composable
private fun HsvColorWheel(
    hue: Float,
    sat: Float,
    onChange: (Float, Float) -> Unit,
    onFinish: (Float, Float) -> Unit,
    modifier: Modifier = Modifier,
) {
    var lastH by remember { mutableFloatStateOf(hue) }
    var lastS by remember { mutableFloatStateOf(sat) }

    fun updateFromOffset(offset: Offset, width: Float, height: Float) {
        val cx = width / 2f
        val cy = height / 2f
        val radius = minOf(cx, cy)
        val dx = offset.x - cx
        val dy = offset.y - cy
        val dist = hypot(dx, dy).coerceAtMost(radius)
        val angle = (Math.toDegrees(atan2(dy.toDouble(), dx.toDouble())).toFloat() + 360f) % 360f
        lastH = angle
        lastS = (dist / radius).coerceIn(0f, 1f)
        onChange(lastH, lastS)
    }

    Canvas(
        modifier = modifier
            .pointerInput(Unit) {
                detectTapGestures { offset ->
                    updateFromOffset(offset, size.width.toFloat(), size.height.toFloat())
                    onFinish(lastH, lastS)
                }
            }
            .pointerInput(Unit) {
                detectDragGestures(
                    onDragEnd = { onFinish(lastH, lastS) },
                    onDragCancel = { onFinish(lastH, lastS) },
                ) { change, _ ->
                    change.consume()
                    updateFromOffset(change.position, size.width.toFloat(), size.height.toFloat())
                }
            }
    ) {
        val radius = size.minDimension / 2f
        val center = Offset(size.width / 2f, size.height / 2f)

        drawCircle(
            brush = Brush.sweepGradient(
                colors = listOf(
                    Color.Red,
                    Color.Yellow,
                    Color.Green,
                    Color.Cyan,
                    Color.Blue,
                    Color.Magenta,
                    Color.Red,
                ),
                center = center,
            ),
            radius = radius,
            center = center,
        )

        drawCircle(
            brush = Brush.radialGradient(
                colors = listOf(Color.White, Color.Transparent),
                center = center,
                radius = radius,
            ),
            radius = radius,
            center = center,
        )

        val rad = Math.toRadians(hue.toDouble())
        val thumbX = center.x + cos(rad).toFloat() * sat * radius
        val thumbY = center.y + sin(rad).toFloat() * sat * radius
        val thumbColor = Color(AndroidColor.HSVToColor(floatArrayOf(hue, sat, 1f)))

        drawCircle(color = Color.White, radius = 15.dp.toPx(), center = Offset(thumbX, thumbY))
        drawCircle(color = thumbColor, radius = 11.dp.toPx(), center = Offset(thumbX, thumbY))
    }
}
