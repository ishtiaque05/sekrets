package com.ishtiaque05.sekrets.ui

import android.app.Application
import android.net.Uri
import android.os.SystemClock
import androidx.lifecycle.AndroidViewModel
import androidx.lifecycle.viewModelScope
import com.ishtiaque05.sekrets.data.BiometricCryptoManager
import com.ishtiaque05.sekrets.data.ClipboardHelper
import com.ishtiaque05.sekrets.data.SafFileHelper
import com.ishtiaque05.sekrets.data.SecurityPrefs
import com.ishtiaque05.sekrets.data.ThemeMode
import com.ishtiaque05.sekrets.data.VaultRepository
import com.ishtiaque05.sekrets.data.VaultSessionSnapshot
import kotlinx.coroutines.Job
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.MutableSharedFlow
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.SharedFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asSharedFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.update
import kotlinx.coroutines.isActive
import kotlinx.coroutines.launch
import uniffi.sekrets_ffi.FfiCredential
import uniffi.sekrets_ffi.FfiGeneratorOptions
import uniffi.sekrets_ffi.FfiHealthFilter
import uniffi.sekrets_ffi.FfiImportMode
import uniffi.sekrets_ffi.FfiPasswordAnalysis
import uniffi.sekrets_ffi.FfiVaultFormat
import uniffi.sekrets_ffi.FfiVaultHealth
import uniffi.sekrets_ffi.FfiVersionInfo
import java.io.File
import javax.crypto.Cipher

data class CredentialKey(
    val account: String,
    val username: String,
)

enum class CopyTargetKind {
    USERNAME,
    PASSWORD,
    HISTORY,
}

data class CopyFeedback(
    val kind: CopyTargetKind,
    val historyIndex: Int = -1,
)

sealed interface UnlockedSubview {
    data object Browse : UnlockedSubview

    data class Edit(
        val isEdit: Boolean,
        val originalKey: CredentialKey? = null,
        val account: String = "",
        val username: String = "",
        val password: String = "",
        val showPassword: Boolean = false,
        val generator: FfiGeneratorOptions = defaultGeneratorOptions(),
        val passwordAnalysis: FfiPasswordAnalysis? = null,
        val isSaving: Boolean = false,
        val error: String? = null,
    ) : UnlockedSubview

    data class ChangeMasterPassword(
        val newPassword: String = "",
        val confirmPassword: String = "",
        val showNew: Boolean = false,
        val showConfirm: Boolean = false,
        val passwordAnalysis: FfiPasswordAnalysis? = null,
        val isUpdating: Boolean = false,
        val error: String? = null,
    ) : UnlockedSubview

    data class Versions(
        val versions: List<FfiVersionInfo> = emptyList(),
        val selectedVersion: UInt? = null,
        val versionPassword: String = "",
        val showPassword: Boolean = false,
        val isLoading: Boolean = true,
        val isRestoring: Boolean = false,
        val error: String? = null,
    ) : UnlockedSubview

    data class Import(
        val pickedUri: Uri? = null,
        val pickedDisplayName: String = "",
        val detectedFormat: FfiVaultFormat? = null,
        val password: String = "",
        val showPassword: Boolean = false,
        val mode: FfiImportMode = FfiImportMode.MERGE,
        val isImporting: Boolean = false,
        val error: String? = null,
    ) : UnlockedSubview

    data class Settings(
        val isExporting: Boolean = false,
    ) : UnlockedSubview
}

sealed interface AppScreen {
    data object Locating : AppScreen

    data class NoVaultFound(
        val vaultPath: String,
        val password: String = "",
        val confirm: String = "",
        val showPassword: Boolean = false,
        val showConfirm: Boolean = false,
        val passwordAnalysis: FfiPasswordAnalysis? = null,
        val error: String? = null,
        val isCreating: Boolean = false,
    ) : AppScreen

    data class Locked(
        val vaultPath: String,
        val password: String = "",
        val showPassword: Boolean = false,
        val error: String? = null,
        val notice: String? = null,
        val isUnlocking: Boolean = false,
    ) : AppScreen

    data class ImportBeforeUnlock(
        val returnToExistingVault: Boolean,
        val vaultPath: String,
        val pickedUri: Uri? = null,
        val pickedDisplayName: String = "",
        val detectedFormat: FfiVaultFormat? = null,
        val password: String = "",
        val showPassword: Boolean = false,
        val error: String? = null,
        val isImporting: Boolean = false,
    ) : AppScreen

    data class MigrationPrompt(
        val vaultPath: String,
        val format: FfiVaultFormat,
        val needsCryptoUpgrade: Boolean,
        val needsMigration: Boolean,
        val isMigrating: Boolean = false,
        val error: String? = null,
    ) : AppScreen

    data class Unlocked(
        val vaultPath: String,
        val format: FfiVaultFormat,
        val needsCryptoUpgrade: Boolean,
        val needsMigration: Boolean,
        val upgradeBannerDismissed: Boolean = false,
        val upgradeInProgress: Boolean = false,
        val health: FfiVaultHealth,
        val totalCount: UInt,
        val query: String = "",
        val filter: FfiHealthFilter = FfiHealthFilter.ALL,
        val credentials: List<FfiCredential> = emptyList(),
        val selectedKey: CredentialKey? = null,
        val selectedCredential: FfiCredential? = null,
        val passwordRevealed: Boolean = false,
        val revealedHistoryIndices: Set<Int> = emptySet(),
        val copyFeedback: CopyFeedback? = null,
        val subview: UnlockedSubview = UnlockedSubview.Browse,
    ) : AppScreen
}

data class BiometricEnrollDialogState(
    val password: String = "",
    val showPassword: Boolean = false,
    val error: String? = null,
    val verifying: Boolean = false,
)

data class AppUiState(
    val themeMode: ThemeMode = ThemeMode.DARK,
    val screen: AppScreen = AppScreen.Locating,
    val clipboardRemainingSeconds: Int? = null,
    val toastMessage: String? = null,
    val deleteConfirmKey: CredentialKey? = null,
    val deleteBusy: Boolean = false,
    val biometricAvailable: Boolean = false,
    val biometricEnabled: Boolean = false,
    val biometricEnrollDialog: BiometricEnrollDialogState? = null,
)

sealed interface BiometricPromptRequest {
    data class Unlock(val cipher: Cipher) : BiometricPromptRequest
    data class Enroll(val cipher: Cipher, val masterPassword: String) : BiometricPromptRequest
}

fun defaultGeneratorOptions(): FfiGeneratorOptions = FfiGeneratorOptions(
    length = 20u,
    upper = true,
    lower = true,
    digits = true,
    symbols = true,
)

class SekretsViewModel(application: Application) : AndroidViewModel(application) {

    private val repository = VaultRepository()
    private val prefs = SecurityPrefs(application)
    private val biometricCrypto = BiometricCryptoManager(application, prefs)
    private val clipboardHelper = ClipboardHelper(application)

    private val _uiState = MutableStateFlow(
        AppUiState(
            themeMode = prefs.getThemeMode(),
            biometricAvailable = biometricCrypto.isStrongBiometricAvailable(),
            biometricEnabled = biometricCrypto.isBiometricUnlockEnabled(),
        ),
    )
    val uiState: StateFlow<AppUiState> = _uiState.asStateFlow()

    private val _biometricRequests = MutableSharedFlow<BiometricPromptRequest>(extraBufferCapacity = 1)
    val biometricRequests: SharedFlow<BiometricPromptRequest> = _biometricRequests.asSharedFlow()

