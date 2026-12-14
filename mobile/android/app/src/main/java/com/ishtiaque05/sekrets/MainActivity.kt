package com.ishtiaque05.sekrets

import android.os.Bundle
import android.view.WindowManager
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import androidx.activity.viewModels
import androidx.biometric.BiometricManager
import androidx.biometric.BiometricPrompt
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.SnackbarDuration
import androidx.compose.material3.SnackbarHost
import androidx.compose.material3.SnackbarHostState
import androidx.compose.material3.Surface
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import androidx.core.content.ContextCompat
import androidx.fragment.app.FragmentActivity
import androidx.lifecycle.Lifecycle
import androidx.lifecycle.LifecycleEventObserver
import androidx.lifecycle.compose.LocalLifecycleOwner
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import com.ishtiaque05.sekrets.ui.AppScreen
import com.ishtiaque05.sekrets.ui.AppUiState
import com.ishtiaque05.sekrets.ui.BiometricPromptRequest
import com.ishtiaque05.sekrets.ui.SekretsViewModel
import com.ishtiaque05.sekrets.ui.UnlockedSubview
import com.ishtiaque05.sekrets.ui.components.ClipboardCountdownBar
import com.ishtiaque05.sekrets.ui.components.DeleteCredentialDialog
import com.ishtiaque05.sekrets.ui.screens.ChangeMasterPasswordScreen
import com.ishtiaque05.sekrets.ui.screens.EditCredentialScreen
import com.ishtiaque05.sekrets.ui.screens.ImportBeforeUnlockScreen
import com.ishtiaque05.sekrets.ui.screens.ImportUnlockedScreen
import com.ishtiaque05.sekrets.ui.screens.LocatingScreen
import com.ishtiaque05.sekrets.ui.screens.LockedScreen
import com.ishtiaque05.sekrets.ui.screens.MigrationPromptScreen
import com.ishtiaque05.sekrets.ui.screens.NoVaultFoundScreen
import com.ishtiaque05.sekrets.ui.screens.SettingsScreen
import com.ishtiaque05.sekrets.ui.screens.VaultScreen
import com.ishtiaque05.sekrets.ui.screens.VersionsScreen
import com.ishtiaque05.sekrets.ui.theme.SekretsTheme

class MainActivity : FragmentActivity() {

    private val viewModel: SekretsViewModel by viewModels()

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        // Prevent screenshots, screen recording, and recent-apps task thumbnails containing secrets.
        window.setFlags(
            WindowManager.LayoutParams.FLAG_SECURE,
            WindowManager.LayoutParams.FLAG_SECURE,
        )
        enableEdgeToEdge()

        setContent {
            val uiState by viewModel.uiState.collectAsStateWithLifecycle()
            val lifecycleOwner = LocalLifecycleOwner.current

            DisposableEffect(lifecycleOwner) {
                val observer = LifecycleEventObserver { _, event ->
                    if (event == Lifecycle.Event.ON_RESUME) {
                        viewModel.onAppResumed()
                    }
                }
                lifecycleOwner.lifecycle.addObserver(observer)
                onDispose { lifecycleOwner.lifecycle.removeObserver(observer) }
            }

            LaunchedEffect(viewModel) {
                viewModel.biometricRequests.collect { request ->
                    launchBiometricPrompt(request)
                }
            }

            SekretsTheme(themeMode = uiState.themeMode) {
                SekretsRoot(
                    uiState = uiState,
                    viewModel = viewModel,
                )
            }
        }
    }

    override fun onUserInteraction() {
        super.onUserInteraction()
        viewModel.recordUserInteraction()
    }

    private fun launchBiometricPrompt(request: BiometricPromptRequest) {
        val executor = ContextCompat.getMainExecutor(this)
        val callback = object : BiometricPrompt.AuthenticationCallback() {
            override fun onAuthenticationSucceeded(result: BiometricPrompt.AuthenticationResult) {
                val cipher = result.cryptoObject?.cipher ?: run {
                    viewModel.onBiometricAuthError("Biometric cipher unavailable.")
                    return
                }
                when (request) {
                    is BiometricPromptRequest.Unlock -> viewModel.onBiometricUnlockSucceeded(cipher)
                    is BiometricPromptRequest.Enroll ->
                        viewModel.onBiometricEnrollSucceeded(cipher, request.masterPassword)
                }
            }

            override fun onAuthenticationError(errorCode: Int, errString: CharSequence) {
                val cancelledByUser = errorCode == BiometricPrompt.ERROR_NEGATIVE_BUTTON ||
                    errorCode == BiometricPrompt.ERROR_USER_CANCELED ||
                    errorCode == BiometricPrompt.ERROR_CANCELED
                if (!cancelledByUser) {
                    viewModel.onBiometricAuthError(errString.toString())
                }
            }
        }

        val prompt = BiometricPrompt(this, executor, callback)
        val (title, subtitle, negative) = when (request) {
            is BiometricPromptRequest.Unlock -> Triple(
                "Unlock Sekrets vault",
                "Authenticate with biometrics to decrypt your vault",
                "Use master password",
            )
            is BiometricPromptRequest.Enroll -> Triple(
                "Enable biometric unlock",
                "Authenticate to seal your vault unlock key",
                "Cancel",
            )
        }

        val info = BiometricPrompt.PromptInfo.Builder()
            .setTitle(title)
            .setSubtitle(subtitle)
            .setNegativeButtonText(negative)
            .setAllowedAuthenticators(BiometricManager.Authenticators.BIOMETRIC_STRONG)
            .build()

        val cipher = when (request) {
            is BiometricPromptRequest.Unlock -> request.cipher
            is BiometricPromptRequest.Enroll -> request.cipher
        }
        prompt.authenticate(info, BiometricPrompt.CryptoObject(cipher))
    }
}

