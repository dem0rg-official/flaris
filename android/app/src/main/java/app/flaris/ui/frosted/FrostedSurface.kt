package app.flaris.ui.frosted

import androidx.compose.animation.animateColorAsState
import androidx.compose.animation.core.animateDpAsState
import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxScope
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.LocalContentColor
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Surface
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.compositionLocalOf
import androidx.compose.runtime.getValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Shape
import androidx.compose.ui.graphics.luminance
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import app.flaris.theme.FlarisMotion
import app.flaris.theme.LocalFlarisColors
import dev.chrisbanes.haze.HazeState
import dev.chrisbanes.haze.HazeStyle
import dev.chrisbanes.haze.HazeTint
import dev.chrisbanes.haze.hazeEffect
import dev.chrisbanes.haze.hazeSource

val LocalBackdropHazeState = compositionLocalOf<HazeState?> { null }

/**
 * Floating chrome Frosted Glass surface (e.g. Floating M3 Expressive Navigation Pill).
 * Neutral charcoal/white glass with crisp contour — zero blue cast, clearly visible on AMOLED.
 */
@Composable
fun FrostedChromeSurface(
    hazeState: HazeState,
    modifier: Modifier = Modifier,
    shape: Shape = RoundedCornerShape(28.dp),
    blurRadius: Dp = 22.dp,
    content: @Composable BoxScope.() -> Unit,
) {
    val flaris = LocalFlarisColors.current
    val enabled = flaris.frostedEnabled
    val isDark = MaterialTheme.colorScheme.background.luminance() < 0.5f
    val onSurface = MaterialTheme.colorScheme.onSurface
    // Neutral glass base so the bar never picks up an unwanted blue cast
    val glassBase = when {
        !isDark -> Color(0xFFFFFFFF)
        flaris.isAmoled -> Color(0xFF1E1E1E)
        else -> Color(0xFF222224)
    }

    val animatedBlur by animateDpAsState(
        targetValue = if (enabled) blurRadius else 0.dp,
        animationSpec = FlarisMotion.expressiveEffects(),
        label = "frostedChromeBlur"
    )
    val targetTint = if (enabled) {
        glassBase.copy(alpha = when {
            !isDark -> 0.80f
            flaris.isAmoled -> 0.78f
            else -> 0.72f
        })
    } else {
        MaterialTheme.colorScheme.surfaceContainerHigh
    }
    val animatedTint by animateColorAsState(
        targetValue = targetTint,
        animationSpec = FlarisMotion.expressiveEffects(),
        label = "frostedChromeTint"
    )

    val borderColor = if (enabled) {
        onSurface.copy(alpha = if (isDark) 0.18f else 0.12f)
    } else {
        MaterialTheme.colorScheme.outline.copy(alpha = 0.28f)
    }

    val surfaceModifier = if (enabled && animatedBlur > 0.5.dp) {
        modifier
            .clip(shape)
            .hazeEffect(
                state = hazeState,
                style = HazeStyle(
                    backgroundColor = glassBase,
                    tint = HazeTint(animatedTint),
                    blurRadius = animatedBlur,
                    noiseFactor = 0.02f,
                )
            )
            .border(width = 1.dp, color = borderColor, shape = shape)
    } else {
        modifier
            .clip(shape)
            .background(animatedTint, shape)
            .border(width = 1.dp, color = borderColor, shape = shape)
    }

    CompositionLocalProvider(LocalContentColor provides onSurface) {
        Box(modifier = surfaceModifier, content = content)
    }
}

/**
 * Reusable Frosted Glass Card for panels across all screens.
 * Uses crisp neutral glass tint + visible 1dp outline so cards stand out clearly even on AMOLED.
 */
