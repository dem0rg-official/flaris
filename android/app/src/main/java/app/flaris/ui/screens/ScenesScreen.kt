package app.flaris.ui.screens

import android.graphics.Color as AndroidColor
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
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
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.LazyRow
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.Add
import androidx.compose.material.icons.rounded.Close
import androidx.compose.material.icons.rounded.ContentCopy
import androidx.compose.material.icons.rounded.DeleteOutline
import androidx.compose.material.icons.rounded.Palette
import androidx.compose.material.icons.rounded.PlayArrow
import androidx.compose.material.icons.rounded.Refresh
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.AssistChip
import androidx.compose.material3.Button
import androidx.compose.material3.FilledTonalButton
import androidx.compose.material3.FilterChip
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Slider
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.State
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.mutableStateListOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import app.flaris.FlarisUiState
import app.flaris.i18n.LocalFlarisStrings
import app.flaris.i18n.localizedSceneName
import app.flaris.ui.components.CustomColorPickerDialog
import app.flaris.ui.components.LiveStripVisualizer
import app.flaris.ui.frosted.FrostedCard

private val QuickColorSwatches = listOf(
    0xFFFF1744u,
    0xFFFF4D79u,
    0xFFFF9100u,
    0xFFFFD600u,
    0xFF00E676u,
    0xFF00E5FFu,
    0xFF2979FFu,
    0xFF9D6BFFu,
    0xFFFF00CCu,
    0xFFFFFFFFu,
)

