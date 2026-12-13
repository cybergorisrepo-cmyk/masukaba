// Masukaba - Copyright (C) 2026 KoolHippo LLC. Apache License 2.0.
package com.koolhippo.masukaba

import android.os.Bundle
import android.util.Log
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import androidx.core.splashscreen.SplashScreen.Companion.installSplashScreen
import com.koolhippo.masukaba.ui.MasukabaApp
import com.koolhippo.masukaba.ui.MasukabaTheme
import java.io.File

class MainActivity : ComponentActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        installSplashScreen()
        super.onCreate(savedInstanceState)
        installCrashLog(filesDir)
        enableEdgeToEdge()
        setContent { MasukabaTheme { MasukabaApp() } }
    }
}

/**
 * Keeps a short local crash note (app-private storage, never uploaded) so a person can
 * attach it to a feedback email if they want to. The system still closes the app.
 */
private fun installCrashLog(dir: File) {
    val previous = Thread.getDefaultUncaughtExceptionHandler()
    Thread.setDefaultUncaughtExceptionHandler { t, e ->
        runCatching {
            File(dir, "last-crash.txt").writeText("Masukaba ${BuildConfig.VERSION_NAME}\n${Log.getStackTraceString(e)}")
        }
        previous?.uncaughtException(t, e)
    }
}
