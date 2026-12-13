package com.ishtiaque05.sekrets.ui.theme

import android.app.Activity
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Typography
import androidx.compose.material3.darkColorScheme
import androidx.compose.material3.lightColorScheme
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.Immutable
import androidx.compose.runtime.SideEffect
import androidx.compose.runtime.staticCompositionLocalOf
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.LocalView
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.sp
import androidx.core.view.WindowCompat
import com.ishtiaque05.sekrets.data.ThemeMode

// Sekrets brand & semantic palette (aligned with desktop sekrets-gui)
val DarkCharcoal = Color(0xFF14161B)
val DarkSurfaceElevated = Color(0xFF1B1E26)
val DarkSurfaceSubtle = Color(0xFF171A21)
val DarkSurfaceHigh = Color(0xFF222631)
val DarkBorderSubtle = Color(0xFF282D38)
val DarkBorderStrong = Color(0xFF353C4B)
val DarkText = Color(0xFFE7E8EC)
val DarkTextMuted = Color(0xFF9BA3B4)

val TealPrimary = Color(0xFF4FD6C0)
val TealOnPrimary = Color(0xFF0B1F1C)
val TealContainerDark = Color(0xFF163B36)
val TealOnContainerDark = Color(0xFFA2F3E4)
val CoralDanger = Color(0xFFF2685B)
val CoralContainerDark = Color(0xFF3C1C1B)
val CoralOnContainerDark = Color(0xFFFCA5A5)
val DarkSuccess = Color(0xFF6EE7A0)
val DarkWarning = Color(0xFFF5B041)
val DarkInfo = Color(0xFF60A5FA)
val DarkWeakOrange = Color(0xFFF59E0B)
val DarkStrongTeal = Color(0xFF2DD4BF)

val LightBg = Color(0xFFF6F8FB)
val LightSurface = Color(0xFFFFFFFF)
val LightSurfaceSubtle = Color(0xFFEEF2F7)
val LightSurfaceHigh = Color(0xFFE3E9F2)
val LightBorderSubtle = Color(0xFFD9E0EA)
val LightBorderStrong = Color(0xFFC2CCDA)
val LightText = Color(0xFF171C26)
val LightTextMuted = Color(0xFF525D70)

val LightTealPrimary = Color(0xFF0F8B79)
val LightTealContainer = Color(0xFFD2F5EE)
val LightTealOnContainer = Color(0xFF07443B)
val LightCoralDanger = Color(0xFFC93B31)
val LightCoralContainer = Color(0xFFFDE4E2)
val LightCoralOnContainer = Color(0xFF6E1A14)
val LightSuccess = Color(0xFF16804B)
val LightWarning = Color(0xFFB45309)
val LightInfo = Color(0xFF1D4ED8)
val LightWeakOrange = Color(0xFFC2410C)
val LightStrongTeal = Color(0xFF0D9488)

@Immutable
data class SekretsSemanticColors(
    val isDark: Boolean,
    val success: Color,
    val warning: Color,
    val info: Color,
    val danger: Color,
    val surfaceSubtle: Color,
    val surfaceElevated: Color,
    val borderSubtle: Color,
    val borderStrong: Color,
    val mutedText: Color,
    val weakOrange: Color,
    val strongTeal: Color,
) {
    fun strengthColor(score: Int): Color = when (score.coerceIn(0, 4)) {
        0 -> danger
        1 -> weakOrange
        2 -> warning
        3 -> strongTeal
        else -> success
    }

    fun healthScoreColor(score: Int): Color = when {
        score >= 80 -> success
        score >= 55 -> warning
        else -> danger
    }
}

val LocalSekretsColors = staticCompositionLocalOf {
    SekretsSemanticColors(
        isDark = true,
        success = DarkSuccess,
        warning = DarkWarning,
        info = DarkInfo,
        danger = CoralDanger,
        surfaceSubtle = DarkSurfaceSubtle,
        surfaceElevated = DarkSurfaceElevated,
        borderSubtle = DarkBorderSubtle,
        borderStrong = DarkBorderStrong,
        mutedText = DarkTextMuted,
        weakOrange = DarkWeakOrange,
        strongTeal = DarkStrongTeal,
    )
}

private val SekretsDarkColorScheme = darkColorScheme(
    primary = TealPrimary,
    onPrimary = TealOnPrimary,
    primaryContainer = TealContainerDark,
    onPrimaryContainer = TealOnContainerDark,
    secondary = DarkInfo,
    onSecondary = Color(0xFF0C192C),
    secondaryContainer = Color(0xFF1A2D4A),
    onSecondaryContainer = Color(0xFFBFDBFE),
    tertiary = DarkWarning,
    onTertiary = Color(0xFF231600),
    background = DarkCharcoal,
    onBackground = DarkText,
    surface = DarkSurfaceElevated,
    onSurface = DarkText,
    surfaceVariant = DarkSurfaceHigh,
    onSurfaceVariant = DarkTextMuted,
    surfaceContainerLowest = DarkCharcoal,
    surfaceContainerLow = DarkSurfaceSubtle,
    surfaceContainer = DarkSurfaceElevated,
    surfaceContainerHigh = DarkSurfaceHigh,
    outline = DarkBorderSubtle,
    outlineVariant = DarkBorderStrong,
    error = CoralDanger,
    onError = Color.White,
    errorContainer = CoralContainerDark,
    onErrorContainer = CoralOnContainerDark,
)