    private var lastActivityElapsedMs: Long = SystemClock.elapsedRealtime()
    private var idleTimerJob: Job? = null
    private var clipboardTimerJob: Job? = null
    private var copyFeedbackJob: Job? = null
    private var analysisJob: Job? = null
    private var pendingClipboardSecret: String? = null

    init {
        initializeStorage()
    }

    override fun onCleared() {
        idleTimerJob?.cancel()
        clipboardTimerJob?.cancel()
        copyFeedbackJob?.cancel()
        analysisJob?.cancel()
        repository.closeBlocking()
        super.onCleared()
    }

    private fun initializeStorage() {
        viewModelScope.launch {
            runCatching {
                val dir = getApplication<Application>().filesDir.absolutePath
                val path = repository.initStorage(dir)
                val exists = repository.hasVault()
                path to exists
            }.onSuccess { (path, exists) ->
                _uiState.update { state ->
                    state.copy(
                        screen = if (exists) {
                            AppScreen.Locked(vaultPath = path)
                        } else {
                            AppScreen.NoVaultFound(vaultPath = path)
                        },
                    )
                }
            }.onFailure { err ->
                _uiState.update { state ->
                    state.copy(
                        screen = AppScreen.NoVaultFound(
                            vaultPath = "",
                            error = VaultRepository.formatError(err),
                        ),
                    )
                }
            }
        }
    }

    fun recordUserInteraction() {
        lastActivityElapsedMs = SystemClock.elapsedRealtime()
    }

    fun onAppResumed() {
        _uiState.update {
            it.copy(
                biometricAvailable = biometricCrypto.isStrongBiometricAvailable(),
                biometricEnabled = biometricCrypto.isBiometricUnlockEnabled(),
            )
        }
        val active = _uiState.value.screen
        if (active is AppScreen.Unlocked || active is AppScreen.MigrationPrompt) {
            if (shouldAutoLock(lastActivityElapsedMs, SystemClock.elapsedRealtime())) {
                lockNow("Vault auto-locked after 5 minutes of inactivity.")
            }
        }
        pendingClipboardSecret?.let { secret ->
            if (clipboardHelper.clearIfUnchanged(secret)) {
                pendingClipboardSecret = null
                showToast("Clipboard cleared")
            }
        }
    }

    fun toggleTheme() {
        recordUserInteraction()
        val next = _uiState.value.themeMode.toggle()
        prefs.setThemeMode(next)
        _uiState.update { it.copy(themeMode = next) }
    }

    fun consumeToast() {
        _uiState.update { it.copy(toastMessage = null) }
    }

    private fun showToast(message: String) {
        _uiState.update { it.copy(toastMessage = message) }
    }

    // ── Create Vault ──────────────────────────────────────────────────────────

    fun onCreatePasswordChanged(value: String) {
        _uiState.update { state ->
            val current = state.screen as? AppScreen.NoVaultFound ?: return@update state
            if (current.isCreating) return@update state
            state.copy(screen = current.copy(password = value, error = null))
        }
        schedulePasswordAnalysis(value, emptyList()) { analysis ->
            _uiState.update { state ->
                val current = state.screen as? AppScreen.NoVaultFound ?: return@update state
                if (current.password != value) return@update state
                state.copy(screen = current.copy(passwordAnalysis = analysis))
            }
        }
    }

    fun onCreateConfirmChanged(value: String) {
        _uiState.update { state ->
            val current = state.screen as? AppScreen.NoVaultFound ?: return@update state
            if (current.isCreating) return@update state
            state.copy(screen = current.copy(confirm = value, error = null))
        }
    }

    fun toggleCreateShowPassword() {
        _uiState.update { state ->
            val current = state.screen as? AppScreen.NoVaultFound ?: return@update state
            state.copy(screen = current.copy(showPassword = !current.showPassword))
        }
    }

    fun toggleCreateShowConfirm() {
        _uiState.update { state ->
            val current = state.screen as? AppScreen.NoVaultFound ?: return@update state
            state.copy(screen = current.copy(showConfirm = !current.showConfirm))
        }
    }

    fun submitCreateVault() {
        val current = _uiState.value.screen as? AppScreen.NoVaultFound ?: return
        if (current.isCreating) return
        if (current.password.isEmpty()) {
            _uiState.update { it.copy(screen = current.copy(error = "Master password cannot be empty.")) }
            return
        }
        if (current.password != current.confirm) {
            _uiState.update { it.copy(screen = current.copy(error = "Passwords don't match.")) }
            return
        }

        _uiState.update { it.copy(screen = current.copy(isCreating = true, error = null)) }
        val pw = current.password
        viewModelScope.launch {
            runCatching { repository.createNewVault(pw) }
                .onSuccess { snapshot ->
                    enterSessionFromSnapshot(snapshot)
                    showToast("Vault created with Quantum-Hardened v2 encryption")
                }
                .onFailure { err ->
                    _uiState.update { state ->
                        val latest = state.screen as? AppScreen.NoVaultFound ?: return@update state
                        state.copy(
                            screen = latest.copy(
                                isCreating = false,
                                error = VaultRepository.formatError(err),
                            ),
                        )
                    }
                }
        }
    }

    // ── Unlock Vault & Biometric Unlock ───────────────────────────────────────

    fun onLockPasswordChanged(value: String) {
        _uiState.update { state ->
            val current = state.screen as? AppScreen.Locked ?: return@update state
            if (current.isUnlocking) return@update state
            state.copy(screen = current.copy(password = value, error = null))
        }
    }

    fun toggleLockShowPassword() {
        _uiState.update { state ->
            val current = state.screen as? AppScreen.Locked ?: return@update state
            state.copy(screen = current.copy(showPassword = !current.showPassword))
        }
    }

    fun submitUnlock() {
        val current = _uiState.value.screen as? AppScreen.Locked ?: return
        if (current.isUnlocking) return
        if (current.password.isEmpty()) {
            _uiState.update { it.copy(screen = current.copy(error = "Enter your master password.")) }
            return
        }

        _uiState.update { it.copy(screen = current.copy(isUnlocking = true, error = null, notice = null)) }
        val pw = current.password
        viewModelScope.launch {
            runCatching { repository.unlockExistingVault(pw) }
                .onSuccess { snapshot -> enterSessionFromSnapshot(snapshot) }
                .onFailure { err ->
                    _uiState.update { state ->
                        val latest = state.screen as? AppScreen.Locked ?: return@update state
                        state.copy(
                            screen = latest.copy(
                                isUnlocking = false,
                                error = VaultRepository.formatError(err),
                            ),
                        )
                    }
                }
        }
    }

    fun requestBiometricUnlock() {
        val current = _uiState.value.screen as? AppScreen.Locked ?: return
        if (current.isUnlocking || !biometricCrypto.isBiometricUnlockEnabled()) return

        val cipher = biometricCrypto.createDecryptCipher()
        if (cipher == null) {
            _uiState.update { state ->
                val latest = state.screen as? AppScreen.Locked ?: state.screen
                state.copy(
                    biometricEnabled = false,
                    screen = if (latest is AppScreen.Locked) {
                        latest.copy(error = "Biometric key was invalidated. Unlock with your master password and re-enable biometrics.")
                    } else {
                        latest
                    },
                )
            }
            return
        }
        _biometricRequests.tryEmit(BiometricPromptRequest.Unlock(cipher))
    }

