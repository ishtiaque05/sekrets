package com.ishtiaque05.sekrets.data

import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.sync.Mutex
import kotlinx.coroutines.sync.withLock
import kotlinx.coroutines.withContext
import uniffi.sekrets_ffi.FfiCredential
import uniffi.sekrets_ffi.FfiException
import uniffi.sekrets_ffi.FfiGeneratorOptions
import uniffi.sekrets_ffi.FfiHealthFilter
import uniffi.sekrets_ffi.FfiImportMode
import uniffi.sekrets_ffi.FfiImportSummary
import uniffi.sekrets_ffi.FfiPasswordAnalysis
import uniffi.sekrets_ffi.FfiVaultFormat
import uniffi.sekrets_ffi.FfiVaultHealth
import uniffi.sekrets_ffi.FfiVaultSession
import uniffi.sekrets_ffi.FfiVersionInfo
import uniffi.sekrets_ffi.analyzePasswordFfi
import uniffi.sekrets_ffi.createVault
import uniffi.sekrets_ffi.detectVaultFormat
import uniffi.sekrets_ffi.generatePasswordFfi
import uniffi.sekrets_ffi.importAsNewVaultFfi
import uniffi.sekrets_ffi.initStorageDir
import uniffi.sekrets_ffi.unlockVault
import uniffi.sekrets_ffi.vaultExists
import uniffi.sekrets_ffi.vaultFilePath

data class VaultSessionSnapshot(
    val vaultPath: String,
    val format: FfiVaultFormat,
    val needsCryptoUpgrade: Boolean,
    val needsMigration: Boolean,
    val totalCount: UInt,
    val health: FfiVaultHealth,
    val credentials: List<FfiCredential>,
)

/**
 * Thread-safe repository wrapping the UniFFI `sekrets_ffi` module on [Dispatchers.IO].
 *
 * All operations against the active [FfiVaultSession] are serialized through [sessionMutex]
 * so background saves, auto-lock teardown, and UI queries cannot race on the underlying
 * Rust session handle.
 */
class VaultRepository {

    private val sessionMutex = Mutex()
    private var activeSession: FfiVaultSession? = null
    private var cachedVaultPath: String = ""

    suspend fun initStorage(dataDir: String): String = withContext(Dispatchers.IO) {
        initStorageDir(dataDir)
        val path = vaultFilePath()
        cachedVaultPath = path
        path
    }

    suspend fun hasVault(): Boolean = withContext(Dispatchers.IO) {
        vaultExists()
    }

    suspend fun vaultPath(): String = withContext(Dispatchers.IO) {
        vaultFilePath().also { cachedVaultPath = it }
    }

    suspend fun detectFormat(path: String): FfiVaultFormat = withContext(Dispatchers.IO) {
        detectVaultFormat(path)
    }

    suspend fun analyzePassword(
        password: String,
        userInputs: List<String> = emptyList(),
    ): FfiPasswordAnalysis = withContext(Dispatchers.Default) {
        analyzePasswordFfi(password, userInputs)
    }

    suspend fun generatePassword(options: FfiGeneratorOptions): String =
        withContext(Dispatchers.Default) {
            generatePasswordFfi(options)
        }

    suspend fun createNewVault(masterPassword: String): VaultSessionSnapshot =
        withContext(Dispatchers.IO) {
            sessionMutex.withLock {
                val newSession = createVault(masterPassword)
                replaceSessionLocked(newSession)
                readSnapshotLocked(newSession, query = "", filter = FfiHealthFilter.ALL)
            }
        }

    suspend fun unlockExistingVault(masterPassword: String): VaultSessionSnapshot =
        withContext(Dispatchers.IO) {
            sessionMutex.withLock {
                val unlocked = unlockVault(masterPassword)
                replaceSessionLocked(unlocked)
                readSnapshotLocked(unlocked, query = "", filter = FfiHealthFilter.ALL)
            }
        }

    suspend fun verifyMasterPassword(masterPassword: String) = withContext(Dispatchers.IO) {
        unlockVault(masterPassword).close()
    }

    suspend fun importAsNewVault(
        importPath: String,
        importPassword: String,
    ): VaultSessionSnapshot = withContext(Dispatchers.IO) {
        sessionMutex.withLock {
            val imported = importAsNewVaultFfi(importPath, importPassword)
            replaceSessionLocked(imported)
            readSnapshotLocked(imported, query = "", filter = FfiHealthFilter.ALL)
        }
    }

    suspend fun refreshSnapshot(
        query: String,
        filter: FfiHealthFilter,
    ): VaultSessionSnapshot = withContext(Dispatchers.IO) {
        sessionMutex.withLock {
            val session = requireSessionLocked()
            readSnapshotLocked(session, query, filter)
        }
    }

    suspend fun getCredential(account: String, username: String): FfiCredential? =
        withContext(Dispatchers.IO) {
            sessionMutex.withLock {
                requireSessionLocked().getCredential(account, username)
            }
        }

    suspend fun upgradeToV2(
        query: String,
        filter: FfiHealthFilter,
    ): Pair<UInt?, VaultSessionSnapshot> = withContext(Dispatchers.IO) {
        sessionMutex.withLock {
            val session = requireSessionLocked()
            val backupSlot = session.upgradeToV2()
            backupSlot to readSnapshotLocked(session, query, filter)
        }
    }

    suspend fun addCredential(
        account: String,
        username: String,
        password: String,
        query: String,
        filter: FfiHealthFilter,
    ): VaultSessionSnapshot = withContext(Dispatchers.IO) {
        sessionMutex.withLock {
            val session = requireSessionLocked()
            session.addCredential(account, username, password)
            readSnapshotLocked(session, query, filter)
        }
    }