@Composable
fun FrostedCard(
    modifier: Modifier = Modifier,
    shape: Shape = RoundedCornerShape(26.dp),
    highlighted: Boolean = false,
    content: @Composable BoxScope.() -> Unit,
) {
    val flaris = LocalFlarisColors.current
    val enabled = flaris.frostedEnabled
    val backdropHaze = LocalBackdropHazeState.current
    val isDark = MaterialTheme.colorScheme.background.luminance() < 0.5f
    val onSurface = MaterialTheme.colorScheme.onSurface
    val solidBase = if (highlighted) {
        MaterialTheme.colorScheme.surfaceContainerHigh
    } else {
        MaterialTheme.colorScheme.surfaceContainer
    }

    if (!enabled || backdropHaze == null) {
        Surface(
            modifier = modifier,
            shape = shape,
            color = solidBase,
            contentColor = onSurface,
            border = if (flaris.isAmoled) BorderStroke(1.dp, onSurface.copy(alpha = 0.10f)) else null,
            tonalElevation = if (highlighted) 2.dp else 0.dp,
        ) {
            Box(content = content)
        }
        return
    }

    val glassBase = when {
        !isDark -> Color(0xFFFFFFFF)
        flaris.isAmoled -> Color(0xFF1A1A1A)
        else -> Color(0xFF202022)
    }
    val tintAlpha = when {
        !isDark && highlighted -> 0.84f
        !isDark -> 0.74f
        flaris.isAmoled && highlighted -> 0.76f
        flaris.isAmoled -> 0.66f
        highlighted -> 0.68f
        else -> 0.58f
    }
    val animatedTint by animateColorAsState(
        targetValue = glassBase.copy(alpha = tintAlpha),
        animationSpec = FlarisMotion.expressiveEffects(),
        label = "frostedCardTint",
    )

    Surface(
        modifier = modifier,
        shape = shape,
        color = Color.Transparent,
        contentColor = onSurface,
        border = BorderStroke(
            width = 1.dp,
            color = onSurface.copy(alpha = if (isDark) 0.14f else 0.09f),
        ),
        tonalElevation = 0.dp,
    ) {
        Box(
            modifier = Modifier
                .clip(shape)
                .hazeEffect(
                    state = backdropHaze,
                    style = HazeStyle(
                        backgroundColor = glassBase,
                        tint = HazeTint(animatedTint),
                        blurRadius = 24.dp,
                        noiseFactor = 0.02f,
                    )
                ),
            content = content,
        )
    }
}

/**
 * Multi-point luminous ambient backdrop marked as `hazeSource(backdropHazeState)`.
 */
@Composable
fun AmbientBackdrop(
    backdropHazeState: HazeState,
    modifier: Modifier = Modifier,
    content: @Composable BoxScope.() -> Unit,
) {
    val flaris = LocalFlarisColors.current
    val bg = MaterialTheme.colorScheme.background
    val primary = MaterialTheme.colorScheme.primary
    val secondary = flaris.accentSecondary
    val isDark = bg.luminance() < 0.5f

    Box(modifier = modifier) {
        Canvas(
            modifier = Modifier
                .fillMaxSize()
                .hazeSource(state = backdropHazeState)
        ) {
            drawRect(color = bg)

            if (flaris.frostedEnabled) {
                if (flaris.isMonochrome) {
                    val monoGlow = if (isDark) Color.White.copy(alpha = 0.09f) else Color.Black.copy(alpha = 0.07f)
                    drawCircle(
                        brush = Brush.radialGradient(
                            colors = listOf(monoGlow, Color.Transparent),
                            center = Offset(size.width * 0.18f, size.height * 0.14f),
                            radius = size.width * 0.85f,
                        ),
                        radius = size.width * 0.85f,
                        center = Offset(size.width * 0.18f, size.height * 0.14f),
                    )
                    drawCircle(
                        brush = Brush.radialGradient(
                            colors = listOf(monoGlow.copy(alpha = monoGlow.alpha * 0.8f), Color.Transparent),
                            center = Offset(size.width * 0.85f, size.height * 0.74f),
                            radius = size.width * 0.90f,
                        ),
                        radius = size.width * 0.90f,
                        center = Offset(size.width * 0.85f, size.height * 0.74f),
                    )
                } else {
                    val a1 = when {
                        flaris.isAmoled -> 0.22f
                        isDark -> 0.28f
                        else -> 0.20f
                    }
                    val a2 = a1 * 0.72f

                    drawCircle(
                        brush = Brush.radialGradient(
                            colors = listOf(flaris.ambientGlow.copy(alpha = a1), Color.Transparent),
                            center = Offset(size.width * 0.16f, size.height * 0.12f),
                            radius = size.width * 0.88f,
                        ),
                        radius = size.width * 0.88f,
                        center = Offset(size.width * 0.16f, size.height * 0.12f),
                    )
                    drawCircle(
                        brush = Brush.radialGradient(
                            colors = listOf(secondary.copy(alpha = a2), Color.Transparent),
                            center = Offset(size.width * 0.90f, size.height * 0.45f),
                            radius = size.width * 0.80f,
                        ),
                        radius = size.width * 0.80f,
                        center = Offset(size.width * 0.90f, size.height * 0.45f),
                    )
                    drawCircle(
                        brush = Brush.radialGradient(
                            colors = listOf(primary.copy(alpha = a2 * 0.85f), Color.Transparent),
                            center = Offset(size.width * 0.24f, size.height * 0.85f),
                            radius = size.width * 0.82f,
                        ),
                        radius = size.width * 0.82f,
                        center = Offset(size.width * 0.24f, size.height * 0.85f),
                    )
                }
            }
        }
        CompositionLocalProvider(LocalContentColor provides MaterialTheme.colorScheme.onBackground) {
            content()
        }
    }
}
