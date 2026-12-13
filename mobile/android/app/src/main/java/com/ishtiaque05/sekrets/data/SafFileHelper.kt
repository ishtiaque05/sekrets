package com.ishtiaque05.sekrets.data

import android.content.Context
import android.net.Uri
import android.provider.OpenableColumns
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext
import java.io.File
import java.io.IOException
import java.util.UUID

/**
 * Bridges Android Storage Access Framework (`content://` [Uri]) with file-path-based
 * Rust UniFFI import/export APIs while ensuring temporary staging files are cleaned up.
 */
object SafFileHelper {

    private const val MAX_IMPORT_BYTES = 64L * 1024L * 1024L // 64 MiB safety limit

    suspend fun copyUriToTempFile(
        context: Context,
        uri: Uri,
        prefix: String = "sekrets_import_",
    ): File = withContext(Dispatchers.IO) {
        val tempFile = File.createTempFile(prefix, ".enc", context.cacheDir)
        try {
            val resolver = context.contentResolver
            val input = resolver.openInputStream(uri)
                ?: throw IOException("Unable to open selected file.")
            input.use { stream ->
                tempFile.outputStream().use { out ->
                    val buffer = ByteArray(8192)
                    var total = 0L
                    while (true) {
                        val read = stream.read(buffer)
                        if (read < 0) break
                        total += read
                        if (total > MAX_IMPORT_BYTES) {
                            throw IOException("Selected file exceeds the 64 MiB limit.")
                        }
                        out.write(buffer, 0, read)
                    }
                    out.flush()
                }
            }
            if (tempFile.length() == 0L) {
                throw IOException("Selected file is empty.")
            }
            tempFile
        } catch (t: Throwable) {
            tempFile.delete()
            throw t
        }
    }

    fun createTempExportFile(context: Context): File =
        File(context.cacheDir, "sekrets_export_${UUID.randomUUID()}.enc")

    suspend fun copyFileToUri(
        context: Context,
        sourceFile: File,
        destUri: Uri,
    ) = withContext(Dispatchers.IO) {
        val output = context.contentResolver.openOutputStream(destUri, "wt")
            ?: throw IOException("Unable to open destination location for writing.")
        output.use { out ->
            sourceFile.inputStream().use { input ->
                input.copyTo(out)
            }
            out.flush()
        }
    }

    fun resolveDisplayName(context: Context, uri: Uri): String {
        val queried = runCatching {
            context.contentResolver.query(
                uri,
                arrayOf(OpenableColumns.DISPLAY_NAME),
                null,
                null,
                null,
            )?.use { cursor ->
                val idx = cursor.getColumnIndex(OpenableColumns.DISPLAY_NAME)
                if (idx >= 0 && cursor.moveToFirst()) cursor.getString(idx) else null
            }
        }.getOrNull()

        if (!queried.isNullOrBlank()) {
            return queried
        }
        return uri.lastPathSegment?.substringAfterLast('/')?.takeIf { it.isNotBlank() }
            ?: "sekrets.enc"
    }
}