    suspend fun renameOrUpdateCredential(
        oldAccount: String,
        oldUsername: String,
        newAccount: String,
        newUsername: String,
        newPassword: String,
        query: String,
        filter: FfiHealthFilter,
    ): VaultSessionSnapshot = withContext(Dispatchers.IO) {
        sessionMutex.withLock {
            val session = requireSessionLocked()
            session.renameOrUpdateCredential(
                oldAccount = oldAccount,
                oldUsername = oldUsername,
                newAccount = newAccount,
                newUsername = newUsername,
                newPassword = newPassword,
            )
            readSnapshotLocked(session, query, filter)
        }
    }

    suspend fun deleteCredential(
        account: String,
        username: String,
        query: String,
        filter: FfiHealthFilter,
    ): VaultSessionSnapshot = withContext(Dispatchers.IO) {
        sessionMutex.withLock {
            val session = requireSessionLocked()
            session.deleteCredential(account, username)
            readSnapshotLocked(session, query, filter)
        }
    }

    suspend fun changeMasterPassword(newPassword: String) = withContext(Dispatchers.IO) {
        sessionMutex.withLock {
            requireSessionLocked().changeMasterPassword(newPassword)
        }
    }

    suspend fun listVersions(): List<FfiVersionInfo> = withContext(Dispatchers.IO) {
        sessionMutex.withLock {
            requireSessionLocked().listVersions()
        }
    }

    suspend fun switchVersion(
        number: UInt,
        versionPassword: String,
        query: String,
        filter: FfiHealthFilter,
    ): VaultSessionSnapshot = withContext(Dispatchers.IO) {
        sessionMutex.withLock {
            val session = requireSessionLocked()
            session.switchVersion(number, versionPassword)
            readSnapshotLocked(session, query, filter)
        }
    }

    suspend fun importIntoUnlocked(
        importPath: String,
        importPassword: String,
        mode: FfiImportMode,
        query: String,
        filter: FfiHealthFilter,
    ): Pair<FfiImportSummary, VaultSessionSnapshot> = withContext(Dispatchers.IO) {
        sessionMutex.withLock {
            val session = requireSessionLocked()
            val summary = session.importFile(importPath, importPassword, mode)
            summary to readSnapshotLocked(session, query, filter)
        }
    }

    suspend fun exportEncryptedCopy(destPath: String) = withContext(Dispatchers.IO) {
        sessionMutex.withLock {
            requireSessionLocked().exportEncryptedVaultCopy(destPath)
        }
    }

    suspend fun lock() = withContext(Dispatchers.IO) {
        sessionMutex.withLock {
            activeSession?.close()
            activeSession = null
        }
    }

    fun closeBlocking() {
        runCatching {
            activeSession?.close()
            activeSession = null
        }
    }

    private fun replaceSessionLocked(newSession: FfiVaultSession) {
        activeSession?.close()
        activeSession = newSession
    }

    private fun requireSessionLocked(): FfiVaultSession =
        activeSession ?: throw IllegalStateException("Vault is locked.")

    private fun readSnapshotLocked(
        session: FfiVaultSession,
        query: String,
        filter: FfiHealthFilter,
    ): VaultSessionSnapshot {
        val path = cachedVaultPath.ifBlank { vaultFilePath().also { cachedVaultPath = it } }
        return VaultSessionSnapshot(
            vaultPath = path,
            format = session.format(),
            needsCryptoUpgrade = session.needsCryptoUpgrade(),
            needsMigration = session.needsMigration(),
            totalCount = session.count(),
            health = session.healthSummary(),
            credentials = session.search(query, filter),
        )
    }

    companion object {
        fun formatError(error: Throwable): String = when (error) {
            is FfiException.WrongPassword ->
                "Incorrect master password (or the file contents have been altered)."
            is FfiException.FileNotFound ->
                if (error.path.isNotBlank()) {
                    "No vault or source file found at ${error.path}."
                } else {
                    "Vault or source file was not found."
                }
            is FfiException.Corrupt ->
                cleanMessage(error.detail, "The encrypted vault file is corrupt.")
            is FfiException.UnsupportedVersion ->
                "Unsupported vault format version v${error.version}. Please update Sekrets."
            is FfiException.AccountNotFound ->
                "No credentials found for '${error.account}'."
            is FfiException.AccountAlreadyExists ->
                "A credential already exists for '${error.account}' / '${error.username}'."
            is FfiException.AccountWithUsernameNotFound ->
                "No credential found for '${error.account}' / '${error.username}'."
            is FfiException.Validation ->
                cleanMessage(error.detail, "Please check the entered fields.")
            is FfiException.Io ->
                cleanMessage(error.detail, "Storage I/O error.")
            is FfiException ->
                cleanMessage(error.message, "Vault operation failed.")
            else ->
                error.message?.takeIf { it.isNotBlank() } ?: "Unexpected vault error."
        }

        private fun cleanMessage(raw: String?, fallback: String): String {
            if (raw.isNullOrBlank()) return fallback
            val trimmed = raw.trim()
            val stripped = when {
                trimmed.startsWith("detail=") -> trimmed.removePrefix("detail=").trim()
                trimmed.startsWith("msg=") -> trimmed.removePrefix("msg=").trim()
                trimmed.startsWith("message=") -> trimmed.removePrefix("message=").trim()
                else -> trimmed
            }
            return stripped.ifBlank { fallback }
        }
    }
}