    fun onBiometricUnlockSucceeded(cipher: Cipher) {
        val current = _uiState.value.screen as? AppScreen.Locked ?: return
        val recoveredPassword = runCatching { biometricCrypto.decryptStoredPassword(cipher) }.getOrNull()
        if (recoveredPassword.isNullOrEmpty()) {
            biometricCrypto.clearEnrollment()
            _uiState.update { state ->
                state.copy(
                    biometricEnabled = false,
                    screen = current.copy(error = "Biometric unlock failed. Enter your master password."),
                )
            }
            return
        }

        _uiState.update { it.copy(screen = current.copy(isUnlocking = true, error = null, notice = null)) }
        viewModelScope.launch {
            runCatching { repository.unlockExistingVault(recoveredPassword) }
                .onSuccess { snapshot -> enterSessionFromSnapshot(snapshot) }
                .onFailure { err ->
                    if (err is uniffi.sekrets_ffi.FfiException.WrongPassword) {
                        biometricCrypto.clearEnrollment()
                    }
                    _uiState.update { state ->
                        val latest = state.screen as? AppScreen.Locked ?: return@update state
                        state.copy(
                            biometricEnabled = biometricCrypto.isBiometricUnlockEnabled(),
                            screen = latest.copy(
                                isUnlocking = false,
                                error = VaultRepository.formatError(err),
                            ),
                        )
                    }
                }
        }
    }

    fun onBiometricAuthError(message: String) {
        _uiState.update { state ->
            when (val screen = state.screen) {
                is AppScreen.Locked -> state.copy(screen = screen.copy(error = message))
                else -> state.copy(toastMessage = message)
            }
        }
    }

    // ── Pre-Unlock & Unlocked Import ──────────────────────────────────────────

    fun navigateToImportBeforeUnlock() {
        val current = _uiState.value.screen
        val (existing, path) = when (current) {
            is AppScreen.Locked -> true to current.vaultPath
            is AppScreen.NoVaultFound -> false to current.vaultPath
            else -> return
        }
        _uiState.update {
            it.copy(
                screen = AppScreen.ImportBeforeUnlock(
                    returnToExistingVault = existing,
                    vaultPath = path,
                ),
            )
        }
    }

    fun onImportFilePicked(uri: Uri) {
        recordUserInteraction()
        val context = getApplication<Application>()
        val displayName = SafFileHelper.resolveDisplayName(context, uri)

        viewModelScope.launch {
            val detected = runCatching {
                val temp = SafFileHelper.copyUriToTempFile(context, uri, prefix = "sekrets_probe_")
                try {
                    repository.detectFormat(temp.absolutePath)
                } finally {
                    temp.delete()
                }
            }.getOrNull()

            _uiState.update { state ->
                when (val screen = state.screen) {
                    is AppScreen.ImportBeforeUnlock -> state.copy(
                        screen = screen.copy(
                            pickedUri = uri,
                            pickedDisplayName = displayName,
                            detectedFormat = detected,
                            error = null,
                        ),
                    )
                    is AppScreen.Unlocked -> {
                        val sub = screen.subview as? UnlockedSubview.Import ?: return@update state
                        state.copy(
                            screen = screen.copy(
                                subview = sub.copy(
                                    pickedUri = uri,
                                    pickedDisplayName = displayName,
                                    detectedFormat = detected,
                                    error = null,
                                ),
                            ),
                        )
                    }
                    else -> state
                }
            }
        }
    }

    fun onImportPasswordChanged(value: String) {
        recordUserInteraction()
        _uiState.update { state ->
            when (val screen = state.screen) {
                is AppScreen.ImportBeforeUnlock -> {
                    if (screen.isImporting) state
                    else state.copy(screen = screen.copy(password = value, error = null))
                }
                is AppScreen.Unlocked -> {
                    val sub = screen.subview as? UnlockedSubview.Import ?: return@update state
                    if (sub.isImporting) state
                    else state.copy(screen = screen.copy(subview = sub.copy(password = value, error = null)))
                }
                else -> state
            }
        }
    }

    fun toggleImportShowPassword() {
        recordUserInteraction()
        _uiState.update { state ->
            when (val screen = state.screen) {
                is AppScreen.ImportBeforeUnlock ->
                    state.copy(screen = screen.copy(showPassword = !screen.showPassword))
                is AppScreen.Unlocked -> {
                    val sub = screen.subview as? UnlockedSubview.Import ?: return@update state
                    state.copy(screen = screen.copy(subview = sub.copy(showPassword = !sub.showPassword)))
                }
                else -> state
            }
        }
    }

    fun onImportModeSelected(mode: FfiImportMode) {
        recordUserInteraction()
        _uiState.update { state ->
            val screen = state.screen as? AppScreen.Unlocked ?: return@update state
            val sub = screen.subview as? UnlockedSubview.Import ?: return@update state
            if (sub.isImporting) return@update state
            state.copy(screen = screen.copy(subview = sub.copy(mode = mode, error = null)))
        }
    }

    fun submitImport() {
        recordUserInteraction()
        when (val screen = _uiState.value.screen) {
            is AppScreen.ImportBeforeUnlock -> submitImportBeforeUnlock(screen)
            is AppScreen.Unlocked -> {
                val sub = screen.subview as? UnlockedSubview.Import ?: return
                submitImportUnlocked(screen, sub)
            }
            else -> Unit
        }
    }

    private fun submitImportBeforeUnlock(screen: AppScreen.ImportBeforeUnlock) {
        if (screen.isImporting) return
        val uri = screen.pickedUri
        if (uri == null) {
            _uiState.update { it.copy(screen = screen.copy(error = "Select a .enc vault file first.")) }
            return
        }
        if (screen.password.isEmpty()) {
            _uiState.update { it.copy(screen = screen.copy(error = "Enter the master password for this .enc file.")) }
            return
        }

        _uiState.update { it.copy(screen = screen.copy(isImporting = true, error = null)) }
        val context = getApplication<Application>()
        val pw = screen.password

        viewModelScope.launch {
            var tempFile: File? = null
            runCatching {
                tempFile = SafFileHelper.copyUriToTempFile(context, uri)
                repository.importAsNewVault(tempFile!!.absolutePath, pw)
            }.also {
                tempFile?.delete()
            }.onSuccess { snapshot ->
                biometricCrypto.clearEnrollment()
                _uiState.update { it.copy(biometricEnabled = false) }
                enterSessionFromSnapshot(snapshot)
                showToast("Imported ${snapshot.totalCount} credential(s) into your vault")
            }.onFailure { err ->
                _uiState.update { state ->
                    val latest = state.screen as? AppScreen.ImportBeforeUnlock ?: return@update state
                    state.copy(
                        screen = latest.copy(
                            isImporting = false,
                            error = VaultRepository.formatError(err),
                        ),
                    )
                }
            }
        }
    }

