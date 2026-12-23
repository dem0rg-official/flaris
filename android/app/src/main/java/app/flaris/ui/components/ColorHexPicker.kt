package app.flaris.ui.components

import android.graphics.Color as AndroidColor
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.KeyboardActions
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.Check
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.Button
import androidx.compose.material3.FilledTonalIconButton
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Slider
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.luminance
import androidx.compose.ui.platform.LocalFocusManager
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.text.input.KeyboardCapitalization
import androidx.compose.ui.unit.dp
import app.flaris.i18n.LocalFlarisStrings

fun UInt.toHexRgb(): String {
    val rgb = this and 0x00FFFFFFu
    return String.format("#%06X", rgb.toInt())
}

fun parseHexColor(raw: String): UInt? {
    val cleaned = raw.trim().removePrefix("#")
    return when (cleaned.length) {
        6 -> cleaned.toUIntOrNull(16)?.let { 0xFF000000u or it }
        3 -> {
            val r = cleaned[0].digitToIntOrNull(16) ?: return null
            val g = cleaned[1].digitToIntOrNull(16) ?: return null
            val b = cleaned[2].digitToIntOrNull(16) ?: return null
            val rgb = ((r * 17) shl 16) or ((g * 17) shl 8) or (b * 17)
            0xFF000000u or rgb.toUInt()
        }
        else -> null
    }
}

fun argbToHsv(argb: UInt): FloatArray {
    val hsv = FloatArray(3)
    AndroidColor.colorToHSV(argb.toInt(), hsv)
    return hsv
}

@Composable
fun HexColorInputRow(
    currentArgb: UInt,
    onApplyColor: (UInt) -> Unit,
    modifier: Modifier = Modifier,
) {
    val focusManager = LocalFocusManager.current
    var hexText by remember { mutableStateOf(currentArgb.toHexRgb()) }
    var isEditing by remember { mutableStateOf(false) }

    LaunchedEffect(currentArgb) {
        if (!isEditing) {
            hexText = currentArgb.toHexRgb()
        }
    }

    val parsed = parseHexColor(hexText)
    val isValid = parsed != null

    Row(
        modifier = modifier.fillMaxWidth(),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(10.dp),
    ) {
        Box(
            modifier = Modifier
                .size(38.dp)
                .clip(CircleShape)
                .background(Color((parsed ?: currentArgb).toInt()))
                .border(1.5.dp, MaterialTheme.colorScheme.onSurface.copy(alpha = 0.25f), CircleShape)
        )
        OutlinedTextField(
            value = hexText,
            onValueChange = { raw ->
                val filtered = raw.uppercase().filter { it == '#' || it in '0'..'9' || it in 'A'..'F' }.take(7)
                hexText = filtered
                isEditing = true
                val candidate = parseHexColor(filtered)
                if (candidate != null && filtered.removePrefix("#").length == 6) {
                    onApplyColor(candidate)
                }
            },
            label = { Text("HEX") },
            placeholder = { Text("#FF4D79") },
            singleLine = true,
            isError = hexText.isNotBlank() && !isValid,
            textStyle = MaterialTheme.typography.bodyLarge.copy(fontFamily = FontFamily.Monospace),
            keyboardOptions = KeyboardOptions(
                capitalization = KeyboardCapitalization.Characters,
                imeAction = ImeAction.Done,
            ),
            keyboardActions = KeyboardActions(
                onDone = {
                    parsed?.let {
                        onApplyColor(it)
                        hexText = it.toHexRgb()
                    }
                    isEditing = false
                    focusManager.clearFocus()
                }
            ),
            modifier = Modifier.weight(1f),
        )
        FilledTonalIconButton(
            onClick = {
                parsed?.let {
                    onApplyColor(it)
                    hexText = it.toHexRgb()
                }
                isEditing = false
                focusManager.clearFocus()
            },
            enabled = isValid,
        ) {
            Icon(Icons.Rounded.Check, contentDescription = "Apply HEX")
        }
    }
}

