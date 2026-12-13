package com.ishtiaque05.sekrets.data

import android.content.Context
import android.os.Build
import android.security.keystore.KeyGenParameterSpec
import android.security.keystore.KeyPermanentlyInvalidatedException
import android.security.keystore.KeyProperties
import android.util.Base64
import androidx.biometric.BiometricManager
import java.nio.charset.StandardCharsets
import java.security.KeyStore
import javax.crypto.Cipher
import javax.crypto.KeyGenerator
import javax.crypto.SecretKey
import javax.crypto.spec.GCMParameterSpec

/**
 * Hardware-backed Android Keystore AES-256-GCM wrapper bound to `BIOMETRIC_STRONG`
 * authentication via `BiometricPrompt.CryptoObject`.
 */
class BiometricCryptoManager(
    private val context: Context,
    private val prefs: SecurityPrefs,
) {

    fun isStrongBiometricAvailable(): Boolean {
        val status = BiometricManager.from(context)
            .canAuthenticate(BiometricManager.Authenticators.BIOMETRIC_STRONG)
        return status == BiometricManager.BIOMETRIC_SUCCESS
    }

    fun isBiometricUnlockEnabled(): Boolean =
        isStrongBiometricAvailable() && prefs.isBiometricEnabled()

    fun createEncryptCipher(): Cipher {
        deleteKey()
        val key = generateKey()
        return Cipher.getInstance(TRANSFORMATION).apply {
            init(Cipher.ENCRYPT_MODE, key)
        }
    }

    fun createDecryptCipher(): Cipher? {
        val (_, ivB64) = prefs.getBiometricBlob() ?: return null
        val key = getExistingKey() ?: run {
            clearEnrollment()
            return null
        }
        val iv = runCatching { Base64.decode(ivB64, Base64.NO_WRAP) }.getOrNull() ?: run {
            clearEnrollment()
            return null
        }
        return try {
            Cipher.getInstance(TRANSFORMATION).apply {
                init(Cipher.DECRYPT_MODE, key, GCMParameterSpec(GCM_TAG_BITS, iv))
            }
        } catch (_: KeyPermanentlyInvalidatedException) {
            clearEnrollment()
            null
        } catch (_: Exception) {
            clearEnrollment()
            null
        }
    }

    fun encryptAndStorePassword(cipher: Cipher, masterPassword: String) {
        val plaintext = masterPassword.toByteArray(StandardCharsets.UTF_8)
        try {
            val encrypted = cipher.doFinal(plaintext)
            val iv = cipher.iv
            prefs.saveBiometricBlob(
                cipherB64 = Base64.encodeToString(encrypted, Base64.NO_WRAP),
                ivB64 = Base64.encodeToString(iv, Base64.NO_WRAP),
            )
        } finally {
            plaintext.fill(0)
        }
    }

    fun decryptStoredPassword(cipher: Cipher): String? {
        val (cipherB64, _) = prefs.getBiometricBlob() ?: return null
        val ciphertext = Base64.decode(cipherB64, Base64.NO_WRAP)
        val plaintext = cipher.doFinal(ciphertext)
        return try {
            String(plaintext, StandardCharsets.UTF_8)
        } finally {
            plaintext.fill(0)
        }
    }

    fun clearEnrollment() {
        prefs.clearBiometricBlob()
        deleteKey()
    }

    private fun getExistingKey(): SecretKey? {
        val ks = KeyStore.getInstance(KEYSTORE_PROVIDER).apply { load(null) }
        return ks.getKey(KEY_ALIAS, null) as? SecretKey
    }

    private fun deleteKey() {
        runCatching {
            val ks = KeyStore.getInstance(KEYSTORE_PROVIDER).apply { load(null) }
            if (ks.containsAlias(KEY_ALIAS)) {
                ks.deleteEntry(KEY_ALIAS)
            }
        }
    }

    private fun generateKey(): SecretKey {
        val generator = KeyGenerator.getInstance(
            KeyProperties.KEY_ALGORITHM_AES,
            KEYSTORE_PROVIDER,
        )
        val builder = KeyGenParameterSpec.Builder(
            KEY_ALIAS,
            KeyProperties.PURPOSE_ENCRYPT or KeyProperties.PURPOSE_DECRYPT,
        )
            .setBlockModes(KeyProperties.BLOCK_MODE_GCM)
            .setEncryptionPaddings(KeyProperties.ENCRYPTION_PADDING_NONE)
            .setKeySize(256)
            .setUserAuthenticationRequired(true)
            .setInvalidatedByBiometricEnrollment(true)

        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.R) {
            builder.setUserAuthenticationParameters(0, KeyProperties.AUTH_BIOMETRIC_STRONG)
        } else {
            @Suppress("DEPRECATION")
            builder.setUserAuthenticationValidityDurationSeconds(-1)
        }

        generator.init(builder.build())
        return generator.generateKey()
    }

    companion object {
        private const val KEYSTORE_PROVIDER = "AndroidKeyStore"
        private const val KEY_ALIAS = "sekrets_biometric_unlock_key"
        private const val TRANSFORMATION =
            "${KeyProperties.KEY_ALGORITHM_AES}/${KeyProperties.BLOCK_MODE_GCM}/${KeyProperties.ENCRYPTION_PADDING_NONE}"
        private const val GCM_TAG_BITS = 128
    }
}