    private fun submitImportUnlocked(
        screen: AppScreen.Unlocked,
        sub: UnlockedSubview.Import,
    ) {
        if (sub.isImporting) return
        val uri = sub.pickedUri
        if (uri == null) {
            _uiState.update {
                it.copy(screen = screen.copy(subview = sub.copy(error = "Select a .enc vault file first.")))
            }
            return
        }
        if (sub.password.isEmpty()) {
            _uiState.update {
                it.copy(screen = screen.copy(subview = sub.copy(error = "Enter the master password for this .enc file.")))
            }
            return
        }

        _uiState.update {
            it.copy(screen = screen.copy(subview = sub.copy(isImporting = true, error = null)))
        }
        val context = getApplication<Application>()
        val pw = sub.password
        val mode = sub.mode
        val query = screen.query
        val filter = screen.filter

        viewModelScope.launch {
            var tempFile: File? = null
            runCatching {
                tempFile = SafFileHelper.copyUriToTempFile(context, uri)
                repository.importIntoUnlocked(tempFile!!.absolutePath, pw, mode, query, filter)
            }.also {
                tempFile?.delete()
            }.onSuccess { (summary, snapshot) ->
                applySnapshotToUnlocked(snapshot, returnToBrowse = true)
                val backupText = summary.backupSlot?.let { " (backup v$it)" } ?: ""
                val msg = when (mode) {
                    FfiImportMode.MERGE ->
                        "Imported ${summary.imported}, skipped ${summary.skippedExisting} existing$backupText"
                    FfiImportMode.REPLACE ->
                        "Replaced vault with ${summary.imported} credential(s)$backupText"
                }
                showToast(msg)
            }.onFailure { err ->
                _uiState.update { state ->
                    val latestScreen = state.screen as? AppScreen.Unlocked ?: return@update state
                    val latestSub = latestScreen.subview as? UnlockedSubview.Import ?: return@update state
                    state.copy(
                        screen = latestScreen.copy(
                            subview = latestSub.copy(
                                isImporting = false,
                                error = VaultRepository.formatError(err),
                            ),
                        ),
                    )
                }
            }
        }
    }

    fun cancelImport() {
        recordUserInteraction()
        when (val screen = _uiState.value.screen) {
            is AppScreen.ImportBeforeUnlock -> {
                if (screen.isImporting) return
                _uiState.update {
                    it.copy(
                        screen = if (screen.returnToExistingVault) {
                            AppScreen.Locked(vaultPath = screen.vaultPath)
                        } else {
                            AppScreen.NoVaultFound(vaultPath = screen.vaultPath)
                        },
                    )
                }
            }
            is AppScreen.Unlocked -> navigateToBrowse()
            else -> Unit
        }
    }

    // ── Session Entry, Migration & Upgrade ────────────────────────────────────

    private fun enterSessionFromSnapshot(snapshot: VaultSessionSnapshot) {
        lastActivityElapsedMs = SystemClock.elapsedRealtime()
        startIdleTimer()

        val nextScreen = if (snapshot.needsMigration) {
            AppScreen.MigrationPrompt(
                vaultPath = snapshot.vaultPath,
                format = snapshot.format,
                needsCryptoUpgrade = snapshot.needsCryptoUpgrade,
                needsMigration = snapshot.needsMigration,
            )
        } else {
            AppScreen.Unlocked(
                vaultPath = snapshot.vaultPath,
                format = snapshot.format,
                needsCryptoUpgrade = snapshot.needsCryptoUpgrade,
                needsMigration = snapshot.needsMigration,
                health = snapshot.health,
                totalCount = snapshot.totalCount,
                credentials = snapshot.credentials,
            )
        }

        _uiState.update { it.copy(screen = nextScreen) }
    }

    fun acceptMigrationPrompt() {
        recordUserInteraction()
        val current = _uiState.value.screen as? AppScreen.MigrationPrompt ?: return
        if (current.isMigrating) return

        _uiState.update { it.copy(screen = current.copy(isMigrating = true, error = null)) }
        viewModelScope.launch {
            runCatching { repository.upgradeToV2(query = "", filter = FfiHealthFilter.ALL) }
                .onSuccess { (slot, snapshot) ->
                    _uiState.update {
                        it.copy(
                            screen = AppScreen.Unlocked(
                                vaultPath = snapshot.vaultPath,
                                format = snapshot.format,
                                needsCryptoUpgrade = snapshot.needsCryptoUpgrade,
                                needsMigration = snapshot.needsMigration,
                                health = snapshot.health,
                                totalCount = snapshot.totalCount,
                                credentials = snapshot.credentials,
                            ),
                        )
                    }
                    val suffix = slot?.let { " (backup saved as v$it)" } ?: ""
                    showToast("Vault upgraded to Quantum-Hardened v2$suffix")
                }
                .onFailure { err ->
                    _uiState.update { state ->
                        val latest = state.screen as? AppScreen.MigrationPrompt ?: return@update state
                        state.copy(
                            screen = latest.copy(
                                isMigrating = false,
                                error = VaultRepository.formatError(err),
                            ),
                        )
                    }
                }
        }
    }

    fun declineMigrationPrompt() {
        recordUserInteraction()
        val current = _uiState.value.screen as? AppScreen.MigrationPrompt ?: return
        if (current.isMigrating) return
        viewModelScope.launch {
            runCatching { repository.refreshSnapshot(query = "", filter = FfiHealthFilter.ALL) }
                .onSuccess { snapshot ->
                    _uiState.update {
                        it.copy(
                            screen = AppScreen.Unlocked(
                                vaultPath = snapshot.vaultPath,
                                format = snapshot.format,
                                needsCryptoUpgrade = snapshot.needsCryptoUpgrade,
                                needsMigration = snapshot.needsMigration,
                                health = snapshot.health,
                                totalCount = snapshot.totalCount,
                                credentials = snapshot.credentials,
                            ),
                        )
                    }
                }
                .onFailure { err ->
                    _uiState.update {
                        it.copy(screen = current.copy(error = VaultRepository.formatError(err)))
                    }
                }
        }
    }

    fun upgradeToV2FromBanner() {
        recordUserInteraction()
        val current = _uiState.value.screen as? AppScreen.Unlocked ?: return
        if (current.upgradeInProgress) return

        _uiState.update { it.copy(screen = current.copy(upgradeInProgress = true)) }
        viewModelScope.launch {
            runCatching { repository.upgradeToV2(current.query, current.filter) }
                .onSuccess { (slot, snapshot) ->
                    applySnapshotToUnlocked(snapshot, returnToBrowse = false)
                    val suffix = slot?.let { " (backup saved as v$it)" } ?: ""
                    showToast("Upgraded to Quantum-Hardened v2$suffix")
                }
                .onFailure { err ->
                    _uiState.update { state ->
                        val latest = state.screen as? AppScreen.Unlocked ?: return@update state
                        state.copy(screen = latest.copy(upgradeInProgress = false))
                    }
                    showToast("Upgrade failed: ${VaultRepository.formatError(err)}")
                }
        }
    }

    fun dismissUpgradeBanner() {
        recordUserInteraction()
        _uiState.update { state ->
            val current = state.screen as? AppScreen.Unlocked ?: return@update state
            state.copy(screen = current.copy(upgradeBannerDismissed = true))
        }
    }

    fun lockNow(notice: String = "Vault locked.") {
        idleTimerJob?.cancel()
        idleTimerJob = null
        analysisJob?.cancel()
        val vaultPath = when (val s = _uiState.value.screen) {
            is AppScreen.Unlocked -> s.vaultPath
            is AppScreen.MigrationPrompt -> s.vaultPath
            is AppScreen.Locked -> s.vaultPath
            else -> null
        } ?: return

        _uiState.update {
            it.copy(
                screen = AppScreen.Locked(vaultPath = vaultPath, notice = notice),
                deleteConfirmKey = null,
                deleteBusy = false,
                biometricEnrollDialog = null,
            )
        }

        viewModelScope.launch {
            repository.lock()
        }
    }

    // ── Browse, Search & Detail ───────────────────────────────────────────────

    fun onSearchQueryChanged(query: String) {
        recordUserInteraction()
        val current = _uiState.value.screen as? AppScreen.Unlocked ?: return
        _uiState.update { it.copy(screen = current.copy(query = query)) }
        refreshFilteredCredentials(query, current.filter)
    }

    fun onHealthFilterSelected(filter: FfiHealthFilter) {
        recordUserInteraction()
        val current = _uiState.value.screen as? AppScreen.Unlocked ?: return
        _uiState.update { it.copy(screen = current.copy(filter = filter)) }
        refreshFilteredCredentials(current.query, filter)
    }