@Composable
fun CustomColorPickerDialog(
    initialArgb: UInt = 0xFF38E8FFu,
    onDismiss: () -> Unit,
    onConfirm: (UInt) -> Unit,
) {
    val str = LocalFlarisStrings.current
    val initialHsv = remember(initialArgb) { argbToHsv(initialArgb) }
    var hue by remember { mutableFloatStateOf(initialHsv[0]) }
    var sat by remember { mutableFloatStateOf(initialHsv[1]) }
    var value by remember { mutableFloatStateOf(initialHsv[2].coerceAtLeast(0.2f)) }
    var hexText by remember { mutableStateOf(initialArgb.toHexRgb()) }

    val previewArgb = AndroidColor.HSVToColor(floatArrayOf(hue, sat, value)).toUInt()
    val parsedHex = parseHexColor(hexText)
    val effectiveArgb = parsedHex ?: previewArgb
    val previewColor = Color(effectiveArgb.toInt())
    val badgeTextColor = if (previewColor.luminance() > 0.55f) Color.Black else Color.White

    AlertDialog(
        onDismissRequest = onDismiss,
        title = { Text(str.addColorDialogTitle) },
        text = {
            Column(verticalArrangement = Arrangement.spacedBy(10.dp)) {
                Box(
                    modifier = Modifier
                        .fillMaxWidth()
                        .height(50.dp)
                        .clip(RoundedCornerShape(14.dp))
                        .background(previewColor)
                        .border(1.dp, MaterialTheme.colorScheme.onSurface.copy(alpha = 0.16f), RoundedCornerShape(14.dp)),
                    contentAlignment = Alignment.Center,
                ) {
                    Text(
                        text = effectiveArgb.toHexRgb(),
                        style = MaterialTheme.typography.titleMedium.copy(fontFamily = FontFamily.Monospace),
                        color = badgeTextColor,
                    )
                }

                OutlinedTextField(
                    value = hexText,
                    onValueChange = { raw ->
                        val filtered = raw.uppercase().filter { it == '#' || it in '0'..'9' || it in 'A'..'F' }.take(7)
                        hexText = filtered
                        val parsed = parseHexColor(filtered)
                        if (parsed != null && filtered.removePrefix("#").length == 6) {
                            val hsv = argbToHsv(parsed)
                            hue = hsv[0]
                            sat = hsv[1]
                            value = hsv[2]
                        }
                    },
                    label = { Text("HEX") },
                    placeholder = { Text("#38E8FF") },
                    singleLine = true,
                    isError = hexText.isNotBlank() && parsedHex == null,
                    textStyle = MaterialTheme.typography.bodyLarge.copy(fontFamily = FontFamily.Monospace),
                    keyboardOptions = KeyboardOptions(
                        capitalization = KeyboardCapitalization.Characters,
                        imeAction = ImeAction.Done,
                    ),
                    modifier = Modifier.fillMaxWidth(),
                )

                Text("${str.hueLabel}: ${hue.toInt()}°", style = MaterialTheme.typography.labelLarge)
                Slider(
                    value = hue,
                    onValueChange = {
                        hue = it
                        hexText = AndroidColor.HSVToColor(floatArrayOf(hue, sat, value)).toUInt().toHexRgb()
                    },
                    valueRange = 0f..360f,
                )

                Text("${str.satLabel}: ${(sat * 100).toInt()}%", style = MaterialTheme.typography.labelLarge)
                Slider(
                    value = sat,
                    onValueChange = {
                        sat = it
                        hexText = AndroidColor.HSVToColor(floatArrayOf(hue, sat, value)).toUInt().toHexRgb()
                    },
                    valueRange = 0f..1f,
                )

                Text("${str.brightness}: ${(value * 100).toInt()}%", style = MaterialTheme.typography.labelLarge)
                Slider(
                    value = value,
                    onValueChange = {
                        value = it
                        hexText = AndroidColor.HSVToColor(floatArrayOf(hue, sat, value)).toUInt().toHexRgb()
                    },
                    valueRange = 0.05f..1f,
                )
            }
        },
        confirmButton = {
            Button(
                onClick = { onConfirm(effectiveArgb) },
                enabled = hexText.isBlank() || parsedHex != null,
            ) { Text(str.add) }
        },
        dismissButton = {
            TextButton(onClick = onDismiss) { Text(str.cancel) }
        },
    )
}
