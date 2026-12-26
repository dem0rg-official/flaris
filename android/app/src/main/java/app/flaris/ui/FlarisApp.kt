package app.flaris.ui

import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.animation.AnimatedVisibility
import androidx.compose.animation.Crossfade
import androidx.compose.animation.animateColorAsState
import androidx.compose.animation.animateContentSize
import androidx.compose.animation.core.Spring
import androidx.compose.animation.core.animateDpAsState
import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.animation.core.spring
import androidx.compose.animation.core.tween
import androidx.compose.animation.expandHorizontally
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.shrinkHorizontally
import androidx.compose.foundation.clickable
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.interaction.collectIsPressedAsState
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.statusBarsPadding
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.automirrored.rounded.BluetoothSearching
import androidx.compose.material.icons.rounded.AutoAwesome
import androidx.compose.material.icons.rounded.Brush
import androidx.compose.material.icons.rounded.Devices
import androidx.compose.material.icons.rounded.Palette
import androidx.compose.material.icons.rounded.Schedule
import androidx.compose.material.icons.rounded.Tune
import androidx.compose.material3.Button
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.hapticfeedback.HapticFeedbackType
import androidx.compose.ui.platform.LocalHapticFeedback
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp
import app.flaris.FlarisViewModel
import app.flaris.i18n.FlarisStrings
import app.flaris.i18n.LocalFlarisStrings
import app.flaris.i18n.rememberFlarisStrings
import app.flaris.theme.FlarisTheme
import app.flaris.ui.frosted.AmbientBackdrop
import app.flaris.ui.frosted.FrostedCard
import app.flaris.ui.frosted.FrostedChromeSurface
import app.flaris.ui.frosted.LocalBackdropHazeState
import app.flaris.ui.screens.ColorScreen
import app.flaris.ui.screens.DevicesScreen
import app.flaris.ui.screens.PaintScreen
import app.flaris.ui.screens.ScenesScreen
import app.flaris.ui.screens.ScheduleScreen
import app.flaris.ui.screens.SettingsScreen
import dev.chrisbanes.haze.HazeState
import dev.chrisbanes.haze.hazeSource

private enum class FlarisTab(val icon: ImageVector) {
    Devices(Icons.Rounded.Devices),
    Color(Icons.Rounded.Palette),
    Paint(Icons.Rounded.Brush),
    Scenes(Icons.Rounded.AutoAwesome),
    Schedule(Icons.Rounded.Schedule),
    Settings(Icons.Rounded.Tune);

    fun label(s: FlarisStrings): String = when (this) {
        Devices -> s.tabDevices
        Color -> s.tabColor
        Paint -> s.tabPaint
        Scenes -> s.tabScenes
        Schedule -> s.tabSchedule
        Settings -> s.tabSettings
    }
}