    fun resetFilters() {
        recordUserInteraction()
        val current = _uiState.value.screen as? AppScreen.Unlocked ?: return
        _uiState.update { it.copy(screen = current.copy(query = "", filter = FfiHealthFilter.ALL)) }
        refreshFilteredCredentials("", FfiHealthFilter.ALL)
    }

    private fun refreshFilteredCredentials(query: String, filter: FfiHealthFilter) {
        viewModelScope.launch {
            runCatching { repository.refreshSnapshot(query, filter) }
                .onSuccess { snapshot ->
                    applySnapshotToUnlocked(snapshot, returnToBrowse = false)
                }
        }
    }

    fun selectCredential(account: String, username: String) {
        recordUserInteraction()
        val key = CredentialKey(account, username)
        val current = _uiState.value.screen as? AppScreen.Unlocked ?: return
        val matched = current.credentials.firstOrNull {
            it.account == account && it.username == username
        }
        _uiState.update {
            it.copy(
                screen = current.copy(
                    selectedKey = key,
                    selectedCredential = matched,
                    passwordRevealed = false,
                    revealedHistoryIndices = emptySet(),
                    copyFeedback = null,
                    subview = UnlockedSubview.Browse,
                ),
            )
        }
        viewModelScope.launch {
            runCatching { repository.getCredential(account, username) }
                .onSuccess { fresh ->
                    _uiState.update { state ->
                        val latest = state.screen as? AppScreen.Unlocked ?: return@update state
                        if (latest.selectedKey != key) return@update state
                        state.copy(screen = latest.copy(selectedCredential = fresh))
                    }
                }
        }
    }

    fun clearSelectedCredential() {
        recordUserInteraction()
        _uiState.update { state ->
            val current = state.screen as? AppScreen.Unlocked ?: return@update state
            state.copy(
                screen = current.copy(
                    selectedKey = null,
                    selectedCredential = null,
                    passwordRevealed = false,
                    revealedHistoryIndices = emptySet(),
                    copyFeedback = null,
                ),
            )
        }
    }

    fun togglePasswordReveal() {
        recordUserInteraction()
        _uiState.update { state ->
            val current = state.screen as? AppScreen.Unlocked ?: return@update state
            state.copy(screen = current.copy(passwordRevealed = !current.passwordRevealed))
        }
    }

    fun toggleHistoryReveal(index: Int) {
        recordUserInteraction()
        _uiState.update { state ->
            val current = state.screen as? AppScreen.Unlocked ?: return@update state
            val updated = current.revealedHistoryIndices.toMutableSet().apply {
                if (!remove(index)) add(index)
            }
            state.copy(screen = current.copy(revealedHistoryIndices = updated))
        }
    }

    fun copyUsername(username: String) {
        recordUserInteraction()
        clipboardHelper.copyText("Sekrets username", username, sensitive = false)
        triggerCopyFeedback(CopyFeedback(CopyTargetKind.USERNAME))
        showToast("Username copied to clipboard")
    }

    fun copyPassword(password: String) {
        copySensitiveSecret(password, CopyFeedback(CopyTargetKind.PASSWORD))
    }

    fun copyHistoryPassword(index: Int, password: String) {
        copySensitiveSecret(password, CopyFeedback(CopyTargetKind.HISTORY, historyIndex = index))
    }

    private fun copySensitiveSecret(secret: String, feedback: CopyFeedback) {
        recordUserInteraction()
        clipboardHelper.copyText(ClipboardHelper.SENSITIVE_CLIP_LABEL, secret, sensitive = true)
        pendingClipboardSecret = secret
        triggerCopyFeedback(feedback)
        startClipboardCountdown(secret)
        showToast("Password copied — clipboard clears in ${CLIPBOARD_CLEAR_DELAY_SECONDS}s")
    }

    fun clearClipboardNow() {
        recordUserInteraction()
        clipboardTimerJob?.cancel()
        clipboardTimerJob = null
        pendingClipboardSecret = null
        clipboardHelper.clearNow()
        _uiState.update { it.copy(clipboardRemainingSeconds = null) }
        showToast("Clipboard cleared")
    }

    private fun triggerCopyFeedback(feedback: CopyFeedback) {
        copyFeedbackJob?.cancel()
        _uiState.update { state ->
            val current = state.screen as? AppScreen.Unlocked ?: return@update state
            state.copy(screen = current.copy(copyFeedback = feedback))
        }
        copyFeedbackJob = viewModelScope.launch {
            delay(2000L)
            _uiState.update { state ->
                val current = state.screen as? AppScreen.Unlocked ?: return@update state
                if (current.copyFeedback == feedback) {
                    state.copy(screen = current.copy(copyFeedback = null))
                } else {
                    state
                }
            }
        }
    }

    private fun startClipboardCountdown(secret: String) {
        clipboardTimerJob?.cancel()
        clipboardTimerJob = viewModelScope.launch {
            for (remaining in CLIPBOARD_CLEAR_DELAY_SECONDS downTo 1) {
                _uiState.update { it.copy(clipboardRemainingSeconds = remaining) }
                delay(1000L)
            }
            _uiState.update { it.copy(clipboardRemainingSeconds = null) }
            if (clipboardHelper.clearIfUnchanged(secret)) {
                pendingClipboardSecret = null
                showToast("Clipboard cleared")
            }
        }
    }

    // ── Subview Navigation ────────────────────────────────────────────────────

    fun navigateToBrowse() {
        recordUserInteraction()
        _uiState.update { state ->
            val current = state.screen as? AppScreen.Unlocked ?: return@update state
            state.copy(screen = current.copy(subview = UnlockedSubview.Browse))
        }
    }

    fun navigateToAddCredential() {
        recordUserInteraction()
        _uiState.update { state ->
            val current = state.screen as? AppScreen.Unlocked ?: return@update state
            state.copy(
                screen = current.copy(
                    subview = UnlockedSubview.Edit(isEdit = false),
                ),
            )
        }
    }

    fun navigateToEditCredential(account: String, username: String) {
        recordUserInteraction()
        val current = _uiState.value.screen as? AppScreen.Unlocked ?: return
        val existing = current.selectedCredential?.takeIf {
            it.account == account && it.username == username
        } ?: current.credentials.firstOrNull {
            it.account == account && it.username == username
        } ?: return

        val editState = UnlockedSubview.Edit(
            isEdit = true,
            originalKey = CredentialKey(account, username),
            account = existing.account,
            username = existing.username,
            password = existing.password,
            showPassword = false,
        )
        _uiState.update { it.copy(screen = current.copy(subview = editState)) }
        refreshEditPasswordAnalysis(existing.password, existing.account, existing.username)
    }

    fun navigateToChangeMasterPassword() {
        recordUserInteraction()
        _uiState.update { state ->
            val current = state.screen as? AppScreen.Unlocked ?: return@update state
            state.copy(screen = current.copy(subview = UnlockedSubview.ChangeMasterPassword()))
        }
    }

    fun navigateToImportUnlocked() {
        recordUserInteraction()
        _uiState.update { state ->
            val current = state.screen as? AppScreen.Unlocked ?: return@update state
            state.copy(screen = current.copy(subview = UnlockedSubview.Import()))
        }
    }

