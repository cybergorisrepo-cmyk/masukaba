// The privacy promise, checked on every build: no internet, no tracking, no ads.
package com.koolhippo.masukaba

import org.junit.Assert.assertFalse
import org.junit.Test
import java.io.File

class ManifestTest {
    private val manifest = File("src/main/AndroidManifest.xml").readText()
    private val gradle = File("build.gradle.kts").readText()

    @Test fun noInternetOrTrackingPermissions() {
        for (p in listOf("android.permission.INTERNET", "ACCESS_NETWORK_STATE", "AD_ID", "ACCESS_FINE_LOCATION", "READ_CONTACTS", "CAMERA")) {
            assertFalse("manifest must not ask for $p", manifest.contains(p))
        }
    }

    @Test fun noAdsOrAnalyticsLibraries() {
        for (lib in listOf("play-services-ads", "firebase", "analytics", "crashlytics", "facebook")) {
            assertFalse("no $lib", gradle.contains(lib))
        }
    }
}
