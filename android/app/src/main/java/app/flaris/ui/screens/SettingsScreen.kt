package app.flaris.ui.screens

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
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
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.material3.AssistChip
import androidx.compose.material3.Button
import androidx.compose.material3.FilterChip
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Slider
import androidx.compose.material3.Surface
import androidx.compose.material3.Switch
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.hapticfeedback.HapticFeedbackType
import androidx.compose.ui.platform.LocalHapticFeedback
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.unit.dp
import app.flaris.FlarisUiState
import app.flaris.i18n.LocalFlarisStrings
import app.flaris.ui.frosted.FrostedCard
import uniffi.flaris_ffi.FfiSettings

private val IcTypeOptions = listOf(
    0 to "Common",
    1 to "RGBW",
    2 to "SM16703P",
    3 to "WS2812E",
    4 to "UC1903B",
    5 to "IC2811F",
    6 to "ASL14040",
    7 to "RGBW_TM1814",
)

private val ColorOrderOptions = listOf(
    "rgb" to "RGB",
    "rbg" to "RBG",
    "grb" to "GRB",
    "gbr" to "GBR",
    "brg" to "BRG",
    "bgr" to "BGR",
)

@OptIn(ExperimentalLayoutApi::class)
@Composable
fun SettingsScreen(
    state: FlarisUiState,
    onUpdateSettings: ((FfiSettings) -> FfiSettings) -> Unit,
    onApplyHardwareConfig: (icType: Int, colorOrder: String, ledsPerSegment: Int, segmentCount: Int) -> Unit,
    onResetDeviceProfile: (String) -> Unit,
    contentPadding: PaddingValues,
) {
    val str = LocalFlarisStrings.current
    val haptic = LocalHapticFeedback.current
    val settings = state.settings
    val activeDevice = remember(state.devices, state.activeDeviceId) {
        state.devices.find { it.id == state.activeDeviceId }
    }

    var icType by remember(state.activeDeviceId, settings.icType) { mutableIntStateOf(settings.icType.toInt()) }
    var colorOrder by remember(state.activeDeviceId, settings.colorOrder) { mutableStateOf(settings.colorOrder) }
    var ledsText by remember(state.activeDeviceId, settings.ledsPerSegment) { mutableStateOf(settings.ledsPerSegment.toString()) }
    var segmentsText by remember(state.activeDeviceId, settings.segmentCount) { mutableStateOf(settings.segmentCount.toString()) }

    val ledsNum = ledsText.toIntOrNull()?.coerceIn(1, 1024) ?: 30
    val segsNum = segmentsText.toIntOrNull()?.coerceIn(1, 32) ?: 1
    val totalLamps = ledsNum * segsNum

    val themeModeOptions = listOf(
        "system" to str.themeSystem,
        "light" to str.themeLight,
        "dark" to str.themeDark,
        "amoled" to str.themeAmoled,
    )

    val accentOptions = remember(str.isRu) {
        if (str.isRu) {
            listOf(
                Triple("system_dynamic", "Акцент системы", listOf(Color(0xFF6750A4), Color(0xFF38BDF8))),
                Triple("monochrome", "Монохром", listOf(Color(0xFFFFFFFF), Color(0xFF22242A))),
                Triple("flaris_coral", "Коралл Flaris", listOf(Color(0xFFFF4D79), Color(0xFFFFB84D))),
                Triple("aurora_cyan", "Аврора Циан", listOf(Color(0xFF38E8FF), Color(0xFF00F5A0))),
                Triple("electric_violet", "Фиолет", listOf(Color(0xFF9D6BFF), Color(0xFFFF4D79))),
                Triple("solar_amber", "Янтарь", listOf(Color(0xFFFFB84D), Color(0xFFFF5C7C))),
                Triple("emerald_mint", "Изумруд", listOf(Color(0xFF00E676), Color(0xFF00D9F5))),
                Triple("crimson_rose", "Рубин", listOf(Color(0xFFFF2E63), Color(0xFFFF9A8B))),
                Triple("ocean_cobalt", "Кобальт", listOf(Color(0xFF3B82F6), Color(0xFF38BDF8))),
                Triple("nordic_slate", "Графит", listOf(Color(0xFF94A3B8), Color(0xFF475569))),
            )
        } else {
            listOf(
                Triple("system_dynamic", "System Accent", listOf(Color(0xFF6750A4), Color(0xFF38BDF8))),
                Triple("monochrome", "Monochrome", listOf(Color(0xFFFFFFFF), Color(0xFF22242A))),
                Triple("flaris_coral", "Flaris Coral", listOf(Color(0xFFFF4D79), Color(0xFFFFB84D))),
                Triple("aurora_cyan", "Aurora Cyan", listOf(Color(0xFF38E8FF), Color(0xFF00F5A0))),
                Triple("electric_violet", "Violet", listOf(Color(0xFF9D6BFF), Color(0xFFFF4D79))),
                Triple("solar_amber", "Solar Amber", listOf(Color(0xFFFFB84D), Color(0xFFFF5C7C))),
                Triple("emerald_mint", "Emerald", listOf(Color(0xFF00E676), Color(0xFF00D9F5))),
                Triple("crimson_rose", "Crimson", listOf(Color(0xFFFF2E63), Color(0xFFFF9A8B))),
                Triple("ocean_cobalt", "Cobalt", listOf(Color(0xFF3B82F6), Color(0xFF38BDF8))),
                Triple("nordic_slate", "Slate", listOf(Color(0xFF94A3B8), Color(0xFF475569))),
            )
        }
    }

    LazyColumn(
        modifier = Modifier.fillMaxSize(),
        contentPadding = contentPadding,
        verticalArrangement = Arrangement.spacedBy(14.dp),
    ) {
        item {
            Text(str.settingsTitle, style = MaterialTheme.typography.headlineMedium)
            Text(
                str.settingsSubtitle,
                style = MaterialTheme.typography.bodyMedium,
                color = MaterialTheme.colorScheme.onSurfaceVariant,
            )
        }

        // Per-Device Profile & Capability-Driven Hardware Settings
        item {
            FrostedCard(
                shape = RoundedCornerShape(26.dp),
                modifier = Modifier.fillMaxWidth(),
            ) {
                Column(modifier = Modifier.padding(18.dp), verticalArrangement = Arrangement.spacedBy(12.dp)) {
                    Text(str.stripConfigTitle, style = MaterialTheme.typography.titleMedium)
                    Text(
                        text = if (activeDevice != null) {
                            String.format(str.stripConfigForDevice, "${activeDevice.name} · ${activeDevice.protocol}")
                        } else {
                            str.stripConfigNoDevice
                        },
                        style = MaterialTheme.typography.bodyMedium,
                        color = MaterialTheme.colorScheme.primary,
                    )

                    if (activeDevice != null) {
                        val capBadges = buildList {
                            if (activeDevice.supportsRgb) add("RGB")
                            if (activeDevice.supportsCct) add(if (str.isRu) "Белый CCT" else "White CCT")
                            if (activeDevice.supportsAddressable) add(if (str.isRu) "Пиксели / Кисть" else "Pixel Paint")
                            if (activeDevice.supportsFirmwareEffects) add(if (str.isRu) "${state.firmwareScenes.size} эфф. прошивки" else "${state.firmwareScenes.size} FW modes")
                            if (activeDevice.supportsSceneCustomPalette) add(if (str.isRu) "Своя палитра" else "Custom Palette")
                            if (activeDevice.supportsHardwareSchedule) add(if (str.isRu) "Таймер в чипе (${activeDevice.hardwareScheduleSlots})" else "Chip Timer (${activeDevice.hardwareScheduleSlots})")
                        }
                        Text(str.capabilitiesLabel, style = MaterialTheme.typography.labelLarge)
                        FlowRow(
                            horizontalArrangement = Arrangement.spacedBy(6.dp),
                            verticalArrangement = Arrangement.spacedBy(4.dp),
                        ) {
                            capBadges.forEach { badge ->
                                AssistChip(
                                    onClick = {},
                                    label = { Text(badge, style = MaterialTheme.typography.labelSmall, maxLines = 1, softWrap = false) },
                                )
                            }
                        }

                        if (activeDevice.supportsIcConfig) {
                            Text(str.icTypeLabel, style = MaterialTheme.typography.labelLarge)
                            FlowRow(
                                horizontalArrangement = Arrangement.spacedBy(8.dp),
                                verticalArrangement = Arrangement.spacedBy(6.dp),
                            ) {
                                IcTypeOptions.forEach { (code, label) ->
                                    val displayLabel = if (code == 0 && str.isRu) "Общий" else label
                                    FilterChip(
                                        selected = icType == code,
                                        onClick = { icType = code },
                                        label = { Text(displayLabel, maxLines = 1, softWrap = false) },
                                    )
                                }
                            }
                        }

                        if (activeDevice.supportsColorOrder) {
                            Text(str.colorOrderLabel, style = MaterialTheme.typography.labelLarge)
                            FlowRow(
                                horizontalArrangement = Arrangement.spacedBy(8.dp),
                                verticalArrangement = Arrangement.spacedBy(6.dp),
                            ) {
                                ColorOrderOptions.forEach { (id, label) ->
                                    FilterChip(
                                        selected = colorOrder == id,
                                        onClick = { colorOrder = id },
                                        label = { Text(label, maxLines = 1, softWrap = false) },
                                    )
                                }
                            }
                        }

                        if (activeDevice.supportsIcConfig) {
                            Row(
                                modifier = Modifier.fillMaxWidth(),
                                horizontalArrangement = Arrangement.spacedBy(10.dp),
                            ) {
                                OutlinedTextField(
                                    value = ledsText,
                                    onValueChange = { s -> ledsText = s.filter { it.isDigit() }.take(4) },
                                    label = { Text(str.ledsPerSegLabel) },
                                    keyboardOptions = KeyboardOptions(keyboardType = KeyboardType.Number),
                                    singleLine = true,
                                    modifier = Modifier.weight(1f),
                                )
                                OutlinedTextField(
                                    value = segmentsText,
                                    onValueChange = { s -> segmentsText = s.filter { it.isDigit() }.take(2) },
                                    label = { Text(str.segmentsLabel) },
                                    keyboardOptions = KeyboardOptions(keyboardType = KeyboardType.Number),
                                    singleLine = true,
                                    modifier = Modifier.weight(1f),
                                )
                            }
                            Text(
                                text = String.format(str.totalLampsFmt, totalLamps, ledsNum, segsNum),
                                style = MaterialTheme.typography.bodyMedium,
                                color = MaterialTheme.colorScheme.onSurfaceVariant,
                            )
                        }

                        if (activeDevice.supportsIcConfig || activeDevice.supportsColorOrder) {
                            Button(
                                onClick = {
                                    haptic.performHapticFeedback(HapticFeedbackType.LongPress)
                                    onApplyHardwareConfig(icType, colorOrder, ledsNum, segsNum)
                                },
                                modifier = Modifier.fillMaxWidth(),
                            ) {
                                Text(str.applyToStrip, maxLines = 1, softWrap = false)
                            }
                        }

                        OutlinedButton(
                            onClick = {
                                haptic.performHapticFeedback(HapticFeedbackType.LongPress)
                                onResetDeviceProfile(activeDevice.id)
                            },
                            modifier = Modifier.fillMaxWidth(),
                        ) {
                            Text(str.resetStripBtn, maxLines = 1, softWrap = false)
                        }
                    }
                }
            }
        }

        // Per-device Gamma curve
        item {
            FrostedCard(
                shape = RoundedCornerShape(26.dp),
                modifier = Modifier.fillMaxWidth(),
            ) {
                Column(modifier = Modifier.padding(18.dp)) {
                    Row(
                        modifier = Modifier.fillMaxWidth(),
                        horizontalArrangement = Arrangement.SpaceBetween,
                    ) {
                        Text(str.gammaTitle, style = MaterialTheme.typography.titleMedium)
                        Text(String.format("%.2f", settings.gamma), style = MaterialTheme.typography.titleMedium)
                    }
                    Spacer(Modifier.height(4.dp))
                    Text(
                        str.gammaSubtitle,
                        style = MaterialTheme.typography.bodyMedium,
                        color = MaterialTheme.colorScheme.onSurfaceVariant,
                    )
                    Slider(
                        value = settings.gamma,
                        onValueChange = { g -> onUpdateSettings { it.copy(gamma = g) } },
                        valueRange = 1.4f..2.8f,
                    )
                }
            }
        }

        // Language selector
        item {
            FrostedCard(
                shape = RoundedCornerShape(26.dp),
                modifier = Modifier.fillMaxWidth(),
            ) {
                Column(modifier = Modifier.padding(18.dp), verticalArrangement = Arrangement.spacedBy(10.dp)) {
                    Text(str.languageTitle, style = MaterialTheme.typography.titleMedium)
                    FlowRow(
                        horizontalArrangement = Arrangement.spacedBy(8.dp),
                        verticalArrangement = Arrangement.spacedBy(6.dp),
                    ) {
                        listOf(
                            "system" to str.langSystem,
                            "ru" to "Русский",
                            "en" to "English",
                        ).forEach { (code, label) ->
                            FilterChip(
                                selected = settings.language == code,
                                onClick = {
                                    haptic.performHapticFeedback(HapticFeedbackType.TextHandleMove)
                                    onUpdateSettings { it.copy(language = code) }
                                },
                                label = { Text(label, maxLines = 1, softWrap = false) },
                            )
                        }
                    }
                }
            }
        }

        // Theme Mode & Accent Palette
        item {
            FrostedCard(
                shape = RoundedCornerShape(26.dp),
                modifier = Modifier.fillMaxWidth(),
            ) {
                Column(modifier = Modifier.padding(18.dp), verticalArrangement = Arrangement.spacedBy(12.dp)) {
                    Text(str.themeModeTitle, style = MaterialTheme.typography.titleMedium)
                    FlowRow(
                        horizontalArrangement = Arrangement.spacedBy(8.dp),
                        verticalArrangement = Arrangement.spacedBy(6.dp),
                    ) {
                        themeModeOptions.forEach { (id, label) ->
                            FilterChip(
                                selected = settings.themeMode == id,
                                onClick = {
                                    haptic.performHapticFeedback(HapticFeedbackType.TextHandleMove)
                                    onUpdateSettings { it.copy(themeMode = id) }
                                },
                                label = { Text(label, maxLines = 1, softWrap = false) },
                            )
                        }
                    }

                    Text(str.accentTitle, style = MaterialTheme.typography.titleMedium)
                    FlowRow(
                        horizontalArrangement = Arrangement.spacedBy(8.dp),
                        verticalArrangement = Arrangement.spacedBy(8.dp),
                    ) {
                        accentOptions.forEach { (id, label, colors) ->
                            val selected = settings.accentPalette == id && !settings.syncAccentWithStrip
                            Surface(
                                shape = RoundedCornerShape(18.dp),
                                color = if (selected) MaterialTheme.colorScheme.primaryContainer else MaterialTheme.colorScheme.surfaceContainerHigh,
                                contentColor = if (selected) MaterialTheme.colorScheme.onPrimaryContainer else MaterialTheme.colorScheme.onSurface,
                                modifier = Modifier
                                    .then(
                                        if (selected) Modifier.border(2.dp, MaterialTheme.colorScheme.primary, RoundedCornerShape(18.dp))
                                        else Modifier
                                    )
                                    .clip(RoundedCornerShape(18.dp))
                                    .clickable {
                                        haptic.performHapticFeedback(HapticFeedbackType.TextHandleMove)
                                        onUpdateSettings {
                                            it.copy(accentPalette = id, syncAccentWithStrip = false)
                                        }
                                    }
                            ) {
                                Row(
                                    modifier = Modifier.padding(horizontal = 12.dp, vertical = 9.dp),
                                    verticalAlignment = Alignment.CenterVertically,
                                    horizontalArrangement = Arrangement.spacedBy(8.dp),
                                ) {
                                    Box(
                                        modifier = Modifier
                                            .size(18.dp)
                                            .clip(CircleShape)
                                            .background(Brush.linearGradient(colors))
                                            .border(1.dp, Color.White.copy(alpha = 0.25f), CircleShape)
                                    )
                                    Text(label, style = MaterialTheme.typography.labelLarge, maxLines = 1, softWrap = false)
                                }
                            }
                        }
                    }
                }
            }
        }

        // Frosted Glass & Accent Sync
        item {
            FrostedCard(
                shape = RoundedCornerShape(26.dp),
                modifier = Modifier.fillMaxWidth(),
            ) {
                Column(modifier = Modifier.padding(18.dp), verticalArrangement = Arrangement.spacedBy(14.dp)) {
                    SettingToggleRow(
                        title = str.frostedTitle,
                        subtitle = str.frostedSubtitle,
                        checked = settings.frostedGlassEnabled,
                        onCheckedChange = { enabled ->
                            haptic.performHapticFeedback(HapticFeedbackType.LongPress)
                            onUpdateSettings { it.copy(frostedGlassEnabled = enabled) }
                        }
                    )
                    SettingToggleRow(
                        title = str.syncAccentTitle,
                        subtitle = str.syncAccentSubtitle,
                        checked = settings.syncAccentWithStrip,
                        onCheckedChange = { enabled ->
                            onUpdateSettings { it.copy(syncAccentWithStrip = enabled) }
                        }
                    )
                }
            }
        }
    }
}

@Composable
private fun SettingToggleRow(
    title: String,
    subtitle: String,
    checked: Boolean,
    onCheckedChange: (Boolean) -> Unit,
) {
    Row(
        modifier = Modifier.fillMaxWidth(),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.SpaceBetween,
    ) {
        Column(modifier = Modifier.weight(1f).padding(end = 12.dp)) {
            Text(title, style = MaterialTheme.typography.titleMedium)
            Text(
                subtitle,
                style = MaterialTheme.typography.bodyMedium,
                color = MaterialTheme.colorScheme.onSurfaceVariant,
            )
        }
        Switch(checked = checked, onCheckedChange = onCheckedChange)
    }
}