@Composable
private fun SekretsRoot(
    uiState: AppUiState,
    viewModel: SekretsViewModel,
) {
    val snackbarHostState = remember { SnackbarHostState() }

    LaunchedEffect(uiState.toastMessage) {
        val msg = uiState.toastMessage ?: return@LaunchedEffect
        snackbarHostState.showSnackbar(
            message = msg,
            duration = SnackbarDuration.Short,
        )
        viewModel.consumeToast()
    }

    uiState.deleteConfirmKey?.let { key ->
        DeleteCredentialDialog(
            account = key.account,
            username = key.username,
            busy = uiState.deleteBusy,
            onConfirm = viewModel::confirmDeleteCredential,
            onDismiss = viewModel::dismissDeleteDialog,
        )
    }

    Surface(
        modifier = Modifier.fillMaxSize(),
        color = MaterialTheme.colorScheme.background,
    ) {
        when (val screen = uiState.screen) {
            AppScreen.Locating -> {
                LocatingScreen()
            }

            is AppScreen.NoVaultFound -> {
                AuthOverlayHost(
                    clipboardRemainingSeconds = uiState.clipboardRemainingSeconds,
                    snackbarHostState = snackbarHostState,
                    onClearClipboardNow = viewModel::clearClipboardNow,
                ) {
                    NoVaultFoundScreen(
                        state = screen,
                        themeMode = uiState.themeMode,
                        onToggleTheme = viewModel::toggleTheme,
                        onPasswordChange = viewModel::onCreatePasswordChanged,
                        onConfirmChange = viewModel::onCreateConfirmChanged,
                        onToggleShowPassword = viewModel::toggleCreateShowPassword,
                        onToggleShowConfirm = viewModel::toggleCreateShowConfirm,
                        onSubmitCreate = viewModel::submitCreateVault,
                        onNavigateToImport = viewModel::navigateToImportBeforeUnlock,
                    )
                }
            }

            is AppScreen.Locked -> {
                AuthOverlayHost(
                    clipboardRemainingSeconds = uiState.clipboardRemainingSeconds,
                    snackbarHostState = snackbarHostState,
                    onClearClipboardNow = viewModel::clearClipboardNow,
                ) {
                    LockedScreen(
                        state = screen,
                        themeMode = uiState.themeMode,
                        biometricAvailable = uiState.biometricAvailable,
                        biometricEnabled = uiState.biometricEnabled,
                        onToggleTheme = viewModel::toggleTheme,
                        onPasswordChange = viewModel::onLockPasswordChanged,
                        onToggleShowPassword = viewModel::toggleLockShowPassword,
                        onSubmitUnlock = viewModel::submitUnlock,
                        onRequestBiometricUnlock = viewModel::requestBiometricUnlock,
                        onNavigateToImport = viewModel::navigateToImportBeforeUnlock,
                    )
                }
            }

            is AppScreen.ImportBeforeUnlock -> {
                ImportBeforeUnlockScreen(
                    state = screen,
                    themeMode = uiState.themeMode,
                    snackbarHostState = snackbarHostState,
                    onBack = viewModel::cancelImport,
                    onToggleTheme = viewModel::toggleTheme,
                    onFilePicked = viewModel::onImportFilePicked,
                    onPasswordChanged = viewModel::onImportPasswordChanged,
                    onToggleShowPassword = viewModel::toggleImportShowPassword,
                    onSubmit = viewModel::submitImport,
                )
            }

            is AppScreen.MigrationPrompt -> {
                AuthOverlayHost(
                    clipboardRemainingSeconds = uiState.clipboardRemainingSeconds,
                    snackbarHostState = snackbarHostState,
                    onClearClipboardNow = viewModel::clearClipboardNow,
                ) {
                    MigrationPromptScreen(
                        state = screen,
                        themeMode = uiState.themeMode,
                        onToggleTheme = viewModel::toggleTheme,
                        onAcceptMigration = viewModel::acceptMigrationPrompt,
                        onDeclineMigration = viewModel::declineMigrationPrompt,
                    )
                }
            }

            is AppScreen.Unlocked -> {
                when (val subview = screen.subview) {
                    UnlockedSubview.Browse -> VaultScreen(
                        state = screen,
                        themeMode = uiState.themeMode,
                        clipboardRemainingSeconds = uiState.clipboardRemainingSeconds,
                        snackbarHostState = snackbarHostState,
                        onToggleTheme = viewModel::toggleTheme,
                        onLockNow = { viewModel.lockNow() },
                        onSearchChanged = viewModel::onSearchQueryChanged,
                        onFilterSelected = viewModel::onHealthFilterSelected,
                        onResetFilters = viewModel::resetFilters,
                        onSelectCredential = viewModel::selectCredential,
                        onClearSelection = viewModel::clearSelectedCredential,
                        onToggleReveal = viewModel::togglePasswordReveal,
                        onToggleHistoryReveal = viewModel::toggleHistoryReveal,
                        onCopyUsername = viewModel::copyUsername,
                        onCopyPassword = viewModel::copyPassword,
                        onCopyHistoryPassword = viewModel::copyHistoryPassword,
                        onClearClipboardNow = viewModel::clearClipboardNow,
                        onUpgradeToV2 = viewModel::upgradeToV2FromBanner,
                        onDismissUpgradeBanner = viewModel::dismissUpgradeBanner,
                        onNavigateToAdd = viewModel::navigateToAddCredential,
                        onNavigateToEdit = viewModel::navigateToEditCredential,
                        onRequestDelete = viewModel::requestDeleteCredential,
                        onNavigateToImport = viewModel::navigateToImportUnlocked,
                        onExportBackupUri = viewModel::exportEncryptedVaultToUri,
                        onNavigateToVersions = viewModel::navigateToVersions,
                        onNavigateToChangeMasterPassword = viewModel::navigateToChangeMasterPassword,
                        onNavigateToSettings = viewModel::navigateToSettings,
                    )

                    is UnlockedSubview.Edit -> EditCredentialScreen(
                        state = subview,
                        themeMode = uiState.themeMode,
                        clipboardRemainingSeconds = uiState.clipboardRemainingSeconds,
                        snackbarHostState = snackbarHostState,
                        onBack = viewModel::navigateToBrowse,
                        onToggleTheme = viewModel::toggleTheme,
                        onLockNow = { viewModel.lockNow() },
                        onClearClipboardNow = viewModel::clearClipboardNow,
                        onAccountChanged = viewModel::onEditAccountChanged,
                        onUsernameChanged = viewModel::onEditUsernameChanged,
                        onPasswordChanged = viewModel::onEditPasswordChanged,
                        onToggleShowPassword = viewModel::toggleEditShowPassword,
                        onGeneratorLengthChanged = viewModel::onGeneratorLengthChanged,
                        onGeneratorOptionsChanged = viewModel::onGeneratorOptionsChanged,
                        onGeneratePassword = viewModel::generatePassword,
                        onSubmit = viewModel::submitEditCredential,
                    )

                    is UnlockedSubview.ChangeMasterPassword -> ChangeMasterPasswordScreen(
                        state = subview,
                        themeMode = uiState.themeMode,
                        clipboardRemainingSeconds = uiState.clipboardRemainingSeconds,
                        snackbarHostState = snackbarHostState,
                        onBack = viewModel::navigateToBrowse,
                        onToggleTheme = viewModel::toggleTheme,
                        onLockNow = { viewModel.lockNow() },
                        onClearClipboardNow = viewModel::clearClipboardNow,
                        onNewChanged = viewModel::onChangeMpNewChanged,
                        onConfirmChanged = viewModel::onChangeMpConfirmChanged,
                        onToggleShowNew = viewModel::toggleChangeMpShowNew,
                        onToggleShowConfirm = viewModel::toggleChangeMpShowConfirm,
                        onSubmit = viewModel::submitChangeMasterPassword,
                    )

                    is UnlockedSubview.Import -> ImportUnlockedScreen(
                        state = subview,
                        themeMode = uiState.themeMode,
                        clipboardRemainingSeconds = uiState.clipboardRemainingSeconds,
                        snackbarHostState = snackbarHostState,
                        onBack = viewModel::cancelImport,
                        onToggleTheme = viewModel::toggleTheme,
                        onLockNow = { viewModel.lockNow() },
                        onClearClipboardNow = viewModel::clearClipboardNow,
                        onFilePicked = viewModel::onImportFilePicked,
                        onPasswordChanged = viewModel::onImportPasswordChanged,
                        onToggleShowPassword = viewModel::toggleImportShowPassword,
                        onModeSelected = viewModel::onImportModeSelected,
                        onSubmit = viewModel::submitImport,
                    )

                    is UnlockedSubview.Versions -> VersionsScreen(
                        state = subview,
                        themeMode = uiState.themeMode,
                        clipboardRemainingSeconds = uiState.clipboardRemainingSeconds,
                        snackbarHostState = snackbarHostState,
                        onBack = viewModel::navigateToBrowse,
                        onToggleTheme = viewModel::toggleTheme,
                        onLockNow = { viewModel.lockNow() },
                        onClearClipboardNow = viewModel::clearClipboardNow,
                        onSelectVersion = viewModel::selectVersion,
                        onVersionPasswordChanged = viewModel::onVersionPasswordChanged,
                        onToggleShowPassword = viewModel::toggleVersionShowPassword,
                        onRestoreSelected = viewModel::restoreSelectedVersion,
                    )

                    is UnlockedSubview.Settings -> SettingsScreen(
                        unlocked = screen,
                        subview = subview,
                        themeMode = uiState.themeMode,
                        biometricAvailable = uiState.biometricAvailable,
                        biometricEnabled = uiState.biometricEnabled,
                        biometricEnrollDialog = uiState.biometricEnrollDialog,
                        clipboardRemainingSeconds = uiState.clipboardRemainingSeconds,
                        snackbarHostState = snackbarHostState,
                        onBack = viewModel::navigateToBrowse,
                        onToggleTheme = viewModel::toggleTheme,
                        onLockNow = { viewModel.lockNow() },
                        onClearClipboardNow = viewModel::clearClipboardNow,
                        onToggleBiometric = viewModel::toggleBiometricSetting,
                        onBiometricEnrollPasswordChanged = viewModel::onBiometricEnrollPasswordChanged,
                        onBiometricEnrollToggleShow = viewModel::toggleBiometricEnrollShowPassword,
                        onBiometricEnrollSubmit = viewModel::submitBiometricEnrollPassword,
                        onBiometricEnrollDismiss = viewModel::dismissBiometricEnrollDialog,
                        onExportBackupUri = viewModel::exportEncryptedVaultToUri,
                        onNavigateToImport = viewModel::navigateToImportUnlocked,
                        onNavigateToChangeMasterPassword = viewModel::navigateToChangeMasterPassword,
                        onNavigateToVersions = viewModel::navigateToVersions,
                    )
                }
            }
        }
    }
}

@Composable
private fun AuthOverlayHost(
    clipboardRemainingSeconds: Int?,
    snackbarHostState: SnackbarHostState,
    onClearClipboardNow: () -> Unit,
    content: @Composable () -> Unit,
) {
    Box(modifier = Modifier.fillMaxSize()) {
        content()
        SnackbarHost(
            hostState = snackbarHostState,
            modifier = Modifier
                .align(Alignment.BottomCenter)
                .navigationBarsPadding()
                .padding(bottom = if (clipboardRemainingSeconds != null) 56.dp else 12.dp),
        )
        if (clipboardRemainingSeconds != null) {
            ClipboardCountdownBar(
                remainingSeconds = clipboardRemainingSeconds,
                onClearNow = onClearClipboardNow,
                modifier = Modifier
                    .align(Alignment.BottomCenter)
                    .navigationBarsPadding(),
            )
        }
    }
}
