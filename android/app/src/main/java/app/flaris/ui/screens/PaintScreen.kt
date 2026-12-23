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
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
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
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.automirrored.rounded.Undo
import androidx.compose.material.icons.rounded.AutoFixHigh
import androidx.compose.material.icons.rounded.Brush
import androidx.compose.material.icons.rounded.DeleteOutline
import androidx.compose.material.icons.rounded.Gradient
import androidx.compose.material3.AssistChip
import androidx.compose.material3.FilledTonalButton
import androidx.compose.material3.FilledTonalIconButton
import androidx.compose.material3.FilterChip
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Slider
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateListOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.hapticfeedback.HapticFeedbackType
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.platform.LocalHapticFeedback
import androidx.compose.ui.unit.dp
import app.flaris.FlarisUiState
import app.flaris.i18n.LocalFlarisStrings
import app.flaris.ui.components.CustomColorPickerDialog
import app.flaris.ui.frosted.FrostedCard

@OptIn(ExperimentalLayoutApi::class)
@Composable
fun PaintScreen(
    state: FlarisUiState,
    onStroke: (index: Int, argb: UInt, isEraser: Boolean, mirror: Boolean, brushRadius: Int) -> Unit,
    onSetPaintMotion: (Int) -> Unit,
    onFillGradient: (UInt, UInt) -> Unit,
    onUndo: () -> Unit,
    onClear: () -> Unit,
    contentPadding: PaddingValues,
) {
    val str = LocalFlarisStrings.current
    val haptic = LocalHapticFeedback.current
    val swatches = remember {
        mutableStateListOf(
            0xFFFF4D79u,
            0xFFFFB84Du,
            0xFF38E8FFu,
            0xFF9D6BFFu,
            0xFF32E875u,
            0xFFFF3B30u,
            0xFF007AFFu,
            0xFFFFFFFFu,
        )
    }
    var activeColor by remember { mutableStateOf(0xFFFF4D79u) }
    var secondGradientColor by remember { mutableStateOf(0xFF38E8FFu) }
    var isEraser by remember { mutableStateOf(false) }
    var brushRadius by remember { mutableIntStateOf(1) }
    var showColorPicker by remember { mutableStateOf(false) }

    val motionOptions = remember(str.isRu) {
        if (str.isRu) {
            listOf(
                0 to "Статика",
                1 to "Поток",
                3 to "Мерцание",
                4 to "Дыхание",
                5 to "Строб",
                6 to "Звёзды +",
                7 to "Звёзды −",
                8 to "Накопление",
            )
        } else {
            listOf(
                0 to "Still",
                1 to "Flow",
                3 to "Flicker",
                4 to "Breathe",
                5 to "Strobe",
                6 to "Stars +",
                7 to "Stars −",
                8 to "Accumulate",
            )
        }
    }

    LazyColumn(
        modifier = Modifier.fillMaxSize(),
        contentPadding = contentPadding,
        verticalArrangement = Arrangement.spacedBy(14.dp),
    ) {
        item {
            Text(str.paintTitle, style = MaterialTheme.typography.headlineMedium)
            Text(
                str.paintSubtitle,
                style = MaterialTheme.typography.bodyMedium,
                color = MaterialTheme.colorScheme.onSurfaceVariant,
            )
        }

        // Redesigned LED Strip Preview + Spacious 6x5 Tactile Segment Grid
        item {
            FrostedCard(
                shape = RoundedCornerShape(26.dp),
                highlighted = true,
                modifier = Modifier.fillMaxWidth(),
            ) {
                Column(modifier = Modifier.padding(16.dp)) {
                    val pixels = state.paintPixels

                    // 1. Sleek continuous LED diffuser preview strip at top
                    Canvas(
                        modifier = Modifier
                            .fillMaxWidth()
                            .height(26.dp)
                            .clip(RoundedCornerShape(13.dp))
                            .background(Color(0xFF0C0C0E))
                    ) {
                        val count = pixels.size.coerceAtLeast(1)
                        val step = size.width / count.toFloat()
                        val cy = size.height / 2f
                        val r = (step * 0.42f).coerceIn(3f, size.height * 0.28f)
                        for (i in 0 until count) {
                            val argb = pixels[i]
                            val isOff = (argb and 0x00FFFFFFu) == 0u
                            val cx = step * i + step / 2f
                            if (isOff) {
                                drawCircle(color = Color(0xFF222226), radius = r * 0.7f, center = Offset(cx, cy))
                            } else {
                                val c = Color(argb.toInt())
                                drawCircle(color = c.copy(alpha = 0.28f), radius = r * 2.1f, center = Offset(cx, cy))
                                drawCircle(color = c, radius = r, center = Offset(cx, cy))
                                drawCircle(color = Color.White.copy(alpha = 0.45f), radius = r * 0.35f, center = Offset(cx, cy))
                            }
                        }
                    }

                    Spacer(Modifier.height(14.dp))

                    // 2. Spacious 6x5 interactive LED tile grid (super easy to tap or drag with a thumb!)
                    val cols = 6
                    val rows = ((pixels.size + cols - 1) / cols).coerceAtLeast(1)
                    var lastPaintedIdx by remember { mutableIntStateOf(-1) }

                    Canvas(
                        modifier = Modifier
                            .fillMaxWidth()
                            .height((rows * 48).dp)
                            .clip(RoundedCornerShape(20.dp))
                            .background(Color(0xFF0C0C0E))
                            .padding(8.dp)
                            .pointerInput(activeColor, isEraser, brushRadius, pixels.size) {
                                fun indexAt(pos: Offset): Int {
                                    val c = ((pos.x / size.width) * cols).toInt().coerceIn(0, cols - 1)
                                    val r = ((pos.y / size.height) * rows).toInt().coerceIn(0, rows - 1)
                                    return (r * cols + c).coerceIn(0, pixels.size - 1)
                                }
                                detectTapGestures { pos ->
                                    val idx = indexAt(pos)
                                    haptic.performHapticFeedback(HapticFeedbackType.TextHandleMove)
                                    onStroke(idx, activeColor, isEraser, false, brushRadius)
                                }
                            }
                            .pointerInput(activeColor, isEraser, brushRadius, pixels.size) {
                                fun indexAt(pos: Offset): Int {
                                    val c = ((pos.x / size.width) * cols).toInt().coerceIn(0, cols - 1)
                                    val r = ((pos.y / size.height) * rows).toInt().coerceIn(0, rows - 1)
                                    return (r * cols + c).coerceIn(0, pixels.size - 1)
                                }
                                detectDragGestures(
                                    onDragEnd = { lastPaintedIdx = -1 },
                                    onDragCancel = { lastPaintedIdx = -1 },
                                ) { change, _ ->
                                    change.consume()
                                    val idx = indexAt(change.position)
                                    if (idx != lastPaintedIdx) {
                                        lastPaintedIdx = idx
                                        onStroke(idx, activeColor, isEraser, false, brushRadius)
                                    }
                                }
                            }
                    ) {
                        val cellW = size.width / cols.toFloat()
                        val cellH = size.height / rows.toFloat()
                        val gap = 6.dp.toPx()
                        val corner = CornerRadius(11.dp.toPx(), 11.dp.toPx())

                        for (i in pixels.indices) {
                            val r = i / cols
                            val c = i % cols
                            val left = c * cellW + gap / 2f
                            val top = r * cellH + gap / 2f
                            val w = (cellW - gap).coerceAtLeast(4f)
                            val h = (cellH - gap).coerceAtLeast(4f)
                            val center = Offset(left + w / 2f, top + h / 2f)

                            val argb = pixels[i]
                            val isOff = (argb and 0x00FFFFFFu) == 0u

                            if (isOff) {
                                // Clean recessed dark socket for erased LEDs
                                drawRoundRect(
                                    color = Color(0xFF1A1A1E),
                                    topLeft = Offset(left, top),
                                    size = Size(w, h),
                                    cornerRadius = corner,
                                )
                                drawRoundRect(
                                    color = Color.White.copy(alpha = 0.08f),
                                    topLeft = Offset(left, top),
                                    size = Size(w, h),
                                    cornerRadius = corner,
                                    style = Stroke(width = 1.dp.toPx()),
                                )
                                drawCircle(
                                    color = Color.White.copy(alpha = 0.14f),
                                    radius = 2.5.dp.toPx(),
                                    center = center,
                                )
                            } else {
                                val col = Color(argb.toInt())
                                // Soft ambient glow
                                drawRoundRect(
                                    color = col.copy(alpha = 0.22f),
                                    topLeft = Offset(left - 1.5.dp.toPx(), top - 1.5.dp.toPx()),
                                    size = Size(w + 3.dp.toPx(), h + 3.dp.toPx()),
                                    cornerRadius = corner,
                                )
                                // Crisp lit tile
                                drawRoundRect(
                                    color = col,
                                    topLeft = Offset(left, top),
                                    size = Size(w, h),
                                    cornerRadius = corner,
                                )
                                // Specular LED center pip
                                drawCircle(
                                    color = Color.White.copy(alpha = 0.45f),
                                    radius = 3.dp.toPx(),
                                    center = center,
                                )
                            }
                        }
                    }

                    Spacer(Modifier.height(14.dp))

                    // Tools row
                    FlowRow(
                        horizontalArrangement = Arrangement.spacedBy(8.dp),
                        verticalArrangement = Arrangement.spacedBy(6.dp),
                    ) {
                        FilterChip(
                            selected = !isEraser,
                            onClick = { isEraser = false },
                            label = { Text(str.brush) },
                            leadingIcon = { Icon(Icons.Rounded.Brush, null, Modifier.size(16.dp)) },
                        )
                        FilterChip(
                            selected = isEraser,
                            onClick = { isEraser = true },
                            label = { Text(str.eraser) },
                            leadingIcon = { Icon(Icons.Rounded.AutoFixHigh, null, Modifier.size(16.dp)) },
                        )
                    }

                    Spacer(Modifier.height(10.dp))
                    Text("${str.brushSize}: $brushRadius", style = MaterialTheme.typography.labelLarge)
                    Slider(
                        value = brushRadius.toFloat(),
                        onValueChange = { brushRadius = it.toInt() },
                        valueRange = 1f..4f,
                        steps = 2,
                    )

                    Spacer(Modifier.height(6.dp))
                    Text(str.paintMotionTitle, style = MaterialTheme.typography.labelLarge)
                    Spacer(Modifier.height(6.dp))
                    LazyRow(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                        items(motionOptions) { (code, label) ->
                            FilterChip(
                                selected = state.paintMotion == code,
                                onClick = { onSetPaintMotion(code) },
                                label = { Text(label) },
                            )
                        }
                    }

                    Spacer(Modifier.height(12.dp))
                    Row(
                        modifier = Modifier.fillMaxWidth(),
                        horizontalArrangement = Arrangement.spacedBy(8.dp),
                        verticalAlignment = Alignment.CenterVertically,
                    ) {
                        FilledTonalButton(
                            onClick = { onFillGradient(activeColor, secondGradientColor) },
                            modifier = Modifier.weight(1f),
                        ) {
                            Icon(Icons.Rounded.Gradient, null, Modifier.size(18.dp))
                            Spacer(Modifier.size(6.dp))
                            Text(str.gradient)
                        }
                        FilledTonalIconButton(onClick = onUndo) {
                            Icon(Icons.AutoMirrored.Rounded.Undo, contentDescription = "Undo")
                        }
                        FilledTonalIconButton(onClick = onClear) {
                            Icon(Icons.Rounded.DeleteOutline, contentDescription = str.clear)
                        }
                    }
                }
            }
        }

        // Brush palette + Custom color picker
        item {
            FrostedCard(
                shape = RoundedCornerShape(24.dp),
                modifier = Modifier.fillMaxWidth(),
            ) {
                Column(modifier = Modifier.padding(16.dp)) {
                    Row(
                        modifier = Modifier.fillMaxWidth(),
                        horizontalArrangement = Arrangement.SpaceBetween,
                        verticalAlignment = Alignment.CenterVertically,
                    ) {
                        Text(str.brushPalette, style = MaterialTheme.typography.titleMedium)
                        AssistChip(
                            onClick = { showColorPicker = true },
                            label = { Text(str.addCustomColor) },
                        )
                    }
                    Spacer(Modifier.height(10.dp))
                    LazyRow(horizontalArrangement = Arrangement.spacedBy(10.dp)) {
                        items(swatches) { argb ->
                            val selected = !isEraser && activeColor == argb
                            Box(
                                modifier = Modifier
                                    .size(42.dp)
                                    .clip(CircleShape)
                                    .background(Color(argb.toInt()))
                                    .border(
                                        width = if (selected) 3.dp else 1.dp,
                                        color = if (selected) MaterialTheme.colorScheme.primary else Color.White.copy(alpha = 0.30f),
                                        shape = CircleShape,
                                    )
                                    .clickable {
                                        isEraser = false
                                        secondGradientColor = activeColor
                                        activeColor = argb
                                    }
                            )
                        }
                    }
                }
            }
        }
    }

    if (showColorPicker) {
        CustomColorPickerDialog(
            initialArgb = activeColor,
            onDismiss = { showColorPicker = false },
            onConfirm = { picked ->
                if (picked !in swatches) swatches.add(0, picked)
                secondGradientColor = activeColor
                activeColor = picked
                isEraser = false
                showColorPicker = false
            },
        )
    }
}
