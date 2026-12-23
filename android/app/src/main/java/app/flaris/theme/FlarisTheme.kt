package app.flaris.theme

import android.os.Build
import androidx.compose.animation.animateColorAsState
import androidx.compose.animation.core.Spring
import androidx.compose.animation.core.spring
import androidx.compose.foundation.isSystemInDarkTheme
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.ColorScheme
import androidx.compose.material3.LocalContentColor
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Shapes
import androidx.compose.material3.Typography
import androidx.compose.material3.darkColorScheme
import androidx.compose.material3.dynamicDarkColorScheme
import androidx.compose.material3.dynamicLightColorScheme
import androidx.compose.material3.lightColorScheme
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.Immutable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.staticCompositionLocalOf
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp

object FlarisMotion {
    fun <T> expressiveSpatial() = spring<T>(
        dampingRatio = 0.74f,
        stiffness = Spring.StiffnessMediumLow
    )

    fun <T> expressiveEffects() = spring<T>(
        dampingRatio = 0.92f,
        stiffness = Spring.StiffnessMedium
    )

    fun <T> snappySpring() = spring<T>(
        dampingRatio = 0.68f,
        stiffness = Spring.StiffnessMedium
    )
}

@Immutable
data class FlarisExtendedColors(
    val isDark: Boolean,
    val isAmoled: Boolean,
    val isMonochrome: Boolean,
    val frostedEnabled: Boolean,
    val ambientGlow: Color,
    val accentSecondary: Color,
)

val LocalFlarisColors = staticCompositionLocalOf {
    FlarisExtendedColors(
        isDark = true,
        isAmoled = false,
        isMonochrome = false,
        frostedEnabled = true,
        ambientGlow = Color(0xFFFF4D79),
        accentSecondary = Color(0xFFFFB84D),
    )
}

private fun paletteColors(palette: String, isDark: Boolean): Pair<Color, Color> = when (palette) {
    "monochrome" -> if (isDark) Color(0xFFFFFFFF) to Color(0xFFB0B0B0) else Color(0xFF000000) to Color(0xFF555555)
    "aurora_cyan" -> Color(0xFF38E8FF) to Color(0xFF00F5A0)
    "electric_violet" -> Color(0xFF9D6BFF) to Color(0xFFFF4D79)
    "solar_amber" -> Color(0xFFFFB84D) to Color(0xFFFF5C7C)
    "emerald_mint" -> Color(0xFF00E676) to Color(0xFF00D9F5)
    "crimson_rose" -> Color(0xFFFF2E63) to Color(0xFFFF9A8B)
    "ocean_cobalt" -> Color(0xFF3B82F6) to Color(0xFF38BDF8)
    "nordic_slate" -> Color(0xFF9E9E9E) to Color(0xFF757575)
    else -> Color(0xFFFF4D79) to Color(0xFFFFB84D) // flaris_coral (warm, zero blue cast)
}

private val FlarisTypography = Typography(
    displaySmall = TextStyle(
        fontWeight = FontWeight.Bold,
        fontSize = 32.sp,
        lineHeight = 38.sp,
        letterSpacing = (-0.7).sp
    ),
    headlineMedium = TextStyle(
        fontWeight = FontWeight.Bold,
        fontSize = 25.sp,
        lineHeight = 31.sp,
        letterSpacing = (-0.4).sp
    ),
    titleLarge = TextStyle(
        fontWeight = FontWeight.SemiBold,
        fontSize = 20.sp,
        lineHeight = 26.sp,
        letterSpacing = (-0.2).sp
    ),
    titleMedium = TextStyle(
        fontWeight = FontWeight.SemiBold,
        fontSize = 16.sp,
        lineHeight = 22.sp
    ),
    bodyLarge = TextStyle(
        fontWeight = FontWeight.Normal,
        fontSize = 15.sp,
        lineHeight = 22.sp
    ),
    bodyMedium = TextStyle(
        fontWeight = FontWeight.Normal,
        fontSize = 13.sp,
        lineHeight = 19.sp
    ),
    labelLarge = TextStyle(
        fontWeight = FontWeight.SemiBold,
        fontSize = 13.sp,
        lineHeight = 18.sp,
        letterSpacing = 0.1.sp
    ),
    labelSmall = TextStyle(
        fontWeight = FontWeight.Medium,
        fontSize = 11.sp,
        lineHeight = 14.sp,
        letterSpacing = 0.3.sp
    )
)

private val FlarisShapes = Shapes(
    extraSmall = RoundedCornerShape(10.dp),
    small = RoundedCornerShape(14.dp),
    medium = RoundedCornerShape(22.dp),
    large = RoundedCornerShape(28.dp),
    extraLarge = RoundedCornerShape(34.dp),
)