@Composable
fun FlarisApp(viewModel: FlarisViewModel) {
    val state by viewModel.uiState.collectAsState()
    val strings = rememberFlarisStrings(state.settings.language)
    var currentTab by remember { mutableStateOf(FlarisTab.Devices) }
    val backdropHazeState = remember { HazeState() }
    val hazeState = remember { HazeState() }
    val haptic = LocalHapticFeedback.current

    val activeDevice = remember(state.devices, state.activeDeviceId) {
        state.devices.find { it.id == state.activeDeviceId }
    }
    val activeConnected = activeDevice?.state == "connected"
    val showPaintTab = !activeConnected || (activeDevice?.supportsAddressable == true)

    // Automatically leave Paint tab when switching to a non-addressable strip (e.g. ELK-BLEDDM)
    LaunchedEffect(activeDevice?.id, showPaintTab) {
        if (currentTab == FlarisTab.Paint && !showPaintTab) {
            currentTab = FlarisTab.Color
        }
    }

    val visibleTabs = remember(showPaintTab) {
        FlarisTab.entries.filter { it != FlarisTab.Paint || showPaintTab }
    }

    val permissionLauncher = rememberLauncherForActivityResult(
        contract = ActivityResultContracts.RequestMultiplePermissions()
    ) {
        viewModel.onPermissionsResult()
    }

    LaunchedEffect(Unit) {
        if (!state.hasBlePermissions) {
            permissionLauncher.launch(viewModel.requiredBlePermissions())
        } else if (state.isBluetoothEnabled) {
            viewModel.startScan()
        }
    }

    val requestScanWithPermissions: () -> Unit = {
        if (state.hasBlePermissions) {
            viewModel.startScan()
        } else {
            permissionLauncher.launch(viewModel.requiredBlePermissions())
        }
    }

    CompositionLocalProvider(
        LocalFlarisStrings provides strings,
        LocalBackdropHazeState provides backdropHazeState,
    ) {
        FlarisTheme(
            themeMode = state.settings.themeMode,
            accentPalette = state.settings.accentPalette,
            syncAccentWithStrip = state.settings.syncAccentWithStrip,
            frostedGlassEnabled = state.settings.frostedGlassEnabled,
            stripDominantColor = state.dominantStripColor,
        ) {
            AmbientBackdrop(
                backdropHazeState = backdropHazeState,
                modifier = Modifier.fillMaxSize(),
            ) {
                val contentPadding = PaddingValues(
                    start = 18.dp,
                    end = 18.dp,
                    top = 14.dp,
                    bottom = 104.dp,
                )

                val hasConnectedStrip = activeConnected

                Box(
                    modifier = Modifier
                        .fillMaxSize()
                        .statusBarsPadding()
                        .hazeSource(state = hazeState)
                ) {
                    Crossfade(
                        targetState = currentTab,
                        animationSpec = tween(140),
                        label = "flarisTabTransition",
                    ) { tab ->
                        when (tab) {
                            FlarisTab.Devices -> DevicesScreen(
                                state = state,
                                livePixels = viewModel.livePixels,
                                onRequestScan = requestScanWithPermissions,
                                onStopScan = viewModel::stopScan,
                                onSelectDevice = viewModel::selectDevice,
                                onToggleConnect = viewModel::toggleConnect,
                                onTogglePower = viewModel::toggleDevicePower,
                                onRenameDevice = viewModel::renameDevice,
                                contentPadding = contentPadding,
                            )
                            FlarisTab.Color -> if (hasConnectedStrip) {
                                ColorScreen(
                                    state = state,
                                    livePixels = viewModel.livePixels,
                                    onSelectColor = viewModel::setSolidColor,
                                    onCommitRecentColor = viewModel::commitRecentColor,
                                    onClearRecentColors = viewModel::clearRecentColors,
                                    onSelectCct = viewModel::setCct,
                                    onBrightnessChange = viewModel::setBrightness,
                                    contentPadding = contentPadding,
                                )
                            } else {
                                ConnectStripRequiredScreen(
                                    onGoToDevices = { currentTab = FlarisTab.Devices },
                                    contentPadding = contentPadding,
                                )
                            }
                            FlarisTab.Paint -> if (hasConnectedStrip) {
                                PaintScreen(
                                    state = state,
                                    onStroke = viewModel::paintStroke,
                                    onSetPaintMotion = viewModel::setPaintMotion,
                                    onFillGradient = viewModel::paintFillGradient,
                                    onUndo = viewModel::paintUndo,
                                    onClear = viewModel::paintClear,
                                    contentPadding = contentPadding,
                                )
                            } else {
                                ConnectStripRequiredScreen(
                                    onGoToDevices = { currentTab = FlarisTab.Devices },
                                    contentPadding = contentPadding,
                                )
                            }
                            FlarisTab.Scenes -> if (hasConnectedStrip) {
                                ScenesScreen(
                                    state = state,
                                    livePixels = viewModel.livePixels,
                                    onPlayFirmwareScene = viewModel::playFirmwareScene,
                                    onSpeedChange = viewModel::setSceneSpeed,
                                    onSetCustomPalette = viewModel::setCustomEffectPalette,
                                    onBrightnessChange = viewModel::setBrightness,
                                    onSaveCustomScene = viewModel::saveCustomScene,
                                    onDuplicateScene = viewModel::duplicateScene,
                                    onDeleteCustomScene = viewModel::deleteCustomScene,
                                    onPlayCustomScene = viewModel::playCustomScene,
                                    contentPadding = contentPadding,
                                )
                            } else {
                                ConnectStripRequiredScreen(
                                    onGoToDevices = { currentTab = FlarisTab.Devices },
                                    contentPadding = contentPadding,
                                )
                            }
                            FlarisTab.Schedule -> if (hasConnectedStrip) {
                                ScheduleScreen(
                                    state = state,
                                    onAddSchedule = viewModel::addSchedule,
                                    onToggleSchedule = viewModel::toggleSchedule,
                                    onDeleteSchedule = viewModel::deleteSchedule,
                                    onStartSleepTimer = viewModel::startSleepTimer,
                                    onCancelSleepTimer = viewModel::cancelSleepTimer,
                                    onSyncClock = viewModel::syncDeviceClock,
                                    contentPadding = contentPadding,
                                )
                            } else {
                                ConnectStripRequiredScreen(
                                    onGoToDevices = { currentTab = FlarisTab.Devices },
                                    contentPadding = contentPadding,
                                )
                            }
                            FlarisTab.Settings -> SettingsScreen(
                                state = state,
                                onUpdateSettings = viewModel::updateSettings,
                                onApplyHardwareConfig = viewModel::applyStripHardwareConfig,
                                onResetDeviceProfile = viewModel::resetDeviceProfile,
                                contentPadding = contentPadding,
                            )
                        }
                    }
                }

                // Material 3 Expressive Floating Pill Navigation Bar (adapts dynamically to active strip capabilities!)
                Box(
                    modifier = Modifier
                        .align(Alignment.BottomCenter)
                        .fillMaxWidth()
                        .navigationBarsPadding()
                        .padding(horizontal = 12.dp, vertical = 10.dp),
                    contentAlignment = Alignment.Center,
                ) {
                    FrostedChromeSurface(
                        hazeState = hazeState,
                        shape = CircleShape,
                    ) {
                        Row(
                            modifier = Modifier
                                .padding(horizontal = 6.dp, vertical = 5.dp)
                                .animateContentSize(
                                    spring(
                                        dampingRatio = Spring.DampingRatioLowBouncy,
                                        stiffness = Spring.StiffnessMedium,
                                    )
                                ),
                            horizontalArrangement = Arrangement.spacedBy(2.dp),
                            verticalAlignment = Alignment.CenterVertically,
                        ) {
                            visibleTabs.forEach { tab ->
                                val selected = currentTab == tab
                                val interactionSource = remember { MutableInteractionSource() }
                                val isPressed by interactionSource.collectIsPressedAsState()
                                val pressScale by animateFloatAsState(
                                    targetValue = if (isPressed) 0.93f else 1f,
                                    animationSpec = spring(
                                        dampingRatio = Spring.DampingRatioNoBouncy,
                                        stiffness = Spring.StiffnessHigh,
                                    ),
                                    label = "navPressScale",
                                )
                                val pillColor by animateColorAsState(
                                    targetValue = if (selected) MaterialTheme.colorScheme.primaryContainer else Color.Transparent,
                                    animationSpec = tween(220),
                                    label = "navPillBg",
                                )
                                val requiresConnection = tab != FlarisTab.Devices && tab != FlarisTab.Settings
                                val isLocked = requiresConnection && !hasConnectedStrip
                                val iconTint by animateColorAsState(
                                    targetValue = when {
                                        selected -> MaterialTheme.colorScheme.onPrimaryContainer
                                        isLocked -> MaterialTheme.colorScheme.onSurfaceVariant.copy(alpha = 0.42f)
                                        else -> MaterialTheme.colorScheme.onSurfaceVariant
                                    },
                                    animationSpec = tween(180),
                                    label = "navIconTint",
                                )
                                val hPad by animateDpAsState(
                                    targetValue = if (selected) 13.dp else 9.dp,
                                    animationSpec = spring(
                                        dampingRatio = Spring.DampingRatioLowBouncy,
                                        stiffness = Spring.StiffnessMedium,
                                    ),
                                    label = "navHPad",
                                )

                                Surface(
                                    shape = CircleShape,
                                    color = pillColor,
                                    modifier = Modifier
                                        .graphicsLayer(scaleX = pressScale, scaleY = pressScale)
                                        .clip(CircleShape)
                                        .clickable(
                                            interactionSource = interactionSource,
                                            indication = null,
                                        ) {
                                            haptic.performHapticFeedback(HapticFeedbackType.TextHandleMove)
                                            currentTab = tab
                                        },
                                ) {
                                    Row(
                                        modifier = Modifier.padding(horizontal = hPad, vertical = 9.dp),
                                        verticalAlignment = Alignment.CenterVertically,
                                        horizontalArrangement = Arrangement.spacedBy(5.dp),
                                    ) {
                                        Icon(
                                            imageVector = tab.icon,
                                            contentDescription = tab.label(strings),
                                            tint = iconTint,
                                            modifier = Modifier.size(21.dp),
                                        )
                                        AnimatedVisibility(
                                            visible = selected,
                                            enter = fadeIn(tween(180)) + expandHorizontally(
                                                spring(
                                                    dampingRatio = Spring.DampingRatioLowBouncy,
                                                    stiffness = Spring.StiffnessMedium,
                                                )
                                            ),
                                            exit = fadeOut(tween(120)) + shrinkHorizontally(tween(140)),
                                        ) {
                                            Text(
                                                text = tab.label(strings),
                                                style = MaterialTheme.typography.labelMedium,
                                                fontWeight = FontWeight.SemiBold,
                                                color = MaterialTheme.colorScheme.onPrimaryContainer,
                                                maxLines = 1,
                                                softWrap = false,
                                            )
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

@Composable
private fun ConnectStripRequiredScreen(
    onGoToDevices: () -> Unit,
    contentPadding: PaddingValues,
) {
    val str = LocalFlarisStrings.current
    Box(
        modifier = Modifier
            .fillMaxSize()
            .padding(contentPadding),
        contentAlignment = Alignment.Center,
    ) {
        FrostedCard(
            shape = RoundedCornerShape(28.dp),
            modifier = Modifier.fillMaxWidth(),
        ) {
            Column(
                modifier = Modifier
                    .fillMaxWidth()
                    .padding(horizontal = 24.dp, vertical = 28.dp),
                horizontalAlignment = Alignment.CenterHorizontally,
                verticalArrangement = Arrangement.spacedBy(12.dp),
            ) {
                Surface(
                    shape = CircleShape,
                    color = MaterialTheme.colorScheme.primaryContainer,
                    modifier = Modifier.size(64.dp),
                ) {
                    Box(contentAlignment = Alignment.Center) {
                        Icon(
                            imageVector = Icons.AutoMirrored.Rounded.BluetoothSearching,
                            contentDescription = null,
                            tint = MaterialTheme.colorScheme.onPrimaryContainer,
                            modifier = Modifier.size(30.dp),
                        )
                    }
                }
                Text(
                    text = str.stripRequiredTitle,
                    style = MaterialTheme.typography.titleLarge,
                    textAlign = TextAlign.Center,
                )
                Text(
                    text = str.stripRequiredSubtitle,
                    style = MaterialTheme.typography.bodyMedium,
                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                    textAlign = TextAlign.Center,
                )
                Spacer(Modifier.height(4.dp))
                Button(
                    onClick = onGoToDevices,
                    shape = RoundedCornerShape(16.dp),
                ) {
                    Text(str.goToStrips)
                }
            }
        }
    }
}
