package com.ishtiaque05.sekrets.data

import android.content.Context
import android.content.SharedPreferences
import androidx.security.crypto.EncryptedSharedPreferences
import androidx.security.crypto.MasterKey

enum class ThemeMode {
    DARK,
    LIGHT,
    ;

    fun toggle(): ThemeMode = if (this == DARK) LIGHT else DARK
}

/**
 * Hardware-backed encrypted preferences for UI settings and biometric-wrapped vault key blob.
 */
class SecurityPrefs(context: Context) {

    private val appContext = context.applicationContext
    private val prefs: SharedPreferences = createEncryptedPrefs(appContext)

    fun getThemeMode(): ThemeMode {
        val raw = prefs.getString(KEY_THEME_MODE, ThemeMode.DARK.name)
        return runCatching { ThemeMode.valueOf(raw ?: ThemeMode.DARK.name) }
            .getOrDefault(ThemeMode.DARK)
    }

    fun setThemeMode(mode: ThemeMode) {
        prefs.edit().putString(KEY_THEME_MODE, mode.name).apply()
    }

    fun isBiometricEnabled(): Boolean =
        prefs.getBoolean(KEY_BIOMETRIC_ENABLED, false) &&
            !prefs.getString(KEY_BIOMETRIC_CIPHER_B64, null).isNullOrBlank() &&
            !prefs.getString(KEY_BIOMETRIC_IV_B64, null).isNullOrBlank()

    fun saveBiometricBlob(cipherB64: String, ivB64: String) {
        prefs.edit()
            .putBoolean(KEY_BIOMETRIC_ENABLED, true)
            .putString(KEY_BIOMETRIC_CIPHER_B64, cipherB64)
            .putString(KEY_BIOMETRIC_IV_B64, ivB64)
            .apply()
    }

    fun getBiometricBlob(): Pair<String, String>? {
        if (!prefs.getBoolean(KEY_BIOMETRIC_ENABLED, false)) return null
        val cipher = prefs.getString(KEY_BIOMETRIC_CIPHER_B64, null)
        val iv = prefs.getString(KEY_BIOMETRIC_IV_B64, null)
        if (cipher.isNullOrBlank() || iv.isNullOrBlank()) return null
        return cipher to iv
    }

    fun clearBiometricBlob() {
        prefs.edit()
            .putBoolean(KEY_BIOMETRIC_ENABLED, false)
            .remove(KEY_BIOMETRIC_CIPHER_B64)
            .remove(KEY_BIOMETRIC_IV_B64)
            .apply()
    }

    companion object {
        private const val PREFS_FILE_NAME = "sekrets_secure_prefs"
        private const val KEY_THEME_MODE = "theme_mode"
        private const val KEY_BIOMETRIC_ENABLED = "biometric_enabled"
        private const val KEY_BIOMETRIC_CIPHER_B64 = "biometric_cipher_b64"
        private const val KEY_BIOMETRIC_IV_B64 = "biometric_iv_b64"

        private fun createEncryptedPrefs(context: Context): SharedPreferences {
            return try {
                buildEncryptedPrefs(context)
            } catch (_: Exception) {
                // Recover cleanly if Keystore state was invalidated across backup/OS changes.
                context.deleteSharedPreferences(PREFS_FILE_NAME)
                buildEncryptedPrefs(context)
            }
        }

        private fun buildEncryptedPrefs(context: Context): SharedPreferences {
            val masterKey = MasterKey.Builder(context)
                .setKeyScheme(MasterKey.KeyScheme.AES256_GCM)
                .build()
            return EncryptedSharedPreferences.create(
                context,
                PREFS_FILE_NAME,
                masterKey,
                EncryptedSharedPreferences.PrefKeyEncryptionScheme.AES256_SIV,
                EncryptedSharedPreferences.PrefValueEncryptionScheme.AES256_GCM,
            )
        }
    }
}