@Composable
fun ScenesScreen(
    state: FlarisUiState,
    livePixels: State<List<UInt>>,
    onPlayFirmwareScene: (String, Int, Int) -> Unit,
    onSetCustomPalette: (List<UInt>) -> Unit,
    onBrightnessChange: (Int) -> Unit,
    onSaveCustomScene: (String, String, Float, String, List<UInt>) -> Unit,
    onDuplicateScene: (String) -> Unit,
    onDeleteCustomScene: (String) -> Unit,
    onPlayCustomScene: (String) -> Unit,
    contentPadding: PaddingValues,
) {
    val str = LocalFlarisStrings.current
    var selectedCategory by remember { mutableStateOf("all") }
    var showBuilder by remember { mutableStateOf(false) }
    var showAddColorDialog by remember { mutableStateOf(false) }

    val categories = listOf(
        "all" to str.catAll,
        "life" to str.catLife,
        "nature" to str.catNature,
        "festival" to str.catFestival,
        "atmosphere" to str.catAtmosphere,
    )
    val directions = listOf(
        1 to str.dirRight,
        2 to str.dirLeft,
        3 to str.dirOut,
        4 to str.dirIn,
    )

    val filteredScenes = remember(state.firmwareScenes, selectedCategory) {
        if (selectedCategory == "all") state.firmwareScenes
        else state.firmwareScenes.filter { it.category == selectedCategory }
    }

    LazyColumn(
        modifier = Modifier.fillMaxSize(),
        contentPadding = contentPadding,
        verticalArrangement = Arrangement.spacedBy(14.dp),
    ) {
        item {
            Row(
                modifier = Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.SpaceBetween,
                verticalAlignment = Alignment.CenterVertically,
            ) {
                Column(modifier = Modifier.weight(1f).padding(end = 10.dp)) {
                    Text(str.scenesTitle, style = MaterialTheme.typography.headlineMedium, maxLines = 1, overflow = TextOverflow.Ellipsis)
                    Text(
                        str.scenesSubtitle,
                        style = MaterialTheme.typography.bodyMedium,
                        color = MaterialTheme.colorScheme.onSurfaceVariant,
                    )
                }
                FilledTonalButton(onClick = { showBuilder = true }) {
                    Icon(Icons.Rounded.Add, null, Modifier.size(18.dp))
                    Spacer(Modifier.width(4.dp))
                    Text(str.customSceneBtn, maxLines = 1)
                }
            }
        }

        // Controls card
        item {
            FrostedCard(
                shape = RoundedCornerShape(26.dp),
                highlighted = true,
                modifier = Modifier.fillMaxWidth(),
            ) {
                Column(modifier = Modifier.padding(16.dp)) {
                    LiveStripVisualizer(pixelsState = livePixels, height = 42.dp)
                    Spacer(Modifier.height(12.dp))

                    Row(
                        modifier = Modifier.fillMaxWidth(),
                        horizontalArrangement = Arrangement.SpaceBetween,
                        verticalAlignment = Alignment.CenterVertically,
                    ) {
                        Row(
                            verticalAlignment = Alignment.CenterVertically,
                            horizontalArrangement = Arrangement.spacedBy(6.dp),
                        ) {
                            Icon(Icons.Rounded.Palette, null, Modifier.size(18.dp), tint = MaterialTheme.colorScheme.primary)
                            Text(
                                text = if (state.customEffectPalette.isEmpty()) {
                                    str.sceneColorsDefault
                                } else {
                                    "${str.customPaletteLabel} (${state.customEffectPalette.size})"
                                },
                                style = MaterialTheme.typography.labelLarge,
                            )
                        }
                        if (state.customEffectPalette.isNotEmpty()) {
                            TextButton(onClick = { onSetCustomPalette(emptyList()) }) {
                                Icon(Icons.Rounded.Refresh, null, Modifier.size(16.dp))
                                Spacer(Modifier.width(4.dp))
                                Text(str.reset)
                            }
                        }
                    }

                    LazyRow(
                        horizontalArrangement = Arrangement.spacedBy(8.dp),
                        verticalAlignment = Alignment.CenterVertically,
                    ) {
                        items(state.customEffectPalette) { argb ->
                            Box(
                                modifier = Modifier
                                    .size(32.dp)
                                    .clip(CircleShape)
                                    .background(Color(argb.toInt()))
                                    .border(2.dp, MaterialTheme.colorScheme.onSurface.copy(alpha = 0.7f), CircleShape)
                                    .clickable {
                                        onSetCustomPalette(state.customEffectPalette.filterNot { it == argb })
                                    },
                                contentAlignment = Alignment.Center,
                            ) {
                                Icon(Icons.Rounded.Close, str.delete, tint = Color.Black.copy(alpha = 0.65f), modifier = Modifier.size(14.dp))
                            }
                        }
                        item {
                            AssistChip(
                                onClick = { showAddColorDialog = true },
                                label = { Text(str.addCustomColor) },
                            )
                        }
                    }

                    Spacer(Modifier.height(8.dp))
                    LazyRow(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                        items(QuickColorSwatches) { argb ->
                            val inPalette = argb in state.customEffectPalette
                            Box(
                                modifier = Modifier
                                    .size(28.dp)
                                    .clip(CircleShape)
                                    .background(Color(argb.toInt()))
                                    .border(
                                        width = if (inPalette) 2.5.dp else 1.dp,
                                        color = if (inPalette) MaterialTheme.colorScheme.primary else Color.White.copy(alpha = 0.25f),
                                        shape = CircleShape,
                                    )
                                    .clickable {
                                        val next = if (inPalette) {
                                            state.customEffectPalette - argb
                                        } else {
                                            (state.customEffectPalette + argb).takeLast(6)
                                        }
                                        onSetCustomPalette(next)
                                    }
                            )
                        }
                    }

                    Spacer(Modifier.height(12.dp))
                    Row(
                        modifier = Modifier.fillMaxWidth(),
                        horizontalArrangement = Arrangement.SpaceBetween,
                    ) {
                        Text(str.speed, style = MaterialTheme.typography.labelLarge)
                        Text("${state.sceneSpeedPct}%", style = MaterialTheme.typography.labelLarge)
                    }
                    Slider(
                        value = state.sceneSpeedPct.toFloat(),
                        onValueChange = { s ->
                            onPlayFirmwareScene(state.activeSceneKey, s.toInt(), state.sceneDirection)
                        },
                        valueRange = 1f..100f,
                    )
                    Row(
                        modifier = Modifier.fillMaxWidth(),
                        horizontalArrangement = Arrangement.SpaceBetween,
                    ) {
                        Text(str.brightness, style = MaterialTheme.typography.labelLarge)
                        Text("${(state.brightness * 100) / 255}%", style = MaterialTheme.typography.labelLarge)
                    }
                    Slider(
                        value = state.brightness.toFloat(),
                        onValueChange = { b ->
                            onBrightnessChange(b.toInt())
                            onPlayFirmwareScene(state.activeSceneKey, state.sceneSpeedPct, state.sceneDirection)
                        },
                        valueRange = 10f..255f,
                    )
                    LazyRow(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                        items(directions) { (dirCode, label) ->
                            FilterChip(
                                selected = state.sceneDirection == dirCode,
                                onClick = { onPlayFirmwareScene(state.activeSceneKey, state.sceneSpeedPct, dirCode) },
                                label = { Text(label) },
                            )
                        }
                    }
                }
            }
        }

        // User's Custom Scenes with Duplicate & Delete
        if (state.customScenes.isNotEmpty()) {
            item {
                Text(str.myScenes, style = MaterialTheme.typography.titleMedium)
                Spacer(Modifier.height(8.dp))
                LazyRow(horizontalArrangement = Arrangement.spacedBy(10.dp)) {
                    items(state.customScenes, key = { it.id }) { scene ->
                        val gradientColors = scene.colorsArgb.map { Color(it.toInt()) }.ifEmpty {
                            listOf(Color(0xFFFF4D79), Color(0xFF38E8FF))
                        }
                        val active = state.activeSceneKey == scene.id
                        FrostedCard(
                            shape = RoundedCornerShape(20.dp),
                            highlighted = active,
                            modifier = Modifier
                                .width(196.dp)
                                .then(
                                    if (active) Modifier.border(2.dp, MaterialTheme.colorScheme.primary, RoundedCornerShape(20.dp))
                                    else Modifier
                                )
                                .clip(RoundedCornerShape(20.dp))
                                .clickable { onPlayCustomScene(scene.id) }
                        ) {
                            Column(modifier = Modifier.padding(12.dp)) {
                                Box(
                                    modifier = Modifier
                                        .fillMaxWidth()
                                        .height(9.dp)
                                        .clip(RoundedCornerShape(5.dp))
                                        .background(Brush.horizontalGradient(gradientColors))
                                )
                                Spacer(Modifier.height(8.dp))
                                Row(
                                    modifier = Modifier.fillMaxWidth(),
                                    horizontalArrangement = Arrangement.SpaceBetween,
                                    verticalAlignment = Alignment.CenterVertically,
                                ) {
                                    Text(
                                        text = scene.name,
                                        style = MaterialTheme.typography.titleMedium,
                                        maxLines = 1,
                                        overflow = TextOverflow.Ellipsis,
                                        modifier = Modifier.weight(1f),
                                    )
                                    IconButton(
                                        onClick = { onDuplicateScene(scene.id) },
                                        modifier = Modifier.size(30.dp),
                                    ) {
                                        Icon(Icons.Rounded.ContentCopy, "Copy", Modifier.size(16.dp))
                                    }
                                    IconButton(
                                        onClick = { onDeleteCustomScene(scene.id) },
                                        modifier = Modifier.size(30.dp),
                                    ) {
                                        Icon(
                                            Icons.Rounded.DeleteOutline,
                                            contentDescription = str.delete,
                                            tint = MaterialTheme.colorScheme.error,
                                            modifier = Modifier.size(18.dp),
                                        )
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }

        // Category tabs
        item {
            LazyRow(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                items(categories) { (catId, label) ->
                    FilterChip(
                        selected = selectedCategory == catId,
                        onClick = { selectedCategory = catId },
                        label = { Text(label) },
                    )
                }
            }
        }

        items(filteredScenes, key = { it.key }) { scene ->
            val isActive = state.activeSceneKey == scene.key
            val previewColors = if (state.customEffectPalette.size >= 2) {
                state.customEffectPalette.map { Color(it.toInt()) }
            } else if (state.customEffectPalette.size == 1) {
                val c = Color(state.customEffectPalette.first().toInt())
                listOf(c, c.copy(alpha = 0.45f))
            } else {
                scene.previewArgb.map { Color(it.toInt()) }.ifEmpty {
                    listOf(Color(0xFFFF4D79), Color(0xFF38E8FF))
                }
            }

            FrostedCard(
                shape = RoundedCornerShape(20.dp),
                highlighted = isActive,
                modifier = Modifier
                    .fillMaxWidth()
                    .then(
                        if (isActive) Modifier.border(2.dp, MaterialTheme.colorScheme.primary, RoundedCornerShape(20.dp))
                        else Modifier
                    )
                    .clip(RoundedCornerShape(20.dp))
                    .clickable {
                        onPlayFirmwareScene(scene.key, scene.defaultSpeed.toInt(), state.sceneDirection)
                    }
            ) {
                Row(
                    modifier = Modifier.padding(14.dp),
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.spacedBy(14.dp),
                ) {
                    Box(
                        modifier = Modifier
                            .size(44.dp)
                            .clip(RoundedCornerShape(14.dp))
                            .background(Brush.linearGradient(previewColors)),
                        contentAlignment = Alignment.Center,
                    ) {
                        if (isActive) {
                            Icon(Icons.Rounded.PlayArrow, null, tint = Color.White)
                        }
                    }
                    Column(modifier = Modifier.weight(1f)) {
                        Text(
                            text = str.localizedSceneName(scene.key, scene.name),
                            style = MaterialTheme.typography.titleMedium,
                            maxLines = 1,
                            overflow = TextOverflow.Ellipsis,
                        )
                        Text(
                            text = "#${scene.id} · ${str.firmwareAnimSub}",
                            style = MaterialTheme.typography.labelSmall,
                            color = MaterialTheme.colorScheme.onSurfaceVariant,
                        )
                    }
                }
            }
        }
    }

    if (showAddColorDialog) {
        CustomColorPickerDialog(
            initialArgb = state.customEffectPalette.lastOrNull() ?: 0xFF38E8FFu,
            onDismiss = { showAddColorDialog = false },
            onConfirm = { picked ->
                val next = (state.customEffectPalette + picked).takeLast(6)
                onSetCustomPalette(next)
                showAddColorDialog = false
            },
        )
    }

    if (showBuilder) {
        var sceneName by remember { mutableStateOf(if (str.isRu) "Моя сцена" else "My Scene") }
        var speed by remember { mutableFloatStateOf(1.2f) }
        val chosenColors = remember { mutableStateListOf(0xFFFF4D79u, 0xFFFFB84Du, 0xFF38E8FFu) }
        var showBuilderHexPicker by remember { mutableStateOf(false) }

        AlertDialog(
            onDismissRequest = { showBuilder = false },
            title = { Text(str.sceneBuilderTitle) },
            text = {
                Column(verticalArrangement = Arrangement.spacedBy(12.dp)) {
                    OutlinedTextField(
                        value = sceneName,
                        onValueChange = { sceneName = it },
                        singleLine = true,
                        label = { Text(str.sceneNameLabel) },
                    )
                    Row(
                        modifier = Modifier.fillMaxWidth(),
                        horizontalArrangement = Arrangement.SpaceBetween,
                        verticalAlignment = Alignment.CenterVertically,
                    ) {
                        Text(str.sceneColorsLabel, style = MaterialTheme.typography.labelLarge)
                        AssistChip(
                            onClick = { showBuilderHexPicker = true },
                            label = { Text(str.addCustomColor) },
                        )
                    }
                    LazyRow(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                        items((QuickColorSwatches + chosenColors).distinct()) { argb ->
                            val picked = argb in chosenColors
                            Box(
                                modifier = Modifier
                                    .size(32.dp)
                                    .clip(CircleShape)
                                    .background(Color(argb.toInt()))
                                    .border(
                                        width = if (picked) 2.5.dp else 0.dp,
                                        color = Color.White,
                                        shape = CircleShape,
                                    )
                                    .clickable {
                                        if (picked && chosenColors.size > 2) chosenColors.remove(argb)
                                        else if (!picked) chosenColors.add(argb)
                                    }
                            )
                        }
                    }
                    Text("${str.speed}: ${(speed * 50).toInt()}%", style = MaterialTheme.typography.labelLarge)
                    Slider(value = speed, onValueChange = { speed = it }, valueRange = 0.2f..2.0f)
                }
            },
            confirmButton = {
                Button(onClick = {
                    onSaveCustomScene(sceneName, "vibrant", speed, "forward", chosenColors.toList())
                    showBuilder = false
                }) { Text(str.save) }
            },
            dismissButton = {
                TextButton(onClick = { showBuilder = false }) { Text(str.cancel) }
            }
        )

        if (showBuilderHexPicker) {
            CustomColorPickerDialog(
                initialArgb = chosenColors.lastOrNull() ?: 0xFFFF4D79u,
                onDismiss = { showBuilderHexPicker = false },
                onConfirm = { picked ->
                    if (picked !in chosenColors) chosenColors.add(picked)
                    showBuilderHexPicker = false
                },
            )
        }
    }
}