    fun navigateToVersions() {
        recordUserInteraction()
        val current = _uiState.value.screen as? AppScreen.Unlocked ?: return
        _uiState.update {
            it.copy(screen = current.copy(subview = UnlockedSubview.Versions(isLoading = true)))
        }
        viewModelScope.launch {
            runCatching { repository.listVersions() }
                .onSuccess { list ->
                    _uiState.update { state ->
                        val latest = state.screen as? AppScreen.Unlocked ?: return@update state
                        val sub = latest.subview as? UnlockedSubview.Versions ?: return@update state
                        state.copy(
                            screen = latest.copy(
                                subview = sub.copy(versions = list, isLoading = false, error = null),
                            ),
                        )
                    }
                }
                .onFailure { err ->
                    _uiState.update { state ->
                        val latest = state.screen as? AppScreen.Unlocked ?: return@update state
                        val sub = latest.subview as? UnlockedSubview.Versions ?: return@update state
                        state.copy(
                            screen = latest.copy(
                                subview = sub.copy(
                                    isLoading = false,
                                    error = VaultRepository.formatError(err),
                                ),
                            ),
                        )
                    }
                }
        }
    }

    fun navigateToSettings() {
        recordUserInteraction()
        _uiState.update { state ->
            val current = state.screen as? AppScreen.Unlocked ?: return@update state
            state.copy(screen = current.copy(subview = UnlockedSubview.Settings()))
        }
    }

    // ── Add / Edit Credential + Generator ─────────────────────────────────────

    fun onEditAccountChanged(value: String) {
        recordUserInteraction()
        val updated = updateEditSubview {
            if (isSaving) this else copy(account = value, error = null)
        } ?: return
        refreshEditPasswordAnalysis(updated.password, updated.account, updated.username)
    }

    fun onEditUsernameChanged(value: String) {
        recordUserInteraction()
        val updated = updateEditSubview {
            if (isSaving) this else copy(username = value, error = null)
        } ?: return
        refreshEditPasswordAnalysis(updated.password, updated.account, updated.username)
    }

    fun onEditPasswordChanged(value: String) {
        recordUserInteraction()
        val updated = updateEditSubview {
            if (isSaving) this else copy(password = value, error = null)
        } ?: return
        refreshEditPasswordAnalysis(updated.password, updated.account, updated.username)
    }

    fun toggleEditShowPassword() {
        recordUserInteraction()
        updateEditSubview { copy(showPassword = !showPassword) }
    }

    fun onGeneratorLengthChanged(length: Int) {
        recordUserInteraction()
        updateEditSubview {
            copy(generator = generator.copy(length = length.coerceIn(12, 64).toUInt()))
        }
    }

    fun onGeneratorOptionsChanged(
        upper: Boolean? = null,
        lower: Boolean? = null,
        digits: Boolean? = null,
        symbols: Boolean? = null,
    ) {
        recordUserInteraction()
        updateEditSubview {
            val next = generator.copy(
                upper = upper ?: generator.upper,
                lower = lower ?: generator.lower,
                digits = digits ?: generator.digits,
                symbols = symbols ?: generator.symbols,
            )
            // Keep at least one character set enabled
            if (!next.upper && !next.lower && !next.digits && !next.symbols) {
                this
            } else {
                copy(generator = next)
            }
        }
    }

    fun generatePassword() {
        recordUserInteraction()
        val current = _uiState.value.screen as? AppScreen.Unlocked ?: return
        val sub = current.subview as? UnlockedSubview.Edit ?: return
        if (sub.isSaving) return

        viewModelScope.launch {
            runCatching { repository.generatePassword(sub.generator) }
                .onSuccess { generated ->
                    val updated = updateEditSubview {
                        copy(password = generated, showPassword = true, error = null)
                    }
                    if (updated != null) {
                        refreshEditPasswordAnalysis(generated, updated.account, updated.username)
                    }
                }
        }
    }

    fun submitEditCredential() {
        recordUserInteraction()
        val current = _uiState.value.screen as? AppScreen.Unlocked ?: return
        val sub = current.subview as? UnlockedSubview.Edit ?: return
        if (sub.isSaving) return

        if (sub.account.trim().isEmpty()) {
            updateEditSubview { copy(error = "Account name cannot be empty.") }
            return
        }
        if (sub.username.trim().isEmpty()) {
            updateEditSubview { copy(error = "Username cannot be empty.") }
            return
        }
        if (sub.password.isEmpty()) {
            updateEditSubview { copy(error = "Password cannot be empty.") }
            return
        }

        updateEditSubview { copy(isSaving = true, error = null) }
        val newKey = CredentialKey(sub.account, sub.username)
        viewModelScope.launch {
            runCatching {
                val orig = sub.originalKey
                if (!sub.isEdit || orig == null) {
                    repository.addCredential(
                        account = sub.account,
                        username = sub.username,
                        password = sub.password,
                        query = current.query,
                        filter = current.filter,
                    )
                } else {
                    repository.renameOrUpdateCredential(
                        oldAccount = orig.account,
                        oldUsername = orig.username,
                        newAccount = sub.account,
                        newUsername = sub.username,
                        newPassword = sub.password,
                        query = current.query,
                        filter = current.filter,
                    )
                }
            }.onSuccess { snapshot ->
                applySnapshotToUnlocked(
                    snapshot = snapshot,
                    returnToBrowse = true,
                    overrideSelectedKey = newKey,
                )
                showToast(if (sub.isEdit) "Credential updated" else "Credential added")
            }.onFailure { err ->
                updateEditSubview {
                    copy(isSaving = false, error = VaultRepository.formatError(err))
                }
            }
        }
    }

    private fun refreshEditPasswordAnalysis(password: String, account: String, username: String) {
        schedulePasswordAnalysis(password, listOf(account, username)) { analysis ->
            updateEditSubview {
                if (this.password == password) copy(passwordAnalysis = analysis) else this
            }
        }
    }

    private inline fun updateEditSubview(
        transform: UnlockedSubview.Edit.() -> UnlockedSubview.Edit,
    ): UnlockedSubview.Edit? {
        var result: UnlockedSubview.Edit? = null
        _uiState.update { state ->
            val current = state.screen as? AppScreen.Unlocked ?: return@update state
            val sub = current.subview as? UnlockedSubview.Edit ?: return@update state
            val next = sub.transform()
            result = next
            state.copy(screen = current.copy(subview = next))
        }
        return result
    }

    // ── Delete Credential ─────────────────────────────────────────────────────

    fun requestDeleteCredential(account: String, username: String) {
        recordUserInteraction()
        _uiState.update {
            it.copy(deleteConfirmKey = CredentialKey(account, username), deleteBusy = false)
        }
    }

    fun dismissDeleteDialog() {
        recordUserInteraction()
        if (_uiState.value.deleteBusy) return
        _uiState.update { it.copy(deleteConfirmKey = null) }
    }

    fun confirmDeleteCredential() {
        recordUserInteraction()
        val key = _uiState.value.deleteConfirmKey ?: return
        val current = _uiState.value.screen as? AppScreen.Unlocked ?: return
        if (_uiState.value.deleteBusy) return

        _uiState.update { it.copy(deleteBusy = true) }
        viewModelScope.launch {
            runCatching {
                repository.deleteCredential(key.account, key.username, current.query, current.filter)
            }.onSuccess { snapshot ->
                _uiState.update { it.copy(deleteConfirmKey = null, deleteBusy = false) }
                applySnapshotToUnlocked(
                    snapshot = snapshot,
                    returnToBrowse = true,
                    clearSelectionIfMatching = key,
                )
                showToast("Credential deleted")
            }.onFailure { err ->
                _uiState.update { it.copy(deleteConfirmKey = null, deleteBusy = false) }
                showToast("Delete failed: ${VaultRepository.formatError(err)}")
            }
        }
    }

    // ── Change Master Password ────────────────────────────────────────────────

