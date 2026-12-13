// Masukaba - Copyright (C) 2026 KoolHippo LLC. Apache License 2.0.
package com.koolhippo.masukaba.ui

import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Shapes
import androidx.compose.material3.darkColorScheme
import androidx.compose.material3.lightColorScheme
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.ReadOnlyComposable
import androidx.compose.runtime.staticCompositionLocalOf
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.unit.dp

val Amber = Color(0xFFD9821A)
val Cream = Color(0xFFFBF1DC)
val LocalDark = staticCompositionLocalOf { false }

/** Text color. */
val Ink: Color @Composable @ReadOnlyComposable get() = if (LocalDark.current) Color(0xFFEDE8FF) else Color(0xFF2B2160)
/** Page background. */
val PaperBg: Color @Composable @ReadOnlyComposable get() = if (LocalDark.current) Color(0xFF15131F) else Color(0xFFFFFAF0)
/** Cards, bars. */
val CardBg: Color @Composable @ReadOnlyComposable get() = if (LocalDark.current) Color(0xFF221F30) else Color.White
val LineC: Color @Composable @ReadOnlyComposable get() = if (LocalDark.current) Color(0xFF3A3550) else Color(0xFFF0E4CC)
val OkGreen: Color @Composable @ReadOnlyComposable get() = if (LocalDark.current) Color(0xFF5CD68D) else Color(0xFF1F8A4C)
val Warn: Color @Composable @ReadOnlyComposable get() = if (LocalDark.current) Color(0xFFF5A35C) else Color(0xFFB45309)
/** Behind code previews: always light, because codes are judged against paper. */
val PreviewBg = Color(0xFFEEE9DF)

/** Warm light look, or a soft dark look. Code previews always sit on a light plate. */
@Composable
fun MasukabaTheme(dark: Boolean, content: @Composable () -> Unit) {
    val scheme = if (dark) {
        darkColorScheme(
            primary = Color(0xFFF0A040),
            onPrimary = Color(0xFF2B1A00),
            primaryContainer = Color(0xFF5A3A10),
            onPrimaryContainer = Color(0xFFFFE2BC),
            secondary = Color(0xFFCFC6FF),
            secondaryContainer = Color(0xFF3A3360),
            onSecondaryContainer = Color(0xFFEDE8FF),
            background = Color(0xFF15131F),
            surface = Color(0xFF15131F),
            surfaceContainer = Color(0xFF221F30),
            surfaceContainerLow = Color(0xFF221F30),
            surfaceContainerHigh = Color(0xFF2A2640),
            onSurface = Color(0xFFEDE8FF),
            onBackground = Color(0xFFEDE8FF),
            error = Color(0xFFF5A35C),
        )
    } else {
        lightColorScheme(
            primary = Amber,
            onPrimary = Color.White,
            primaryContainer = Color(0xFFFDE0B0),
            onPrimaryContainer = Color(0xFF2B2160),
            secondary = Color(0xFF2B2160),
            secondaryContainer = Cream,
            onSecondaryContainer = Color(0xFF2B2160),
            background = Color(0xFFFFFAF0),
            surface = Color(0xFFFFFAF0),
            surfaceContainer = Color.White,
            surfaceContainerLow = Color.White,
            onSurface = Color(0xFF2B2160),
            onBackground = Color(0xFF2B2160),
            error = Color(0xFFB45309),
        )
    }
    CompositionLocalProvider(LocalDark provides dark) {
        MaterialTheme(
            colorScheme = scheme,
            shapes = Shapes(
                small = RoundedCornerShape(12.dp),
                medium = RoundedCornerShape(16.dp),
                large = RoundedCornerShape(22.dp),
            ),
            content = content,
        )
    }
}
