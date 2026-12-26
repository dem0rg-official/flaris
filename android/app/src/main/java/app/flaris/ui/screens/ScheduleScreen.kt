package app.flaris.ui.screens

import androidx.compose.foundation.layout.Arrangement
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
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.Add
import androidx.compose.material.icons.rounded.Bedtime
import androidx.compose.material.icons.rounded.DeleteOutline
import androidx.compose.material.icons.rounded.Memory
import androidx.compose.material.icons.rounded.PowerSettingsNew
import androidx.compose.material.icons.rounded.Schedule
import androidx.compose.material.icons.rounded.Sync
import androidx.compose.material.icons.rounded.WbTwilight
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
import androidx.compose.material3.Switch
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import app.flaris.FlarisUiState
import app.flaris.i18n.LocalFlarisStrings
import app.flaris.ui.frosted.FrostedCard
import java.util.Calendar

@Composable
fun ScheduleScreen(
    state: FlarisUiState,
    onAddSchedule: (String, Int, Int, Int, String, UInt, Int) -> Unit,
    onToggleSchedule: (String, Boolean) -> Unit,
    onDeleteSchedule: (String) -> Unit,
    onStartSleepTimer: (Int) -> Unit,
    onCancelSleepTimer: () -> Unit,
    onSyncClock: () -> Unit,
    contentPadding: PaddingValues,
) {
    val str = LocalFlarisStrings.current
    val activeDevice = remember(state.devices, state.activeDeviceId) {
        state.devices.find { it.id == state.activeDeviceId }
    }
    val supportsHw = activeDevice?.supportsHardwareSchedule == true
    val hwSlots = activeDevice?.hardwareScheduleSlots?.toInt() ?: 0
    val supportsSunrise = activeDevice?.supportsHardwareSunrise == true

    var showAddDialog by remember { mutableStateOf(false) }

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
                    Text(str.scheduleTitle, style = MaterialTheme.typography.headlineMedium, maxLines = 1, overflow = TextOverflow.Ellipsis)
                    Text(
                        text = activeDevice?.let { "${it.name} · ${it.protocol}" } ?: str.scheduleSubtitle,
                        style = MaterialTheme.typography.bodyMedium,
                        color = MaterialTheme.colorScheme.onSurfaceVariant,
                        maxLines = 1,
                        overflow = TextOverflow.Ellipsis,
                    )
                }
                FilledTonalButton(onClick = { showAddDialog = true }) {
                    Icon(Icons.Rounded.Add, null, Modifier.size(18.dp))
                    Spacer(Modifier.width(4.dp))
                    Text(str.addRuleBtn, maxLines = 1, softWrap = false)
                }
            }
        }

        // Hardware RTC & Timer Status Card
        item {
            FrostedCard(
                shape = RoundedCornerShape(22.dp),
                modifier = Modifier.fillMaxWidth(),
            ) {
                Row(
                    modifier = Modifier
                        .fillMaxWidth()
                        .padding(horizontal = 16.dp, vertical = 14.dp),
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.spacedBy(12.dp),
                ) {
                    Icon(
                        imageVector = if (supportsHw) Icons.Rounded.Memory else Icons.Rounded.Schedule,
                        contentDescription = null,
                        tint = MaterialTheme.colorScheme.primary,
                    )
                    Column(modifier = Modifier.weight(1f)) {
                        Text(
                            text = if (supportsHw) str.hwTimerActiveTitle else str.swTimerOnlyTitle,
                            style = MaterialTheme.typography.titleSmall,
                        )
                        Text(
                            text = if (supportsHw) {
                                val base = if (hwSlots == 2) str.hwTimerTwoSlotHint else String.format(str.hwTimerSlotsFmt, hwSlots)
                                if (state.rtcSynced) "$base · ${str.clockSyncedBadge}" else base
                            } else {
                                str.swTimerOnlyHint
                            },
                            style = MaterialTheme.typography.bodySmall,
                            color = MaterialTheme.colorScheme.onSurfaceVariant,
                        )
                    }
                    if (supportsHw) {
                        AssistChip(
                            onClick = onSyncClock,
                            leadingIcon = { Icon(Icons.Rounded.Sync, null, Modifier.size(16.dp)) },
                            label = { Text(str.syncClockBtn, maxLines = 1, softWrap = false) },
                        )
                    }
                }
            }
        }

        // Sleep Timer Card (writes directly into strip chip on ELK-BLEDDM / ELK-BLEDOM / Zengge!)
        item {
            FrostedCard(
                shape = RoundedCornerShape(26.dp),
                highlighted = true,
                modifier = Modifier.fillMaxWidth(),
            ) {
                Column(modifier = Modifier.padding(16.dp)) {
                    Row(
                        verticalAlignment = Alignment.CenterVertically,
                        horizontalArrangement = Arrangement.spacedBy(10.dp),
                    ) {
                        Icon(Icons.Rounded.Bedtime, null, tint = MaterialTheme.colorScheme.primary)
                        Column(modifier = Modifier.weight(1f)) {
                            Text(str.sleepTimerTitle, style = MaterialTheme.typography.titleMedium)
                            val rem = state.sleepTimerRemainingSec
                            Text(
                                text = when {
                                    rem > 0 && state.sleepTimerOffTime.isNotEmpty() ->
                                        "${String.format(str.sleepHwOffFmt, state.sleepTimerOffTime)} (${String.format(str.sleepRemainingFmt, rem / 60, rem % 60)})"
                                    rem > 0 ->
                                        String.format(str.sleepRemainingFmt, rem / 60, rem % 60)
                                    supportsHw -> str.sleepTimerHintHw
                                    else -> str.sleepTimerHintSw
                                },
                                style = MaterialTheme.typography.bodyMedium,
                                color = if (rem > 0) MaterialTheme.colorScheme.primary else MaterialTheme.colorScheme.onSurfaceVariant,
                            )
                        }
                    }
                    Spacer(Modifier.height(12.dp))
                    LazyRow(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                        items(listOf(1, 5, 15, 30, 45, 60)) { mins ->
                            FilledTonalButton(onClick = { onStartSleepTimer(mins) }) {
                                Text("$mins ${str.minShort}", maxLines = 1, softWrap = false)
                            }
                        }
                        if (state.sleepTimerRemainingSec > 0) {
                            item {
                                TextButton(onClick = onCancelSleepTimer) {
                                    Text(str.reset, maxLines = 1, softWrap = false)
                                }
                            }
                        }
                    }
                }
            }
        }

        item {
            Text(str.activeRules, style = MaterialTheme.typography.titleMedium)
        }

        if (state.schedules.isEmpty()) {
            item {
                FrostedCard(
                    shape = RoundedCornerShape(22.dp),
                    modifier = Modifier.fillMaxWidth(),
                ) {
                    Text(
                        text = str.noRulesYet,
                        style = MaterialTheme.typography.bodyMedium,
                        color = MaterialTheme.colorScheme.onSurfaceVariant,
                        modifier = Modifier.padding(18.dp),
                    )
                }
            }
        } else {
            items(state.schedules, key = { it.id }) { rule ->
                FrostedCard(
                    shape = RoundedCornerShape(22.dp),
                    modifier = Modifier.fillMaxWidth(),
                ) {
                    Row(
                        modifier = Modifier
                            .fillMaxWidth()
                            .padding(horizontal = 14.dp, vertical = 12.dp),
                        verticalAlignment = Alignment.CenterVertically,
                        horizontalArrangement = Arrangement.spacedBy(10.dp),
                    ) {
                        Icon(
                            imageVector = if (rule.actionKind == "sunrise" || rule.actionKind == "sunset") {
                                Icons.Rounded.WbTwilight
                            } else {
                                Icons.Rounded.PowerSettingsNew
                            },
                            contentDescription = null,
                            tint = if (rule.enabled) MaterialTheme.colorScheme.primary else MaterialTheme.colorScheme.onSurfaceVariant,
                        )
                        Column(modifier = Modifier.weight(1f)) {
                            Text(
                                text = String.format("%02d:%02d · %s", rule.hour.toInt(), rule.minute.toInt(), rule.name),
                                style = MaterialTheme.typography.titleMedium,
                                maxLines = 1,
                                overflow = TextOverflow.Ellipsis,
                            )
                            val days = str.dayLabels.filterIndexed { idx, _ ->
                                (rule.weekdaysMask.toInt() and (1 shl idx)) != 0
                            }.joinToString(" ")
                            val actionLabel = when (rule.actionKind) {
                                "sunrise" -> "${str.actionSunrise} (${rule.durationMinutes} ${str.minShort})"
                                "sunset" -> "${str.actionSunset} (${rule.durationMinutes} ${str.minShort})"
                                "power_on" -> str.actionOn
                                "power_off" -> str.actionOff
                                else -> str.actionColor
                            }
                            Text(
                                text = "$actionLabel · $days",
                                style = MaterialTheme.typography.labelSmall,
                                color = MaterialTheme.colorScheme.onSurfaceVariant,
                                maxLines = 1,
                                overflow = TextOverflow.Ellipsis,
                            )
                        }
                        Switch(
                            checked = rule.enabled,
                            onCheckedChange = { onToggleSchedule(rule.id, it) }
                        )
                        IconButton(onClick = { onDeleteSchedule(rule.id) }) {
                            Icon(
                                Icons.Rounded.DeleteOutline,
                                contentDescription = str.delete,
                                tint = MaterialTheme.colorScheme.error,
                            )
                        }
                    }
                }
            }
        }
    }

    if (showAddDialog) {
        val now = remember { Calendar.getInstance() }
        val defaultMinute = (now.get(Calendar.MINUTE) + 2) % 60
        val defaultHour = (now.get(Calendar.HOUR_OF_DAY) + if (now.get(Calendar.MINUTE) + 2 >= 60) 1 else 0) % 24

        var actionKind by remember { mutableStateOf("power_off") }
        var name by remember { mutableStateOf(str.actionOff) }
        var customNameEdited by remember { mutableStateOf(false) }
        var hour by remember { mutableIntStateOf(defaultHour) }
        var minute by remember { mutableIntStateOf(defaultMinute) }
        var daysMask by remember { mutableIntStateOf(0b0111_1111) } // Every day by default

        val actions = remember(supportsSunrise, str.isRu) {
            if (supportsSunrise) {
                listOf(
                    "power_off" to str.actionOff,
                    "power_on" to str.actionOn,
                    "sunrise" to str.actionSunrise,
                    "sunset" to str.actionSunset,
                )
            } else {
                listOf(
                    "power_off" to str.actionOff,
                    "power_on" to str.actionOn,
                )
            }
        }

        AlertDialog(
            onDismissRequest = { showAddDialog = false },
            title = { Text(str.newRuleTitle) },
            text = {
                Column(verticalArrangement = Arrangement.spacedBy(10.dp)) {
                    OutlinedTextField(
                        value = name,
                        onValueChange = {
                            name = it
                            customNameEdited = true
                        },
                        singleLine = true,
                        label = { Text(str.nameLabel) },
                    )
                    Text(String.format("%s: %02d:%02d", str.timeLabel, hour, minute), style = MaterialTheme.typography.titleMedium)
                    Slider(value = hour.toFloat(), onValueChange = { hour = it.toInt() }, valueRange = 0f..23f)
                    Slider(value = minute.toFloat(), onValueChange = { minute = it.toInt() }, valueRange = 0f..59f)
                    LazyRow(horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                        items(actions) { (id, label) ->
                            FilterChip(
                                selected = actionKind == id,
                                onClick = {
                                    actionKind = id
                                    if (!customNameEdited) name = label
                                },
                                label = { Text(label, maxLines = 1, softWrap = false) },
                            )
                        }
                    }
                    LazyRow(horizontalArrangement = Arrangement.spacedBy(4.dp)) {
                        items(7) { idx ->
                            val selected = (daysMask and (1 shl idx)) != 0
                            FilterChip(
                                selected = selected,
                                onClick = { daysMask = daysMask xor (1 shl idx) },
                                label = { Text(str.dayLabels[idx], maxLines = 1, softWrap = false) },
                            )
                        }
                    }
                }
            },
            confirmButton = {
                Button(onClick = {
                    val safeDays = if (daysMask == 0) 0b0111_1111 else daysMask
                    onAddSchedule(name, hour, minute, safeDays, actionKind, 0xFFFFB84Du, 20)
                    showAddDialog = false
                }) { Text(str.add) }
            },
            dismissButton = {
                TextButton(onClick = { showAddDialog = false }) { Text(str.cancel) }
            }
        )
    }
}