    fun onChangeMpNewChanged(value: String) {
        recordUserInteraction()
        _uiState.update { state ->
            val current = state.screen as? AppScreen.Unlocked ?: return@update state
            val sub = current.subview as? UnlockedSubview.ChangeMasterPassword ?: return@update state
            if (sub.isUpdating) return@update state
            state.copy(screen = current.copy(subview = sub.copy(newPassword = value, error = null)))
        }
        schedulePasswordAnalysis(value, emptyList()) { analysis ->
            _uiState.update { state ->
                val current = state.screen as? AppScreen.Unlocked ?: return@update state
                val sub = current.subview as? UnlockedSubview.ChangeMasterPassword ?: return@update state
                if (sub.newPassword != value) return@update state
                state.copy(screen = current.copy(subview = sub.copy(passwordAnalysis = analysis)))
            }
        }
    }

    fun onChangeMpConfirmChanged(value: String) {
        recordUserInteraction()
        _uiState.update { state ->
            val current = state.screen as? AppScreen.Unlocked ?: return@update state
            val sub = current.subview as? UnlockedSubview.ChangeMasterPassword ?: return@update state
            if (sub.isUpdating) return@update state
            state.copy(screen = current.copy(subview = sub.copy(confirmPassword = value, error = null)))
        }
    }

    fun toggleChangeMpShowNew() {
        recordUserInteraction()
        _uiState.update { state ->
            val current = state.screen as? AppScreen.Unlocked ?: return@update state
            val sub = current.subview as? UnlockedSubview.ChangeMasterPassword ?: return@update state
            state.copy(screen = current.copy(subview = sub.copy(showNew = !sub.showNew)))
        }
    }

    fun toggleChangeMpShowConfirm() {
        recordUserInteraction()
        _uiState.update { state ->
            val current = state.screen as? AppScreen.Unlocked ?: return@update state
            val sub = current.subview as? UnlockedSubview.ChangeMasterPassword ?: return@update state
            state.copy(screen = current.copy(subview = sub.copy(showConfirm = !sub.showConfirm)))
        }
    }

    fun submitChangeMasterPassword() {
        recordUserInteraction()
        val current = _uiState.value.screen as? AppScreen.Unlocked ?: return
        val sub = current.subview as? UnlockedSubview.ChangeMasterPassword ?: return
        if (sub.isUpdating) return

        if (sub.newPassword.isEmpty()) {
            _uiState.update {
                it.copy(screen = current.copy(subview = sub.copy(error = "New master password cannot be empty.")))
            }
            return
        }
        if (sub.newPassword != sub.confirmPassword) {
            _uiState.update {
                it.copy(screen = current.copy(subview = sub.copy(error = "Passwords don't match.")))
            }
            return
        }

        _uiState.update {
            it.copy(screen = current.copy(subview = sub.copy(isUpdating = true, error = null)))
        }
        val newPw = sub.newPassword
        viewModelScope.launch {
            runCatching {
                repository.changeMasterPassword(newPw)
                repository.refreshSnapshot(current.query, current.filter)
            }.onSuccess { snapshot ->
                val hadBiometrics = biometricCrypto.isBiometricUnlockEnabled()
                if (hadBiometrics) {
                    biometricCrypto.clearEnrollment()
                }
                _uiState.update { it.copy(biometricEnabled = false) }
                applySnapshotToUnlocked(snapshot, returnToBrowse = true)
                showToast(
                    if (hadBiometrics) {
                        "Master password updated (re-enable biometrics in Settings)"
                    } else {
                        "Master password updated"
                    },
                )
            }.onFailure { err ->
                _uiState.update { state ->
                    val latest = state.screen as? AppScreen.Unlocked ?: return@update state
                    val latestSub = latest.subview as? UnlockedSubview.ChangeMasterPassword ?: return@update state
                    state.copy(
                        screen = latest.copy(
                            subview = latestSub.copy(
                                isUpdating = false,
                                error = VaultRepository.formatError(err),
                            ),
                        ),
                    )
                }
            }
        }
    }

    // ── Versions ──────────────────────────────────────────────────────────────

    fun selectVersion(number: UInt) {
        recordUserInteraction()
        _uiState.update { state ->
            val current = state.screen as? AppScreen.Unlocked ?: return@update state
            val sub = current.subview as? UnlockedSubview.Versions ?: return@update state
            if (sub.isRestoring) return@update state
            val next = if (sub.selectedVersion == number) sub else {
                sub.copy(selectedVersion = number, versionPassword = "", error = null)
            }
            state.copy(screen = current.copy(subview = next))
        }
    }

    fun onVersionPasswordChanged(value: String) {
        recordUserInteraction()
        _uiState.update { state ->
            val current = state.screen as? AppScreen.Unlocked ?: return@update state
            val sub = current.subview as? UnlockedSubview.Versions ?: return@update state
            if (sub.isRestoring) return@update state
            state.copy(screen = current.copy(subview = sub.copy(versionPassword = value, error = null)))
        }
    }

    fun toggleVersionShowPassword() {
        recordUserInteraction()
        _uiState.update { state ->
            val current = state.screen as? AppScreen.Unlocked ?: return@update state
            val sub = current.subview as? UnlockedSubview.Versions ?: return@update state
            state.copy(screen = current.copy(subview = sub.copy(showPassword = !sub.showPassword)))
        }
    }

    fun restoreSelectedVersion() {
        recordUserInteraction()
        val current = _uiState.value.screen as? AppScreen.Unlocked ?: return
        val sub = current.subview as? UnlockedSubview.Versions ?: return
        if (sub.isRestoring) return
        val number = sub.selectedVersion ?: return

        if (sub.versionPassword.isEmpty()) {
            _uiState.update {
                it.copy(
                    screen = current.copy(
                        subview = sub.copy(error = "Enter the master password for this snapshot."),
                    ),
                )
            }
            return
        }

        _uiState.update {
            it.copy(screen = current.copy(subview = sub.copy(isRestoring = true, error = null)))
        }
        val pw = sub.versionPassword
        viewModelScope.launch {
            runCatching {
                repository.switchVersion(number, pw, current.query, current.filter)
            }.onSuccess { snapshot ->
                applySnapshotToUnlocked(
                    snapshot = snapshot,
                    returnToBrowse = true,
                    overrideSelectedKey = null,
                    clearSelection = true,
                )
                showToast("Restored vault from Version $number")
            }.onFailure { err ->
                _uiState.update { state ->
                    val latest = state.screen as? AppScreen.Unlocked ?: return@update state
                    val latestSub = latest.subview as? UnlockedSubview.Versions ?: return@update state
                    state.copy(
                        screen = latest.copy(
                            subview = latestSub.copy(
                                isRestoring = false,
                                error = VaultRepository.formatError(err),
                            ),
                        ),
                    )
                }
            }
        }
    }

    // ── Export Backup & Biometrics Enrollment ─────────────────────────────────

    fun exportEncryptedVaultToUri(destUri: Uri) {
        recordUserInteraction()
        val current = _uiState.value.screen as? AppScreen.Unlocked ?: return
        if (current.subview is UnlockedSubview.Settings) {
            _uiState.update {
                it.copy(screen = current.copy(subview = UnlockedSubview.Settings(isExporting = true)))
            }
        }
        val context = getApplication<Application>()
        viewModelScope.launch {
            val tempFile = SafFileHelper.createTempExportFile(context)
            runCatching {
                repository.exportEncryptedCopy(tempFile.absolutePath)
                SafFileHelper.copyFileToUri(context, tempFile, destUri)
            }.also {
                tempFile.delete()
                _uiState.update { state ->
                    val latest = state.screen as? AppScreen.Unlocked ?: return@update state
                    val sub = latest.subview as? UnlockedSubview.Settings
                    if (sub != null) {
                        state.copy(screen = latest.copy(subview = sub.copy(isExporting = false)))
                    } else {
                        state
                    }
                }
            }.onSuccess {
                showToast("Encrypted vault backup exported")
            }.onFailure { err ->
                showToast("Export failed: ${VaultRepository.formatError(err)}")
            }
        }
    }

