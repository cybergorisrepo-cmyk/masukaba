// Masukaba - Copyright (C) 2026 KoolHippo LLC. Apache License 2.0.
package com.koolhippo.masukaba.ui

import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Shapes
import androidx.compose.material3.lightColorScheme
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.runtime.Composable
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.unit.dp

val Amber = Color(0xFFD9821A)
val Ink = Color(0xFF2B2160)
val PaperBg = Color(0xFFFFFAF0)
val Cream = Color(0xFFFBF1DC)
val OkGreen = Color(0xFF1F8A4C)
val Warn = Color(0xFFB45309)

/** Always the warm light look: codes are judged against a light page, like on paper. */
@Composable
fun MasukabaTheme(content: @Composable () -> Unit) {
    MaterialTheme(
        colorScheme = lightColorScheme(
            primary = Amber,
            onPrimary = Color.White,
            primaryContainer = Color(0xFFFDE0B0),
            onPrimaryContainer = Ink,
            secondary = Ink,
            secondaryContainer = Cream,
            onSecondaryContainer = Ink,
            background = PaperBg,
            surface = PaperBg,
            surfaceContainer = Color.White,
            surfaceContainerLow = Color.White,
            onSurface = Ink,
            onBackground = Ink,
            error = Warn,
        ),
        shapes = Shapes(
            small = RoundedCornerShape(12.dp),
            medium = RoundedCornerShape(16.dp),
            large = RoundedCornerShape(22.dp),
        ),
        content = content,
    )
}
