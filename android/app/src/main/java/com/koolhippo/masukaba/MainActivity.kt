// Masukaba - Copyright (C) 2026 KoolHippo LLC. Apache License 2.0.
package com.koolhippo.masukaba

import android.content.Intent
import android.net.Uri
import android.os.Build
import android.os.Bundle
import android.util.Log
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import androidx.core.splashscreen.SplashScreen.Companion.installSplashScreen
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import com.koolhippo.masukaba.ui.Incoming
import com.koolhippo.masukaba.ui.MasukabaApp
import java.io.File

class MainActivity : ComponentActivity() {
    private var incoming by mutableStateOf<Incoming?>(null)

    override fun onCreate(savedInstanceState: Bundle?) {
        installSplashScreen()
        super.onCreate(savedInstanceState)
        installCrashLog(filesDir)
        enableEdgeToEdge()
        if (savedInstanceState == null) incoming = intent.toIncoming()
        setContent { MasukabaApp(incoming) { incoming = null } }
    }

    override fun onNewIntent(intent: Intent) {
        super.onNewIntent(intent)
        intent.toIncoming()?.let { incoming = it }
    }
}

/**
 * Share-to-Masukaba (the phone's version of drag and drop): a picture is scanned,
 * a CSV or a list becomes a batch, a single line of text becomes a code.
 */
private fun Intent.toIncoming(): Incoming? {
    if (action != Intent.ACTION_SEND) return null
    val t = type ?: return null
    @Suppress("DEPRECATION")
    val stream = if (Build.VERSION.SDK_INT >= 33) getParcelableExtra(Intent.EXTRA_STREAM, Uri::class.java) else getParcelableExtra(Intent.EXTRA_STREAM) as? Uri
    return when {
        t.startsWith("image/") && stream != null -> Incoming.Picture(stream)
        stream != null && (t.contains("csv") || t.contains("comma-separated") || t.startsWith("text/")) -> Incoming.Csv(stream)
        t.startsWith("text/") -> getStringExtra(Intent.EXTRA_TEXT)?.take(200_000)?.let { Incoming.Text(it) }
        else -> null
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