@Composable
fun FlarisTheme(
    themeMode: String,
    accentPalette: String,
    syncAccentWithStrip: Boolean,
    frostedGlassEnabled: Boolean,
    stripDominantColor: Color,
    content: @Composable () -> Unit,
) {
    val context = LocalContext.current
    val systemDark = isSystemInDarkTheme()
    val isAmoled = themeMode == "amoled"
    val isDark = when (themeMode) {
        "light" -> false
        "dark", "amoled" -> true
        else -> systemDark
    }
    val isMonochrome = accentPalette == "monochrome"
    val useSystemDynamic = accentPalette == "system_dynamic" &&
        !syncAccentWithStrip &&
        Build.VERSION.SDK_INT >= Build.VERSION_CODES.S

    val baseScheme: ColorScheme = if (useSystemDynamic) {
        val dyn = if (isDark) dynamicDarkColorScheme(context) else dynamicLightColorScheme(context)
        if (isAmoled) {
            dyn.copy(
                background = Color.Black,
                onBackground = Color(0xFFF5F5F5),
                surface = Color.Black,
                onSurface = Color(0xFFF5F5F5),
                surfaceContainerLowest = Color.Black,
                surfaceContainerLow = Color(0xFF101010),
                surfaceContainer = Color(0xFF161616),
                surfaceContainerHigh = Color(0xFF202020),
                surfaceContainerHighest = Color(0xFF2A2A2A),
            )
        } else dyn
    } else if (isMonochrome) {
        // 100% pure achromatic grayscale (R == G == B everywhere, zero blue/warm tint)
        when {
            !isDark -> lightColorScheme(
                primary = Color(0xFF111111),
                onPrimary = Color(0xFFFFFFFF),
                primaryContainer = Color(0xFFE2E2E2),
                onPrimaryContainer = Color(0xFF000000),
                secondary = Color(0xFF444444),
                onSecondary = Color(0xFFFFFFFF),
                secondaryContainer = Color(0xFFE6E6E6),
                onSecondaryContainer = Color(0xFF111111),
                background = Color(0xFFFFFFFF),
                onBackground = Color(0xFF0A0A0A),
                surface = Color(0xFFFFFFFF),
                onSurface = Color(0xFF0A0A0A),
                surfaceVariant = Color(0xFFEDEDED),
                onSurfaceVariant = Color(0xFF555555),
                surfaceContainerLowest = Color(0xFFFFFFFF),
                surfaceContainerLow = Color(0xFFF7F7F7),
                surfaceContainer = Color(0xFFF0F0F0),
                surfaceContainerHigh = Color(0xFFE5E5E5),
                surfaceContainerHighest = Color(0xFFDADADA),
                outline = Color(0xFFBDBDBD),
            )
            isAmoled -> darkColorScheme(
                primary = Color(0xFFFFFFFF),
                onPrimary = Color(0xFF000000),
                primaryContainer = Color(0xFF2A2A2A),
                onPrimaryContainer = Color(0xFFFFFFFF),
                secondary = Color(0xFFBDBDBD),
                onSecondary = Color(0xFF000000),
                secondaryContainer = Color(0xFF242424),
                onSecondaryContainer = Color(0xFFF2F2F2),
                background = Color(0xFF000000),
                onBackground = Color(0xFFFFFFFF),
                surface = Color(0xFF000000),
                onSurface = Color(0xFFFFFFFF),
                surfaceVariant = Color(0xFF1A1A1A),
                onSurfaceVariant = Color(0xFFA8A8A8),
                surfaceContainerLowest = Color(0xFF000000),
                surfaceContainerLow = Color(0xFF101010),
                surfaceContainer = Color(0xFF171717),
                surfaceContainerHigh = Color(0xFF222222),
                surfaceContainerHighest = Color(0xFF2C2C2C),
                outline = Color(0xFF3A3A3A),
            )
            else -> darkColorScheme(
                primary = Color(0xFFFFFFFF),
                onPrimary = Color(0xFF000000),
                primaryContainer = Color(0xFF303030),
                onPrimaryContainer = Color(0xFFFFFFFF),
                secondary = Color(0xFFC2C2C2),
                onSecondary = Color(0xFF000000),
                secondaryContainer = Color(0xFF282828),
                onSecondaryContainer = Color(0xFFF5F5F5),
                background = Color(0xFF0F0F0F),
                onBackground = Color(0xFFF5F5F5),
                surface = Color(0xFF0F0F0F),
                onSurface = Color(0xFFF5F5F5),
                surfaceVariant = Color(0xFF222222),
                onSurfaceVariant = Color(0xFFA8A8A8),
                surfaceContainerLowest = Color(0xFF0A0A0A),
                surfaceContainerLow = Color(0xFF161616),
                surfaceContainer = Color(0xFF1C1C1C),
                surfaceContainerHigh = Color(0xFF262626),
                surfaceContainerHighest = Color(0xFF303030),
                outline = Color(0xFF3E3E3E),
            )
        }
    } else {
        val (basePrimary, baseSecondary) = paletteColors(accentPalette, isDark)
        val targetPrimary = if (syncAccentWithStrip) stripDominantColor else basePrimary
        val animatedPrimary by animateColorAsState(
            targetValue = targetPrimary,
            animationSpec = FlarisMotion.expressiveEffects(),
            label = "flarisPrimary"
        )

        // Neutral charcoal/graphite dark & AMOLED surfaces (NO blue cast!) with guaranteed high-contrast on* tokens
        when {
            !isDark -> lightColorScheme(
                primary = animatedPrimary,
                onPrimary = Color.White,
                primaryContainer = animatedPrimary.copy(alpha = 0.18f),
                onPrimaryContainer = Color(0xFF141414),
                secondary = baseSecondary,
                onSecondary = Color(0xFF141414),
                secondaryContainer = Color(0xFFEAEAEA),
                onSecondaryContainer = Color(0xFF141414),
                background = Color(0xFFF7F7F7),
                onBackground = Color(0xFF121212),
                surface = Color(0xFFF7F7F7),
                onSurface = Color(0xFF121212),
                surfaceVariant = Color(0xFFEBEBEB),
                onSurfaceVariant = Color(0xFF525252),
                surfaceContainerLowest = Color.White,
                surfaceContainerLow = Color(0xFFFAFAFA),
                surfaceContainer = Color(0xFFF1F1F1),
                surfaceContainerHigh = Color(0xFFE7E7E7),
                surfaceContainerHighest = Color(0xFFDEDEDE),
                outline = Color(0xFFC4C4C4),
            )
            isAmoled -> darkColorScheme(
                primary = animatedPrimary,
                onPrimary = Color(0xFF0A0A0A),
                primaryContainer = Color(0xFF28282C),
                onPrimaryContainer = Color(0xFFFFFFFF),
                secondary = baseSecondary,
                onSecondary = Color(0xFF0A0A0A),
                secondaryContainer = Color(0xFF232327),
                onSecondaryContainer = Color(0xFFF4F4F4),
                background = Color(0xFF000000),
                onBackground = Color(0xFFF5F5F5),
                surface = Color(0xFF000000),
                onSurface = Color(0xFFF5F5F5),
                surfaceVariant = Color(0xFF1A1A1D),
                onSurfaceVariant = Color(0xFFB0B0B5),
                surfaceContainerLowest = Color(0xFF000000),
                surfaceContainerLow = Color(0xFF101012),
                surfaceContainer = Color(0xFF17171A),
                surfaceContainerHigh = Color(0xFF222226),
                surfaceContainerHighest = Color(0xFF2C2C30),
                outline = Color(0xFF38383E),
            )
            else -> darkColorScheme(
                primary = animatedPrimary,
                onPrimary = Color(0xFF0A0A0A),
                primaryContainer = Color(0xFF2B2B30),
                onPrimaryContainer = Color(0xFFFFFFFF),
                secondary = baseSecondary,
                onSecondary = Color(0xFF0A0A0A),
                secondaryContainer = Color(0xFF252529),
                onSecondaryContainer = Color(0xFFF4F4F4),
                background = Color(0xFF101012),
                onBackground = Color(0xFFF4F4F4),
                surface = Color(0xFF101012),
                onSurface = Color(0xFFF4F4F4),
                surfaceVariant = Color(0xFF202024),
                onSurfaceVariant = Color(0xFFB0B0B5),
                surfaceContainerLowest = Color(0xFF0A0A0C),
                surfaceContainerLow = Color(0xFF161619),
                surfaceContainer = Color(0xFF1C1C20),
                surfaceContainerHigh = Color(0xFF26262B),
                surfaceContainerHighest = Color(0xFF303036),
                outline = Color(0xFF3C3C42),
            )
        }
    }

    val glowTarget = when {
        isMonochrome -> Color.Transparent
        syncAccentWithStrip -> stripDominantColor
        else -> baseScheme.primary
    }
    val animatedGlow by animateColorAsState(
        targetValue = glowTarget,
        animationSpec = FlarisMotion.expressiveEffects(),
        label = "flarisAmbientGlow"
    )

    val extended = FlarisExtendedColors(
        isDark = isDark,
        isAmoled = isAmoled,
        isMonochrome = isMonochrome,
        frostedEnabled = frostedGlassEnabled,
        ambientGlow = animatedGlow,
        accentSecondary = baseScheme.secondary,
    )

    CompositionLocalProvider(
        LocalFlarisColors provides extended,
        LocalContentColor provides baseScheme.onBackground,
    ) {
        MaterialTheme(
            colorScheme = baseScheme,
            typography = FlarisTypography,
            shapes = FlarisShapes,
            content = content
        )
    }
}