    fun toggleBiometricSetting(enable: Boolean) {
        recordUserInteraction()
        if (!enable) {
            biometricCrypto.clearEnrollment()
            _uiState.update { it.copy(biometricEnabled = false) }
            showToast("Biometric quick unlock disabled")
            return
        }
        if (!biometricCrypto.isStrongBiometricAvailable()) {
            showToast("No strong biometric credentials enrolled on this device")
            return
        }
        _uiState.update { it.copy(biometricEnrollDialog = BiometricEnrollDialogState()) }
    }

    fun onBiometricEnrollPasswordChanged(value: String) {
        recordUserInteraction()
        _uiState.update { state ->
            val dialog = state.biometricEnrollDialog ?: return@update state
            if (dialog.verifying) return@update state
            state.copy(biometricEnrollDialog = dialog.copy(password = value, error = null))
        }
    }

    fun toggleBiometricEnrollShowPassword() {
        recordUserInteraction()
        _uiState.update { state ->
            val dialog = state.biometricEnrollDialog ?: return@update state
            state.copy(biometricEnrollDialog = dialog.copy(showPassword = !dialog.showPassword))
        }
    }

    fun dismissBiometricEnrollDialog() {
        recordUserInteraction()
        if (_uiState.value.biometricEnrollDialog?.verifying == true) return
        _uiState.update { it.copy(biometricEnrollDialog = null) }
    }

    fun submitBiometricEnrollPassword() {
        recordUserInteraction()
        val dialog = _uiState.value.biometricEnrollDialog ?: return
        if (dialog.verifying) return
        if (dialog.password.isEmpty()) {
            _uiState.update {
                it.copy(biometricEnrollDialog = dialog.copy(error = "Enter your current master password."))
            }
            return
        }

        _uiState.update {
            it.copy(biometricEnrollDialog = dialog.copy(verifying = true, error = null))
        }
        val pw = dialog.password
        viewModelScope.launch {
            runCatching {
                // Verify the master password independently via read-only unlock without mutating the live session.
                repository.verifyMasterPassword(pw)
            }.onSuccess {
                _uiState.update { it.copy(biometricEnrollDialog = null) }
                val cipher = runCatching { biometricCrypto.createEncryptCipher() }.getOrNull()
                if (cipher == null) {
                    showToast("Unable to initialize hardware keystore for biometrics")
                } else {
                    _biometricRequests.tryEmit(BiometricPromptRequest.Enroll(cipher, pw))
                }
            }.onFailure { err ->
                _uiState.update { state ->
                    val latest = state.biometricEnrollDialog ?: return@update state
                    state.copy(
                        biometricEnrollDialog = latest.copy(
                            verifying = false,
                            error = VaultRepository.formatError(err),
                        ),
                    )
                }
            }
        }
    }

    fun onBiometricEnrollSucceeded(cipher: Cipher, masterPassword: String) {
        runCatching {
            biometricCrypto.encryptAndStorePassword(cipher, masterPassword)
        }.onSuccess {
            _uiState.update {
                it.copy(
                    biometricEnabled = biometricCrypto.isBiometricUnlockEnabled(),
                )
            }
            showToast("Biometric quick unlock enabled")
        }.onFailure {
            biometricCrypto.clearEnrollment()
            _uiState.update { it.copy(biometricEnabled = false) }
            showToast("Failed to save biometric key")
        }
    }

    // ── Internals ─────────────────────────────────────────────────────────────

    private fun startIdleTimer() {
        idleTimerJob?.cancel()
        idleTimerJob = viewModelScope.launch {
            while (isActive) {
                delay(5000L)
                val screen = _uiState.value.screen
                if (screen !is AppScreen.Unlocked && screen !is AppScreen.MigrationPrompt) {
                    break
                }
                if (shouldAutoLock(lastActivityElapsedMs, SystemClock.elapsedRealtime())) {
                    lockNow("Vault auto-locked after 5 minutes of inactivity.")
                    break
                }
            }
        }
    }

    private fun schedulePasswordAnalysis(
        password: String,
        userInputs: List<String>,
        onResult: (FfiPasswordAnalysis?) -> Unit,
    ) {
        analysisJob?.cancel()
        if (password.isEmpty()) {
            onResult(null)
            return
        }
        analysisJob = viewModelScope.launch {
            delay(40L)
            val result = runCatching { repository.analyzePassword(password, userInputs) }.getOrNull()
            onResult(result)
        }
    }

    private fun applySnapshotToUnlocked(
        snapshot: VaultSessionSnapshot,
        returnToBrowse: Boolean,
        overrideSelectedKey: CredentialKey? = null,
        clearSelectionIfMatching: CredentialKey? = null,
        clearSelection: Boolean = false,
    ) {
        _uiState.update { state ->
            val current = state.screen as? AppScreen.Unlocked ?: return@update state
            val nextKey = when {
                clearSelection -> null
                overrideSelectedKey != null -> overrideSelectedKey
                clearSelectionIfMatching != null && current.selectedKey == clearSelectionIfMatching -> null
                else -> current.selectedKey
            }
            val nextSelected = nextKey?.let { k ->
                snapshot.credentials.firstOrNull { it.account == k.account && it.username == k.username }
            }
            state.copy(
                screen = current.copy(
                    vaultPath = snapshot.vaultPath,
                    format = snapshot.format,
                    needsCryptoUpgrade = snapshot.needsCryptoUpgrade,
                    needsMigration = snapshot.needsMigration,
                    upgradeInProgress = false,
                    health = snapshot.health,
                    totalCount = snapshot.totalCount,
                    credentials = snapshot.credentials,
                    selectedKey = nextKey,
                    selectedCredential = nextSelected,
                    passwordRevealed = if (nextKey != current.selectedKey) false else current.passwordRevealed,
                    revealedHistoryIndices = if (nextKey != current.selectedKey) emptySet() else current.revealedHistoryIndices,
                    subview = if (returnToBrowse) UnlockedSubview.Browse else current.subview,
                ),
            )
        }
        val current = _uiState.value.screen as? AppScreen.Unlocked ?: return
        val key = current.selectedKey ?: return
        if (current.selectedCredential == null) {
            viewModelScope.launch {
                runCatching { repository.getCredential(key.account, key.username) }
                    .onSuccess { fresh ->
                        _uiState.update { st ->
                            val latest = st.screen as? AppScreen.Unlocked ?: return@update st
                            if (latest.selectedKey != key) return@update st
                            st.copy(screen = latest.copy(selectedCredential = fresh))
                        }
                    }
            }
        }
    }

    companion object {
        const val AUTO_LOCK_TIMEOUT_MS: Long = 5L * 60L * 1000L
        const val CLIPBOARD_CLEAR_DELAY_SECONDS: Int = 25

        fun shouldAutoLock(
            lastActivityElapsedMs: Long,
            nowElapsedMs: Long,
            timeoutMs: Long = AUTO_LOCK_TIMEOUT_MS,
        ): Boolean = (nowElapsedMs - lastActivityElapsedMs) >= timeoutMs
    }
}
