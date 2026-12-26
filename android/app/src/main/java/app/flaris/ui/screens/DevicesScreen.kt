package app.flaris.ui.screens

import androidx.compose.animation.core.animateDpAsState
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
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.automirrored.rounded.BluetoothSearching
import androidx.compose.material.icons.rounded.Bluetooth
import androidx.compose.material.icons.rounded.BluetoothConnected
import androidx.compose.material.icons.rounded.Edit
import androidx.compose.material.icons.rounded.PowerSettingsNew
import androidx.compose.material.icons.rounded.WarningAmber
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.AssistChip
import androidx.compose.material3.Button
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.FilledTonalButton
import androidx.compose.material3.FilledTonalIconButton
import androidx.compose.material3.FilterChip
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Surface
import androidx.compose.material3.Switch
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.State
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.hapticfeedback.HapticFeedbackType
import androidx.compose.ui.platform.LocalHapticFeedback
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import app.flaris.FlarisUiState
import app.flaris.i18n.LocalFlarisStrings
import app.flaris.theme.FlarisMotion
import app.flaris.ui.components.LiveStripVisualizer
import app.flaris.ui.frosted.FrostedCard
import uniffi.flaris_ffi.FfiDevice

@Composable
fun DevicesScreen(
    state: FlarisUiState,
    livePixels: State<List<UInt>>,
    onRequestScan: () -> Unit,
    onStopScan: () -> Unit,
    onSelectDevice: (String) -> Unit,
    onToggleConnect: (FfiDevice) -> Unit,
    onTogglePower: (String, Boolean) -> Unit,
    onRenameDevice: (String, String) -> Unit,
    contentPadding: PaddingValues,
) {
    val str = LocalFlarisStrings.current
    val haptic = LocalHapticFeedback.current
    var renamingDevice by remember { mutableStateOf<FfiDevice?>(null) }
    var showAllBle by remember { mutableStateOf(false) }

    val visibleDevices = remember(state.devices, showAllBle) {
        if (showAllBle) state.devices
        else state.devices.filter { it.protocol != "BLE" }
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
                    Text(
                        text = "Flaris",
                        style = MaterialTheme.typography.displaySmall,
                        color = MaterialTheme.colorScheme.onBackground,
                        maxLines = 1,
                    )
                    Text(
                        text = str.devicesSubtitle,
                        style = MaterialTheme.typography.bodyMedium,
                        color = MaterialTheme.colorScheme.onSurfaceVariant,
                    )
                }
                FilledTonalButton(
                    onClick = {
                        haptic.performHapticFeedback(HapticFeedbackType.LongPress)
                        if (state.isScanning) onStopScan() else onRequestScan()
                    },
                    shape = RoundedCornerShape(20.dp),
                ) {
                    if (state.isScanning) {
                        CircularProgressIndicator(modifier = Modifier.size(16.dp), strokeWidth = 2.dp)
                        Spacer(Modifier.width(8.dp))
                        Text(str.stop, maxLines = 1, softWrap = false)
                    } else {
                        Icon(Icons.AutoMirrored.Rounded.BluetoothSearching, null, Modifier.size(18.dp))
                        Spacer(Modifier.width(6.dp))
                        Text(str.scan, maxLines = 1, softWrap = false)
                    }
                }
            }
        }

        if (!state.hasBlePermissions || !state.isBluetoothEnabled || state.bleError != null) {
            item {
                Surface(
                    shape = RoundedCornerShape(22.dp),
                    color = MaterialTheme.colorScheme.errorContainer,
                    modifier = Modifier.fillMaxWidth(),
                ) {
                    Row(
                        modifier = Modifier.padding(14.dp),
                        verticalAlignment = Alignment.CenterVertically,
                        horizontalArrangement = Arrangement.spacedBy(12.dp),
                    ) {
                        Icon(Icons.Rounded.WarningAmber, null, tint = MaterialTheme.colorScheme.onErrorContainer)
                        Column(modifier = Modifier.weight(1f)) {
                            Text(
                                text = when {
                                    !state.hasBlePermissions -> str.noBtPermission
                                    !state.isBluetoothEnabled -> str.btOff
                                    else -> state.bleError ?: str.bleErrorTitle
                                },
                                style = MaterialTheme.typography.titleMedium,
                                color = MaterialTheme.colorScheme.onErrorContainer,
                            )
                            Text(
                                text = when {
                                    !state.hasBlePermissions -> str.grantPermissionHint
                                    !state.isBluetoothEnabled -> str.enableBtHint
                                    else -> str.checkStripHint
                                },
                                style = MaterialTheme.typography.bodyMedium,
                                color = MaterialTheme.colorScheme.onErrorContainer.copy(alpha = 0.85f),
                            )
                        }
                        if (!state.hasBlePermissions) {
                            Button(onClick = onRequestScan) { Text(str.allow) }
                        }
                    }
                }
            }
        }

        val activeDevice = state.devices.find { it.id == state.activeDeviceId }
        if (activeDevice != null) {
            item {
                FrostedCard(
                    shape = RoundedCornerShape(26.dp),
                    highlighted = true,
                    modifier = Modifier.fillMaxWidth(),
                ) {
                    Column(modifier = Modifier.padding(16.dp)) {
                        Row(
                            modifier = Modifier.fillMaxWidth(),
                            horizontalArrangement = Arrangement.SpaceBetween,
                            verticalAlignment = Alignment.CenterVertically,
                        ) {
                            Column(modifier = Modifier.weight(1f).padding(end = 10.dp)) {
                                Text(
                                    text = activeDevice.name,
                                    style = MaterialTheme.typography.titleMedium,
                                    maxLines = 1,
                                    overflow = TextOverflow.Ellipsis,
                                )
                                Text(
                                    text = "${activeDevice.protocol} · ${if (activeDevice.state == "connected") str.connected else str.disconnected}",
                                    style = MaterialTheme.typography.labelSmall,
                                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                                )
                            }
                            Switch(
                                checked = activeDevice.powerOn,
                                onCheckedChange = {
                                    haptic.performHapticFeedback(HapticFeedbackType.TextHandleMove)
                                    onTogglePower(activeDevice.id, it)
                                }
                            )
                        }
                        Spacer(Modifier.height(10.dp))
                        LiveStripVisualizer(
                            pixelsState = livePixels,
                            powerOn = activeDevice.powerOn,
                            height = 46.dp,
                        )
                    }
                }
            }
        }

        item {
            Row(
                modifier = Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.SpaceBetween,
                verticalAlignment = Alignment.CenterVertically,
            ) {
                Text("${str.devicesCount} (${visibleDevices.size})", style = MaterialTheme.typography.titleMedium)
                Row(horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                    FilterChip(
                        selected = !showAllBle,
                        onClick = { showAllBle = false },
                        label = { Text(str.filterLed, maxLines = 1, softWrap = false) },
                    )
                    FilterChip(
                        selected = showAllBle,
                        onClick = { showAllBle = true },
                        label = { Text(str.filterAllBle, maxLines = 1, softWrap = false) },
                    )
                }
            }
        }

        if (visibleDevices.isEmpty()) {
            item {
                FrostedCard(
                    shape = RoundedCornerShape(26.dp),
                    modifier = Modifier.fillMaxWidth(),
                ) {
                    Column(
                        modifier = Modifier.padding(24.dp),
                        horizontalAlignment = Alignment.CenterHorizontally,
                        verticalArrangement = Arrangement.spacedBy(10.dp),
                    ) {
                        Icon(
                            Icons.AutoMirrored.Rounded.BluetoothSearching,
                            contentDescription = null,
                            modifier = Modifier.size(40.dp),
                            tint = MaterialTheme.colorScheme.primary,
                        )
                        Text(
                            text = if (state.isScanning) str.scanningNearby else str.noStripsYet,
                            style = MaterialTheme.typography.titleMedium,
                        )
                        Text(
                            text = str.emptyScanHint,
                            style = MaterialTheme.typography.bodyMedium,
                            color = MaterialTheme.colorScheme.onSurfaceVariant,
                        )
                        if (!state.isScanning) {
                            Button(onClick = onRequestScan) { Text(str.startScanBtn) }
                        }
                    }
                }
            }
        } else {
            items(visibleDevices, key = { it.id }) { device ->
                val isSelected = device.id == state.activeDeviceId
                val borderWidth by animateDpAsState(
                    targetValue = if (isSelected) 2.dp else 0.dp,
                    animationSpec = FlarisMotion.snappySpring(),
                    label = "deviceBorder"
                )
                val connected = device.state == "connected"
                val connecting = device.state == "connecting"

                val capsSummary = remember(device.protocol, device.supportsAddressable, device.supportsHardwareSchedule, str.isRu) {
                    buildList {
                        add(device.protocol)
                        if (device.supportsAddressable) add("RGBIC")
                        if (device.supportsHardwareSchedule) {
                            add(if (str.isRu) "Таймер в чипе" else "Chip Timer")
                        }
                        add("${device.rssi} dBm")
                    }.joinToString(" · ")
                }

                FrostedCard(
                    shape = RoundedCornerShape(22.dp),
                    highlighted = isSelected,
                    modifier = Modifier
                        .fillMaxWidth()
                        .then(
                            if (borderWidth > 0.dp) {
                                Modifier.border(borderWidth, MaterialTheme.colorScheme.primary, RoundedCornerShape(22.dp))
                            } else Modifier
                        )
                        .clip(RoundedCornerShape(22.dp))
                        .clickable {
                            haptic.performHapticFeedback(HapticFeedbackType.TextHandleMove)
                            onSelectDevice(device.id)
                        }
                ) {
                    Column(modifier = Modifier.fillMaxWidth().padding(14.dp)) {
                        Row(
                            modifier = Modifier.fillMaxWidth(),
                            verticalAlignment = Alignment.CenterVertically,
                            horizontalArrangement = Arrangement.spacedBy(12.dp),
                        ) {
                            Box(
                                modifier = Modifier
                                    .size(42.dp)
                                    .clip(CircleShape)
                                    .background(
                                        if (connected) MaterialTheme.colorScheme.primary.copy(alpha = 0.22f)
                                        else MaterialTheme.colorScheme.surfaceVariant
                                    ),
                                contentAlignment = Alignment.Center,
                            ) {
                                Icon(
                                    imageVector = if (connected) Icons.Rounded.BluetoothConnected else Icons.Rounded.Bluetooth,
                                    contentDescription = null,
                                    tint = if (connected) MaterialTheme.colorScheme.primary else MaterialTheme.colorScheme.onSurfaceVariant,
                                )
                            }
                            Column(modifier = Modifier.weight(1f)) {
                                Text(
                                    text = device.name,
                                    style = MaterialTheme.typography.titleMedium,
                                    maxLines = 1,
                                    overflow = TextOverflow.Ellipsis,
                                )
                                Text(
                                    text = capsSummary,
                                    style = MaterialTheme.typography.labelSmall,
                                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                                    maxLines = 1,
                                    overflow = TextOverflow.Ellipsis,
                                )
                            }
                            IconButton(
                                onClick = { renamingDevice = device },
                                modifier = Modifier.size(34.dp),
                            ) {
                                Icon(Icons.Rounded.Edit, contentDescription = str.renameStrip, modifier = Modifier.size(18.dp))
                            }
                        }
                        Spacer(Modifier.height(10.dp))
                        Row(
                            modifier = Modifier.fillMaxWidth(),
                            horizontalArrangement = Arrangement.End,
                            verticalAlignment = Alignment.CenterVertically,
                        ) {
                            AssistChip(
                                onClick = { onToggleConnect(device) },
                                label = {
                                    Text(
                                        text = when {
                                            connected -> str.disconnect
                                            connecting -> "…"
                                            else -> str.connect
                                        },
                                        maxLines = 1,
                                        softWrap = false,
                                    )
                                },
                            )
                            if (connected) {
                                Spacer(Modifier.width(8.dp))
                                FilledTonalIconButton(
                                    onClick = {
                                        haptic.performHapticFeedback(HapticFeedbackType.TextHandleMove)
                                        onTogglePower(device.id, !device.powerOn)
                                    }
                                ) {
                                    Icon(
                                        Icons.Rounded.PowerSettingsNew,
                                        contentDescription = "Power",
                                        tint = if (device.powerOn) MaterialTheme.colorScheme.primary else MaterialTheme.colorScheme.onSurfaceVariant,
                                    )
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    renamingDevice?.let { dev ->
        var text by remember(dev.id) { mutableStateOf(dev.name) }
        AlertDialog(
            onDismissRequest = { renamingDevice = null },
            title = { Text(str.renameStrip) },
            text = {
                OutlinedTextField(
                    value = text,
                    onValueChange = { text = it },
                    singleLine = true,
                    label = { Text(str.nameLabel) },
                )
            },
            confirmButton = {
                Button(onClick = {
                    onRenameDevice(dev.id, text)
                    renamingDevice = null
                }) { Text(str.save) }
            },
            dismissButton = {
                TextButton(onClick = { renamingDevice = null }) { Text(str.cancel) }
            }
        )
    }
}
