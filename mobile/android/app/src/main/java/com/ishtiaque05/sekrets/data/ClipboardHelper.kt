package com.ishtiaque05.sekrets.data

import android.content.ClipData
import android.content.ClipDescription
import android.content.ClipboardManager
import android.content.Context
import android.os.Build
import android.os.PersistableBundle

/**
 * Clipboard integration with Android 13+ (`EXTRA_IS_SENSITIVE`) protection and conditional
 * clearing so unrelated user clipboard data is never overwritten.
 */
class ClipboardHelper(context: Context) {

    private val clipboard =
        context.applicationContext.getSystemService(Context.CLIPBOARD_SERVICE) as ClipboardManager

    fun copyText(label: String, value: String, sensitive: Boolean) {
        val clip = ClipData.newPlainText(
            if (sensitive) SENSITIVE_CLIP_LABEL else label,
            value,
        )
        if (sensitive && Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU) {
            clip.description.extras = PersistableBundle().apply {
                putBoolean(ClipDescription.EXTRA_IS_SENSITIVE, true)
            }
        }
        clipboard.setPrimaryClip(clip)
    }

    /**
     * Clears the clipboard only if it still contains [expectedSecret] (or if the active clip
     * still carries Sekrets' private label while backgrounded when Android blocks reading text).
     * Returns `true` if a clear attempt was executed, or `false` if the user already replaced
     * the clipboard with other data or if clipboard state couldn't be verified while backgrounded.
     */
    fun clearIfUnchanged(expectedSecret: String): Boolean {
        val primaryClip = runCatching { clipboard.primaryClip }.getOrNull()
        if (primaryClip != null) {
            val currentText = if (primaryClip.itemCount > 0) {
                primaryClip.getItemAt(0).text?.toString()
            } else {
                null
            }
            if (currentText != expectedSecret) {
                return false
            }
            clearNow()
            return true
        }

        val currentLabel = runCatching { clipboard.primaryClipDescription?.label?.toString() }
            .getOrNull()
        if (currentLabel == SENSITIVE_CLIP_LABEL) {
            clearNow()
            return true
        }
        return false
    }

    fun clearNow() {
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.P) {
            clipboard.clearPrimaryClip()
        } else {
            clipboard.setPrimaryClip(ClipData.newPlainText("", ""))
        }
    }

    companion object {
        const val SENSITIVE_CLIP_LABEL = "Sekrets secret"
    }
}