private val SekretsLightColorScheme = lightColorScheme(
    primary = LightTealPrimary,
    onPrimary = Color.White,
    primaryContainer = LightTealContainer,
    onPrimaryContainer = LightTealOnContainer,
    secondary = LightInfo,
    onSecondary = Color.White,
    secondaryContainer = Color(0xFFDBEAFE),
    onSecondaryContainer = Color(0xFF1E3A8A),
    tertiary = LightWarning,
    onTertiary = Color.White,
    background = LightBg,
    onBackground = LightText,
    surface = LightSurface,
    onSurface = LightText,
    surfaceVariant = LightSurfaceSubtle,
    onSurfaceVariant = LightTextMuted,
    surfaceContainerLowest = LightSurface,
    surfaceContainerLow = LightBg,
    surfaceContainer = LightSurfaceSubtle,
    surfaceContainerHigh = LightSurfaceHigh,
    outline = LightBorderSubtle,
    outlineVariant = LightBorderStrong,
    error = LightCoralDanger,
    onError = Color.White,
    errorContainer = LightCoralContainer,
    onErrorContainer = LightCoralOnContainer,
)

private val SekretsTypography = Typography(
    headlineSmall = TextStyle(
        fontSize = 23.sp,
        fontWeight = FontWeight.SemiBold,
        letterSpacing = (-0.2).sp,
    ),
    titleLarge = TextStyle(
        fontSize = 19.sp,
        fontWeight = FontWeight.SemiBold,
    ),
    titleMedium = TextStyle(
        fontSize = 16.sp,
        fontWeight = FontWeight.SemiBold,
    ),
    bodyLarge = TextStyle(
        fontSize = 15.sp,
        fontWeight = FontWeight.Normal,
    ),
    bodyMedium = TextStyle(
        fontSize = 14.sp,
        fontWeight = FontWeight.Normal,
    ),
    bodySmall = TextStyle(
        fontSize = 12.sp,
        fontWeight = FontWeight.Normal,
    ),
    labelMedium = TextStyle(
        fontSize = 12.sp,
        fontWeight = FontWeight.Medium,
    ),
    labelSmall = TextStyle(
        fontSize = 11.sp,
        fontWeight = FontWeight.Medium,
    ),
)

val MonospaceFont = FontFamily.Monospace

object SekretsTheme {
    val colors: SekretsSemanticColors
        @Composable
        get() = LocalSekretsColors.current
}

@Composable
fun SekretsTheme(
    themeMode: ThemeMode,
    content: @Composable () -> Unit,
) {
    val darkTheme = themeMode == ThemeMode.DARK
    val colorScheme = if (darkTheme) SekretsDarkColorScheme else SekretsLightColorScheme
    val semanticColors = if (darkTheme) {
        SekretsSemanticColors(
            isDark = true,
            success = DarkSuccess,
            warning = DarkWarning,
            info = DarkInfo,
            danger = CoralDanger,
            surfaceSubtle = DarkSurfaceSubtle,
            surfaceElevated = DarkSurfaceElevated,
            borderSubtle = DarkBorderSubtle,
            borderStrong = DarkBorderStrong,
            mutedText = DarkTextMuted,
            weakOrange = DarkWeakOrange,
            strongTeal = DarkStrongTeal,
        )
    } else {
        SekretsSemanticColors(
            isDark = false,
            success = LightSuccess,
            warning = LightWarning,
            info = LightInfo,
            danger = LightCoralDanger,
            surfaceSubtle = LightSurfaceSubtle,
            surfaceElevated = LightSurface,
            borderSubtle = LightBorderSubtle,
            borderStrong = LightBorderStrong,
            mutedText = LightTextMuted,
            weakOrange = LightWeakOrange,
            strongTeal = LightStrongTeal,
        )
    }

    val view = LocalView.current
    if (!view.isInEditMode) {
        SideEffect {
            val window = (view.context as? Activity)?.window ?: return@SideEffect
            val insetsController = WindowCompat.getInsetsController(window, view)
            insetsController.isAppearanceLightStatusBars = !darkTheme
            insetsController.isAppearanceLightNavigationBars = !darkTheme
        }
    }

    CompositionLocalProvider(LocalSekretsColors provides semanticColors) {
        MaterialTheme(
            colorScheme = colorScheme,
            typography = SekretsTypography,
            content = content,
        )
    }
}
