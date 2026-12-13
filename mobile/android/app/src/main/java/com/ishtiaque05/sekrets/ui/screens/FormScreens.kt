package com.ishtiaque05.sekrets.ui.screens

import android.net.Uri
import androidx.activity.compose.BackHandler
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.imePadding
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.KeyboardActions
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.foundation.verticalScroll
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.automirrored.outlined.ArrowBack
import androidx.compose.material.icons.outlined.AutoAwesome
import androidx.compose.material.icons.outlined.DarkMode
import androidx.compose.material.icons.outlined.FileDownload
import androidx.compose.material.icons.outlined.FileUpload
import androidx.compose.material.icons.outlined.Fingerprint
import androidx.compose.material.icons.outlined.History
import androidx.compose.material.icons.outlined.LightMode
import androidx.compose.material.icons.outlined.Lock
import androidx.compose.material.icons.outlined.Security
import androidx.compose.material.icons.outlined.Shield
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.Button
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.FilledTonalButton
import androidx.compose.material3.FilterChip
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.RadioButton
import androidx.compose.material3.Scaffold
import androidx.compose.material3.Slider
import androidx.compose.material3.SnackbarHost
import androidx.compose.material3.SnackbarHostState
import androidx.compose.material3.Surface
import androidx.compose.material3.Switch
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.material3.TopAppBar
import androidx.compose.material3.TopAppBarDefaults
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.focus.FocusDirection
import androidx.compose.ui.platform.LocalFocusManager
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.text.input.KeyboardCapitalization
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import com.ishtiaque05.sekrets.data.ThemeMode
import com.ishtiaque05.sekrets.ui.AppScreen
import com.ishtiaque05.sekrets.ui.BiometricEnrollDialogState
import com.ishtiaque05.sekrets.ui.UnlockedSubview
import com.ishtiaque05.sekrets.ui.components.BannerTone
import com.ishtiaque05.sekrets.ui.components.ClipboardCountdownBar
import com.ishtiaque05.sekrets.ui.components.PasswordStrengthMeter
import com.ishtiaque05.sekrets.ui.components.PasswordTextField
import com.ishtiaque05.sekrets.ui.components.StatusBanner
import com.ishtiaque05.sekrets.ui.components.ThemeToggleIconButton
import com.ishtiaque05.sekrets.ui.components.VaultFormatBadge
import com.ishtiaque05.sekrets.ui.theme.MonospaceFont
import com.ishtiaque05.sekrets.ui.theme.SekretsTheme
import uniffi.sekrets_ffi.FfiImportMode
import uniffi.sekrets_ffi.FfiVaultFormat
import kotlin.math.roundToInt

@OptIn(ExperimentalMaterial3Api::class)
@Composable
private fun SubviewScaffold(
    title: String,
    themeMode: ThemeMode,
    backEnabled: Boolean,
    showLockAction: Boolean,
    clipboardRemainingSeconds: Int?,
    snackbarHostState: SnackbarHostState,
    onBack: () -> Unit,
    onToggleTheme: () -> Unit,
    onLockNow: (() -> Unit)?,
    onClearClipboardNow: () -> Unit,
    content: @Composable ColumnScope.() -> Unit,
) {
    val semantic = SekretsTheme.colors
    BackHandler(enabled = backEnabled, onBack = onBack)

    Scaffold(
        snackbarHost = { SnackbarHost(hostState = snackbarHostState) },
        topBar = {
            TopAppBar(
                colors = TopAppBarDefaults.topAppBarColors(
                    containerColor = semantic.surfaceElevated,
                ),
                navigationIcon = {
                    IconButton(onClick = onBack, enabled = backEnabled) {
                        Icon(
                            imageVector = Icons.AutoMirrored.Outlined.ArrowBack,
                            contentDescription = "Back",
                        )
                    }
                },
                title = {
                    Text(
                        text = title,
                        maxLines = 1,
                        overflow = TextOverflow.Ellipsis,
                    )
                },
                actions = {
                    ThemeToggleIconButton(
                        themeMode = themeMode,
                        onToggle = onToggleTheme,
                    )
                    if (showLockAction && onLockNow != null) {
                        IconButton(onClick = onLockNow) {
                            Icon(
                                imageVector = Icons.Outlined.Lock,
                                contentDescription = "Lock vault",
                            )
                        }
                    }
                },
            )
        },
        bottomBar = {
            if (clipboardRemainingSeconds != null) {
                ClipboardCountdownBar(
                    remainingSeconds = clipboardRemainingSeconds,
                    onClearNow = onClearClipboardNow,
                    modifier = Modifier.navigationBarsPadding(),
                )
            }
        },
    ) { innerPadding ->
        Box(
            modifier = Modifier
                .fillMaxSize()
                .padding(innerPadding)
                .imePadding()
                .verticalScroll(rememberScrollState())
                .padding(horizontal = 16.dp, vertical = 18.dp),
            contentAlignment = Alignment.TopCenter,
        ) {
            Surface(
                modifier = Modifier
                    .fillMaxWidth()
                    .widthIn(max = 560.dp),
                shape = RoundedCornerShape(14.dp),
                color = semantic.surfaceElevated,
                border = BorderStroke(1.dp, semantic.borderSubtle),
            ) {
                Column(
                    modifier = Modifier.padding(20.dp),
                    verticalArrangement = Arrangement.spacedBy(14.dp),
                    content = content,
                )
            }
        }
    }
}

@OptIn(ExperimentalLayoutApi::class)
@Composable
fun EditCredentialScreen(
    state: UnlockedSubview.Edit,
    themeMode: ThemeMode,
    clipboardRemainingSeconds: Int?,
    snackbarHostState: SnackbarHostState,
    onBack: () -> Unit,
    onToggleTheme: () -> Unit,
    onLockNow: () -> Unit,
    onClearClipboardNow: () -> Unit,
    onAccountChanged: (String) -> Unit,
    onUsernameChanged: (String) -> Unit,
    onPasswordChanged: (String) -> Unit,
    onToggleShowPassword: () -> Unit,
    onGeneratorLengthChanged: (Int) -> Unit,
    onGeneratorOptionsChanged: (upper: Boolean?, lower: Boolean?, digits: Boolean?, symbols: Boolean?) -> Unit,
    onGeneratePassword: () -> Unit,
    onSubmit: () -> Unit,
) {
    val focusManager = LocalFocusManager.current
    val semantic = SekretsTheme.colors
    val title = if (state.isEdit) "Edit credential" else "Add credential"

    SubviewScaffold(
        title = title,
        themeMode = themeMode,
        backEnabled = !state.isSaving,
        showLockAction = true,
        clipboardRemainingSeconds = clipboardRemainingSeconds,
        snackbarHostState = snackbarHostState,
        onBack = onBack,
        onToggleTheme = onToggleTheme,
        onLockNow = onLockNow,
        onClearClipboardNow = onClearClipboardNow,
    ) {
        OutlinedTextField(
            value = state.account,
            onValueChange = onAccountChanged,
            enabled = !state.isSaving,
            singleLine = true,
            label = { Text("Account (e.g. GitHub)") },
            keyboardOptions = KeyboardOptions(
                capitalization = KeyboardCapitalization.Words,
                imeAction = ImeAction.Next,
            ),
            keyboardActions = KeyboardActions(
                onNext = { focusManager.moveFocus(FocusDirection.Down) },
            ),
            modifier = Modifier.fillMaxWidth(),
            shape = RoundedCornerShape(10.dp),
        )

        OutlinedTextField(
            value = state.username,
            onValueChange = onUsernameChanged,
            enabled = !state.isSaving,
            singleLine = true,
            label = { Text("Username or email") },
            keyboardOptions = KeyboardOptions(
                capitalization = KeyboardCapitalization.None,
                autoCorrectEnabled = false,
                imeAction = ImeAction.Next,
            ),
            keyboardActions = KeyboardActions(
                onNext = { focusManager.moveFocus(FocusDirection.Down) },
            ),
            modifier = Modifier.fillMaxWidth(),
            shape = RoundedCornerShape(10.dp),
        )

        PasswordTextField(
            value = state.password,
            onValueChange = onPasswordChanged,
            label = "Password",
            shown = state.showPassword,
            onToggleShown = onToggleShowPassword,
            enabled = !state.isSaving,
            monospace = true,
            imeAction = ImeAction.Done,
            onImeAction = onSubmit,
        )

        // Configurable password generator panel
        Surface(
            modifier = Modifier.fillMaxWidth(),
            shape = RoundedCornerShape(12.dp),
            color = semantic.surfaceSubtle,
            border = BorderStroke(1.dp, semantic.borderSubtle),
        ) {
            Column(
                modifier = Modifier.padding(14.dp),
                verticalArrangement = Arrangement.spacedBy(8.dp),
            ) {
                Row(
                    modifier = Modifier.fillMaxWidth(),
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    Text(
                        text = "Password generator",
                        style = MaterialTheme.typography.titleMedium,
                    )
                    Spacer(modifier = Modifier.weight(1f))
                    Text(
                        text = "Length: ${state.generator.length}",
                        style = MaterialTheme.typography.bodySmall,
                        color = semantic.mutedText,
                    )
                }

                Slider(
                    value = state.generator.length.toFloat().coerceIn(12f, 64f),
                    onValueChange = { if (!state.isSaving) onGeneratorLengthChanged(it.roundToInt()) },
                    valueRange = 12f..64f,
                    enabled = !state.isSaving,
                )

                FlowRow(
                    modifier = Modifier.fillMaxWidth(),
                    horizontalArrangement = Arrangement.spacedBy(8.dp),
                    verticalArrangement = Arrangement.spacedBy(6.dp),
                ) {
                    FilterChip(
                        selected = state.generator.upper,
                        onClick = { onGeneratorOptionsChanged(!state.generator.upper, null, null, null) },
                        label = { Text("A-Z") },
                        enabled = !state.isSaving,
                    )
                    FilterChip(
                        selected = state.generator.lower,
                        onClick = { onGeneratorOptionsChanged(null, !state.generator.lower, null, null) },
                        label = { Text("a-z") },
                        enabled = !state.isSaving,
                    )
                    FilterChip(
                        selected = state.generator.digits,
                        onClick = { onGeneratorOptionsChanged(null, null, !state.generator.digits, null) },
                        label = { Text("0-9") },
                        enabled = !state.isSaving,
                    )
                    FilterChip(
                        selected = state.generator.symbols,
                        onClick = { onGeneratorOptionsChanged(null, null, null, !state.generator.symbols) },
                        label = { Text("!@#") },
                        enabled = !state.isSaving,
                    )
                }

                FilledTonalButton(
                    onClick = onGeneratePassword,
                    enabled = !state.isSaving,
                    modifier = Modifier.fillMaxWidth(),
                    shape = RoundedCornerShape(10.dp),
                ) {
                    Icon(
                        imageVector = Icons.Outlined.AutoAwesome,
                        contentDescription = null,
                        modifier = Modifier.size(18.dp),
                    )
                    Spacer(modifier = Modifier.width(6.dp))
                    Text("Generate password")
                }
            }
        }

        PasswordStrengthMeter(
            password = state.password,
            analysis = state.passwordAnalysis,
            showFeedback = true,
        )

        state.error?.let { err ->
            StatusBanner(message = err, tone = BannerTone.DANGER)
        }

        Row(
            modifier = Modifier.fillMaxWidth(),
            horizontalArrangement = Arrangement.spacedBy(10.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Button(
                onClick = onSubmit,
                enabled = !state.isSaving,
                modifier = Modifier
                    .weight(1f)
                    .height(48.dp),
                shape = RoundedCornerShape(10.dp),
            ) {
                if (state.isSaving) {
                    CircularProgressIndicator(
                        modifier = Modifier.size(18.dp),
                        strokeWidth = 2.dp,
                        color = MaterialTheme.colorScheme.onPrimary,
                    )
                    Spacer(modifier = Modifier.width(8.dp))
                    Text("Saving…")
                } else {
                    Text("Save", fontWeight = FontWeight.SemiBold)
                }
            }
            TextButton(
                onClick = onBack,
                enabled = !state.isSaving,
            ) {
                Text("Cancel")
            }
        }
    }
}

@Composable
fun ChangeMasterPasswordScreen(
    state: UnlockedSubview.ChangeMasterPassword,
    themeMode: ThemeMode,
    clipboardRemainingSeconds: Int?,
    snackbarHostState: SnackbarHostState,
    onBack: () -> Unit,
    onToggleTheme: () -> Unit,
    onLockNow: () -> Unit,
    onClearClipboardNow: () -> Unit,
    onNewChanged: (String) -> Unit,
    onConfirmChanged: (String) -> Unit,
    onToggleShowNew: () -> Unit,
    onToggleShowConfirm: () -> Unit,
    onSubmit: () -> Unit,
) {
    val focusManager = LocalFocusManager.current
    val semantic = SekretsTheme.colors

    SubviewScaffold(
        title = "Change master password",
        themeMode = themeMode,
        backEnabled = !state.isUpdating,
        showLockAction = true,
        clipboardRemainingSeconds = clipboardRemainingSeconds,
        snackbarHostState = snackbarHostState,
        onBack = onBack,
        onToggleTheme = onToggleTheme,
        onLockNow = onLockNow,
        onClearClipboardNow = onClearClipboardNow,
    ) {
        Text(
            text = "A backup snapshot of your vault is saved in Versions automatically before re-encrypting.",
            style = MaterialTheme.typography.bodyMedium,
            color = semantic.mutedText,
        )

        PasswordTextField(
            value = state.newPassword,
            onValueChange = onNewChanged,
            label = "New master password",
            shown = state.showNew,
            onToggleShown = onToggleShowNew,
            enabled = !state.isUpdating,
            imeAction = ImeAction.Next,
            onImeAction = { focusManager.moveFocus(FocusDirection.Down) },
        )

        PasswordStrengthMeter(
            password = state.newPassword,
            analysis = state.passwordAnalysis,
            showFeedback = true,
        )

        PasswordTextField(
            value = state.confirmPassword,
            onValueChange = onConfirmChanged,
            label = "Confirm new master password",
            shown = state.showConfirm,
            onToggleShown = onToggleShowConfirm,
            enabled = !state.isUpdating,
            imeAction = ImeAction.Done,
            onImeAction = onSubmit,
        )

        state.error?.let { err ->
            StatusBanner(message = err, tone = BannerTone.DANGER)
        }

        Row(
            modifier = Modifier.fillMaxWidth(),
            horizontalArrangement = Arrangement.spacedBy(10.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Button(
                onClick = onSubmit,
                enabled = !state.isUpdating,
                modifier = Modifier
                    .weight(1f)
                    .height(48.dp),
                shape = RoundedCornerShape(10.dp),
            ) {
                if (state.isUpdating) {
                    CircularProgressIndicator(
                        modifier = Modifier.size(18.dp),
                        strokeWidth = 2.dp,
                        color = MaterialTheme.colorScheme.onPrimary,
                    )
                    Spacer(modifier = Modifier.width(8.dp))
                    Text("Updating…")
                } else {
                    Text("Change password", fontWeight = FontWeight.SemiBold)
                }
            }
            TextButton(
                onClick = onBack,
                enabled = !state.isUpdating,
            ) {
                Text("Cancel")
            }
        }
    }
}

@Composable
fun ImportBeforeUnlockScreen(
    state: AppScreen.ImportBeforeUnlock,
    themeMode: ThemeMode,
    snackbarHostState: SnackbarHostState,
    onBack: () -> Unit,
    onToggleTheme: () -> Unit,
    onFilePicked: (Uri) -> Unit,
    onPasswordChanged: (String) -> Unit,
    onToggleShowPassword: () -> Unit,
    onSubmit: () -> Unit,
) {
    ImportVaultScreenBody(
        title = "Import .enc vault",
        subtitle = "Supports Legacy v1 and Quantum-Hardened v2 .enc files.",
        infoBanner = if (state.returnToExistingVault) {
            "A vault already exists on this device. Your current vault file will be backed up in Versions before importing."
        } else {
            null
        },
        pickedDisplayName = state.pickedDisplayName,
        detectedFormat = state.detectedFormat,
        password = state.password,
        showPassword = state.showPassword,
        showModeSelector = false,
        mode = FfiImportMode.REPLACE,
        error = state.error,
        busy = state.isImporting,
        submitLabel = "Import & unlock",
        themeMode = themeMode,
        showLockAction = false,
        clipboardRemainingSeconds = null,
        snackbarHostState = snackbarHostState,
        onBack = onBack,
        onToggleTheme = onToggleTheme,
        onLockNow = null,
        onClearClipboardNow = {},
        onFilePicked = onFilePicked,
        onPasswordChanged = onPasswordChanged,
        onToggleShowPassword = onToggleShowPassword,
        onModeSelected = {},
        onSubmit = onSubmit,
    )
}

@Composable
fun ImportUnlockedScreen(
    state: UnlockedSubview.Import,
    themeMode: ThemeMode,
    clipboardRemainingSeconds: Int?,
    snackbarHostState: SnackbarHostState,
    onBack: () -> Unit,
    onToggleTheme: () -> Unit,
    onLockNow: () -> Unit,
    onClearClipboardNow: () -> Unit,
    onFilePicked: (Uri) -> Unit,
    onPasswordChanged: (String) -> Unit,
    onToggleShowPassword: () -> Unit,
    onModeSelected: (FfiImportMode) -> Unit,
    onSubmit: () -> Unit,
) {
    ImportVaultScreenBody(
        title = "Import .enc vault",
        subtitle = "Decrypts a v1 or v2 .enc file and imports its credentials with timestamps and history.",
        infoBanner = null,
        pickedDisplayName = state.pickedDisplayName,
        detectedFormat = state.detectedFormat,
        password = state.password,
        showPassword = state.showPassword,
        showModeSelector = true,
        mode = state.mode,
        error = state.error,
        busy = state.isImporting,
        submitLabel = "Import credentials",
        themeMode = themeMode,
        showLockAction = true,
        clipboardRemainingSeconds = clipboardRemainingSeconds,
        snackbarHostState = snackbarHostState,
        onBack = onBack,
        onToggleTheme = onToggleTheme,
        onLockNow = onLockNow,
        onClearClipboardNow = onClearClipboardNow,
        onFilePicked = onFilePicked,
        onPasswordChanged = onPasswordChanged,
        onToggleShowPassword = onToggleShowPassword,
        onModeSelected = onModeSelected,
        onSubmit = onSubmit,
    )
}

@Composable
private fun ImportVaultScreenBody(
    title: String,
    subtitle: String,
    infoBanner: String?,
    pickedDisplayName: String,
    detectedFormat: FfiVaultFormat?,
    password: String,
    showPassword: Boolean,
    showModeSelector: Boolean,
    mode: FfiImportMode,
    error: String?,
    busy: Boolean,
    submitLabel: String,
    themeMode: ThemeMode,
    showLockAction: Boolean,
    clipboardRemainingSeconds: Int?,
    snackbarHostState: SnackbarHostState,
    onBack: () -> Unit,
    onToggleTheme: () -> Unit,
    onLockNow: (() -> Unit)?,
    onClearClipboardNow: () -> Unit,
    onFilePicked: (Uri) -> Unit,
    onPasswordChanged: (String) -> Unit,
    onToggleShowPassword: () -> Unit,
    onModeSelected: (FfiImportMode) -> Unit,
    onSubmit: () -> Unit,
) {
    val semantic = SekretsTheme.colors
    val openDocLauncher = rememberLauncherForActivityResult(
        contract = ActivityResultContracts.OpenDocument(),
    ) { uri ->
        if (uri != null) {
            onFilePicked(uri)
        }
    }

    SubviewScaffold(
        title = title,
        themeMode = themeMode,
        backEnabled = !busy,
        showLockAction = showLockAction,
        clipboardRemainingSeconds = clipboardRemainingSeconds,
        snackbarHostState = snackbarHostState,
        onBack = onBack,
        onToggleTheme = onToggleTheme,
        onLockNow = onLockNow,
        onClearClipboardNow = onClearClipboardNow,
    ) {
        Text(
            text = subtitle,
            style = MaterialTheme.typography.bodyMedium,
            color = semantic.mutedText,
        )

        if (!infoBanner.isNullOrBlank()) {
            StatusBanner(
                message = infoBanner,
                tone = BannerTone.INFO,
            )
        }

        Surface(
            modifier = Modifier.fillMaxWidth(),
            shape = RoundedCornerShape(10.dp),
            color = semantic.surfaceSubtle,
            border = BorderStroke(1.dp, semantic.borderSubtle),
        ) {
            Column(
                modifier = Modifier.padding(14.dp),
                verticalArrangement = Arrangement.spacedBy(10.dp),
            ) {
                Row(
                    modifier = Modifier.fillMaxWidth(),
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.spacedBy(8.dp),
                ) {
                    Column(modifier = Modifier.weight(1f)) {
                        Text(
                            text = "Source .enc file",
                            style = MaterialTheme.typography.labelSmall,
                            color = semantic.mutedText,
                        )
                        Text(
                            text = pickedDisplayName.ifBlank { "No file selected" },
                            style = MaterialTheme.typography.bodyMedium.copy(fontFamily = MonospaceFont),
                            maxLines = 2,
                            overflow = TextOverflow.Ellipsis,
                        )
                    }
                    if (detectedFormat != null) {
                        VaultFormatBadge(format = detectedFormat)
                    }
                }

                OutlinedButton(
                    onClick = { openDocLauncher.launch(arrayOf("*/*")) },
                    enabled = !busy,
                    modifier = Modifier.fillMaxWidth(),
                    shape = RoundedCornerShape(10.dp),
                ) {
                    Icon(
                        imageVector = Icons.Outlined.FileUpload,
                        contentDescription = null,
                        modifier = Modifier.size(18.dp),
                    )
                    Spacer(modifier = Modifier.width(8.dp))
                    Text("Browse .enc file…")
                }
            }
        }

        PasswordTextField(
            value = password,
            onValueChange = onPasswordChanged,
            label = "Import file master password",
            shown = showPassword,
            onToggleShown = onToggleShowPassword,
            enabled = !busy,
            imeAction = ImeAction.Done,
            onImeAction = onSubmit,
        )

        if (showModeSelector) {
            Surface(
                modifier = Modifier.fillMaxWidth(),
                shape = RoundedCornerShape(10.dp),
                color = semantic.surfaceSubtle,
                border = BorderStroke(1.dp, semantic.borderSubtle),
            ) {
                Column(
                    modifier = Modifier.padding(12.dp),
                    verticalArrangement = Arrangement.spacedBy(6.dp),
                ) {
                    Text(
                        text = "Import mode",
                        style = MaterialTheme.typography.titleMedium,
                    )

                    ImportModeOptionRow(
                        selected = mode == FfiImportMode.MERGE,
                        title = "Merge (keep existing)",
                        description = "Adds new credentials from the file; existing entries stay untouched.",
                        enabled = !busy,
                        onClick = { onModeSelected(FfiImportMode.MERGE) },
                    )

                    ImportModeOptionRow(
                        selected = mode == FfiImportMode.REPLACE,
                        title = "Replace (backup current first)",
                        description = "Saves an automatic backup snapshot to Versions, then replaces vault credentials.",
                        enabled = !busy,
                        onClick = { onModeSelected(FfiImportMode.REPLACE) },
                    )
                }
            }
        }

        if (!error.isNullOrBlank()) {
            StatusBanner(message = error, tone = BannerTone.DANGER)
        }

        Row(
            modifier = Modifier.fillMaxWidth(),
            horizontalArrangement = Arrangement.spacedBy(10.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Button(
                onClick = onSubmit,
                enabled = !busy,
                modifier = Modifier
                    .weight(1f)
                    .height(48.dp),
                shape = RoundedCornerShape(10.dp),
            ) {
                if (busy) {
                    CircularProgressIndicator(
                        modifier = Modifier.size(18.dp),
                        strokeWidth = 2.dp,
                        color = MaterialTheme.colorScheme.onPrimary,
                    )
                    Spacer(modifier = Modifier.width(8.dp))
                    Text("Importing…")
                } else {
                    Text(submitLabel, fontWeight = FontWeight.SemiBold)
                }
            }
            TextButton(
                onClick = onBack,
                enabled = !busy,
            ) {
                Text("Cancel")
            }
        }
    }
}

@Composable
private fun ImportModeOptionRow(
    selected: Boolean,
    title: String,
    description: String,
    enabled: Boolean,
    onClick: () -> Unit,
) {
    val semantic = SekretsTheme.colors
    Row(
        modifier = Modifier
            .fillMaxWidth()
            .clip(RoundedCornerShape(8.dp))
            .clickable(enabled = enabled, onClick = onClick)
            .padding(vertical = 6.dp, horizontal = 4.dp),
        verticalAlignment = Alignment.Top,
        horizontalArrangement = Arrangement.spacedBy(8.dp),
    ) {
        RadioButton(
            selected = selected,
            onClick = if (enabled) onClick else null,
            enabled = enabled,
        )
        Column(verticalArrangement = Arrangement.spacedBy(2.dp)) {
            Text(
                text = title,
                style = MaterialTheme.typography.bodyMedium,
                fontWeight = FontWeight.Medium,
            )
            Text(
                text = description,
                style = MaterialTheme.typography.bodySmall,
                color = semantic.mutedText,
            )
        }
    }
}

@Composable
fun VersionsScreen(
    state: UnlockedSubview.Versions,
    themeMode: ThemeMode,
    clipboardRemainingSeconds: Int?,
    snackbarHostState: SnackbarHostState,
    onBack: () -> Unit,
    onToggleTheme: () -> Unit,
    onLockNow: () -> Unit,
    onClearClipboardNow: () -> Unit,
    onSelectVersion: (UInt) -> Unit,
    onVersionPasswordChanged: (String) -> Unit,
    onToggleShowPassword: () -> Unit,
    onRestoreSelected: () -> Unit,
) {
    val semantic = SekretsTheme.colors

    SubviewScaffold(
        title = "Version history",
        themeMode = themeMode,
        backEnabled = !state.isRestoring,
        showLockAction = true,
        clipboardRemainingSeconds = clipboardRemainingSeconds,
        snackbarHostState = snackbarHostState,
        onBack = onBack,
        onToggleTheme = onToggleTheme,
        onLockNow = onLockNow,
        onClearClipboardNow = onClearClipboardNow,
    ) {
        if (state.isLoading) {
            Box(
                modifier = Modifier
                    .fillMaxWidth()
                    .padding(vertical = 32.dp),
                contentAlignment = Alignment.Center,
            ) {
                CircularProgressIndicator(modifier = Modifier.size(28.dp))
            }
        } else if (state.versions.isEmpty()) {
            Column(
                modifier = Modifier
                    .fillMaxWidth()
                    .padding(vertical = 12.dp),
                horizontalAlignment = Alignment.CenterHorizontally,
                verticalArrangement = Arrangement.spacedBy(10.dp),
            ) {
                Icon(
                    imageVector = Icons.Outlined.History,
                    contentDescription = null,
                    tint = semantic.mutedText,
                    modifier = Modifier.size(36.dp),
                )
                Text(
                    text = "No earlier versions saved yet.",
                    style = MaterialTheme.typography.titleMedium,
                )
                Text(
                    text = "Backup snapshots are created automatically before upgrades, imports, master password changes, or version switches.",
                    style = MaterialTheme.typography.bodySmall,
                    color = semantic.mutedText,
                )
            }
        } else {
            Text(
                text = "Saved backup snapshots",
                style = MaterialTheme.typography.titleMedium,
            )

            Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
                state.versions.forEach { version ->
                    val isSelected = state.selectedVersion == version.number
                    Surface(
                        modifier = Modifier
                            .fillMaxWidth()
                            .clip(RoundedCornerShape(10.dp))
                            .clickable(enabled = !state.isRestoring) {
                                onSelectVersion(version.number)
                            },
                        shape = RoundedCornerShape(10.dp),
                        color = if (isSelected) {
                            MaterialTheme.colorScheme.primary.copy(alpha = 0.14f)
                        } else {
                            semantic.surfaceSubtle
                        },
                        border = BorderStroke(
                            1.dp,
                            if (isSelected) {
                                MaterialTheme.colorScheme.primary.copy(alpha = 0.55f)
                            } else {
                                semantic.borderSubtle
                            },
                        ),
                    ) {
                        Row(
                            modifier = Modifier.padding(12.dp),
                            verticalAlignment = Alignment.CenterVertically,
                            horizontalArrangement = Arrangement.spacedBy(10.dp),
                        ) {
                            Column(
                                modifier = Modifier.weight(1f),
                                verticalArrangement = Arrangement.spacedBy(4.dp),
                            ) {
                                Row(
                                    verticalAlignment = Alignment.CenterVertically,
                                    horizontalArrangement = Arrangement.spacedBy(8.dp),
                                ) {
                                    Text(
                                        text = "Version ${version.number}",
                                        style = MaterialTheme.typography.bodyLarge,
                                        fontWeight = FontWeight.Medium,
                                    )
                                    version.format?.let { fmt ->
                                        VaultFormatBadge(format = fmt)
                                    }
                                }
                                Text(
                                    text = version.formattedLocal,
                                    style = MaterialTheme.typography.bodySmall,
                                    color = semantic.mutedText,
                                )
                            }

                            Text(
                                text = if (isSelected) "Selected" else "Select",
                                style = MaterialTheme.typography.labelMedium,
                                color = if (isSelected) {
                                    MaterialTheme.colorScheme.primary
                                } else {
                                    semantic.mutedText
                                },
                            )
                        }
                    }
                }
            }

            val selected = state.selectedVersion
            if (selected != null) {
                Surface(
                    modifier = Modifier.fillMaxWidth(),
                    shape = RoundedCornerShape(12.dp),
                    color = semantic.surfaceSubtle,
                    border = BorderStroke(1.dp, semantic.borderStrong),
                ) {
                    Column(
                        modifier = Modifier.padding(14.dp),
                        verticalArrangement = Arrangement.spacedBy(10.dp),
                    ) {
                        Text(
                            text = "Restore Version $selected",
                            style = MaterialTheme.typography.titleMedium,
                        )
                        Text(
                            text = "Enter the master password that was active when this snapshot was saved.",
                            style = MaterialTheme.typography.bodySmall,
                            color = semantic.mutedText,
                        )
                        PasswordTextField(
                            value = state.versionPassword,
                            onValueChange = onVersionPasswordChanged,
                            label = "Snapshot master password",
                            shown = state.showPassword,
                            onToggleShown = onToggleShowPassword,
                            enabled = !state.isRestoring,
                            imeAction = ImeAction.Done,
                            onImeAction = onRestoreSelected,
                        )

                        state.error?.let { err ->
                            StatusBanner(message = err, tone = BannerTone.DANGER)
                        }

                        Button(
                            onClick = onRestoreSelected,
                            enabled = !state.isRestoring,
                            modifier = Modifier
                                .fillMaxWidth()
                                .height(46.dp),
                            shape = RoundedCornerShape(10.dp),
                        ) {
                            if (state.isRestoring) {
                                CircularProgressIndicator(
                                    modifier = Modifier.size(18.dp),
                                    strokeWidth = 2.dp,
                                    color = MaterialTheme.colorScheme.onPrimary,
                                )
                                Spacer(modifier = Modifier.width(8.dp))
                                Text("Restoring…")
                            } else {
                                Text("Restore selected version", fontWeight = FontWeight.SemiBold)
                            }
                        }
                    }
                }
            } else {
                state.error?.let { err ->
                    StatusBanner(message = err, tone = BannerTone.DANGER)
                }
                Text(
                    text = "Tap any snapshot above to enter its password and restore it.",
                    style = MaterialTheme.typography.bodySmall,
                    color = semantic.mutedText,
                )
            }
        }
    }
}

@Composable
fun SettingsScreen(
    unlocked: AppScreen.Unlocked,
    subview: UnlockedSubview.Settings,
    themeMode: ThemeMode,
    biometricAvailable: Boolean,
    biometricEnabled: Boolean,
    biometricEnrollDialog: BiometricEnrollDialogState?,
    clipboardRemainingSeconds: Int?,
    snackbarHostState: SnackbarHostState,
    onBack: () -> Unit,
    onToggleTheme: () -> Unit,
    onLockNow: () -> Unit,
    onClearClipboardNow: () -> Unit,
    onToggleBiometric: (Boolean) -> Unit,
    onBiometricEnrollPasswordChanged: (String) -> Unit,
    onBiometricEnrollToggleShow: () -> Unit,
    onBiometricEnrollSubmit: () -> Unit,
    onBiometricEnrollDismiss: () -> Unit,
    onExportBackupUri: (Uri) -> Unit,
    onNavigateToImport: () -> Unit,
    onNavigateToChangeMasterPassword: () -> Unit,
    onNavigateToVersions: () -> Unit,
) {
    val semantic = SekretsTheme.colors
    val exportLauncher = rememberLauncherForActivityResult(
        contract = ActivityResultContracts.CreateDocument("application/octet-stream"),
    ) { uri ->
        if (uri != null) {
            onExportBackupUri(uri)
        }
    }

    if (biometricEnrollDialog != null) {
        AlertDialog(
            onDismissRequest = onBiometricEnrollDismiss,
            title = { Text("Enable biometric unlock") },
            text = {
                Column(verticalArrangement = Arrangement.spacedBy(10.dp)) {
                    Text(
                        text = "Confirm your master password to seal an Android Keystore key protected by your biometrics.",
                        style = MaterialTheme.typography.bodySmall,
                        color = semantic.mutedText,
                    )
                    PasswordTextField(
                        value = biometricEnrollDialog.password,
                        onValueChange = onBiometricEnrollPasswordChanged,
                        label = "Master password",
                        shown = biometricEnrollDialog.showPassword,
                        onToggleShown = onBiometricEnrollToggleShow,
                        enabled = !biometricEnrollDialog.verifying,
                        imeAction = ImeAction.Done,
                        onImeAction = onBiometricEnrollSubmit,
                    )
                    biometricEnrollDialog.error?.let { err ->
                        StatusBanner(message = err, tone = BannerTone.DANGER)
                    }
                }
            },
            confirmButton = {
                Button(
                    onClick = onBiometricEnrollSubmit,
                    enabled = !biometricEnrollDialog.verifying,
                ) {
                    Text(if (biometricEnrollDialog.verifying) "Verifying…" else "Continue")
                }
            },
            dismissButton = {
                TextButton(
                    onClick = onBiometricEnrollDismiss,
                    enabled = !biometricEnrollDialog.verifying,
                ) {
                    Text("Cancel")
                }
            },
        )
    }

    SubviewScaffold(
        title = "Security & Settings",
        themeMode = themeMode,
        backEnabled = !subview.isExporting,
        showLockAction = true,
        clipboardRemainingSeconds = clipboardRemainingSeconds,
        snackbarHostState = snackbarHostState,
        onBack = onBack,
        onToggleTheme = onToggleTheme,
        onLockNow = onLockNow,
        onClearClipboardNow = onClearClipboardNow,
    ) {
        // Security Section
        Text(
            text = "Security",
            style = MaterialTheme.typography.titleMedium,
        )

        Surface(
            modifier = Modifier.fillMaxWidth(),
            shape = RoundedCornerShape(10.dp),
            color = semantic.surfaceSubtle,
            border = BorderStroke(1.dp, semantic.borderSubtle),
        ) {
            Column(
                modifier = Modifier.padding(14.dp),
                verticalArrangement = Arrangement.spacedBy(12.dp),
            ) {
                Row(
                    modifier = Modifier.fillMaxWidth(),
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.spacedBy(12.dp),
                ) {
                    Icon(
                        imageVector = Icons.Outlined.Fingerprint,
                        contentDescription = null,
                        tint = MaterialTheme.colorScheme.primary,
                    )
                    Column(modifier = Modifier.weight(1f)) {
                        Text(
                            text = "Biometric quick unlock",
                            style = MaterialTheme.typography.bodyLarge,
                        )
                        Text(
                            text = if (biometricAvailable) {
                                "Requires BIOMETRIC_STRONG Keystore key per unlock."
                            } else {
                                "No strong biometrics enrolled on this device."
                            },
                            style = MaterialTheme.typography.bodySmall,
                            color = semantic.mutedText,
                        )
                    }
                    Switch(
                        checked = biometricEnabled,
                        onCheckedChange = onToggleBiometric,
                        enabled = biometricAvailable,
                    )
                }

                HorizontalDivider(color = semantic.borderSubtle)

                Row(
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.spacedBy(10.dp),
                ) {
                    Icon(
                        imageVector = Icons.Outlined.Security,
                        contentDescription = null,
                        tint = semantic.mutedText,
                        modifier = Modifier.size(18.dp),
                    )
                    Text(
                        text = "Screenshot blocking (FLAG_SECURE), 25s clipboard auto-clear, and 5-minute idle auto-lock are enabled.",
                        style = MaterialTheme.typography.bodySmall,
                        color = semantic.mutedText,
                    )
                }
            }
        }

        // Backup & Vault Actions
        Text(
            text = "Vault & Backups",
            style = MaterialTheme.typography.titleMedium,
        )

        OutlinedButton(
            onClick = { exportLauncher.launch("sekrets-backup.enc") },
            enabled = !subview.isExporting,
            modifier = Modifier.fillMaxWidth(),
            shape = RoundedCornerShape(10.dp),
        ) {
            Icon(
                imageVector = Icons.Outlined.FileDownload,
                contentDescription = null,
                modifier = Modifier.size(18.dp),
            )
            Spacer(modifier = Modifier.width(8.dp))
            Text(if (subview.isExporting) "Exporting…" else "Export encrypted .enc backup")
        }

        Row(
            modifier = Modifier.fillMaxWidth(),
            horizontalArrangement = Arrangement.spacedBy(8.dp),
        ) {
            OutlinedButton(
                onClick = onNavigateToImport,
                modifier = Modifier.weight(1f),
                shape = RoundedCornerShape(10.dp),
            ) {
                Text("Import .enc")
            }
            OutlinedButton(
                onClick = onNavigateToVersions,
                modifier = Modifier.weight(1f),
                shape = RoundedCornerShape(10.dp),
            ) {
                Text("Versions")
            }
        }

        OutlinedButton(
            onClick = onNavigateToChangeMasterPassword,
            modifier = Modifier.fillMaxWidth(),
            shape = RoundedCornerShape(10.dp),
        ) {
            Text("Change master password")
        }

        // Appearance
        Text(
            text = "Appearance",
            style = MaterialTheme.typography.titleMedium,
        )

        Surface(
            modifier = Modifier
                .fillMaxWidth()
                .clip(RoundedCornerShape(10.dp))
                .clickable(onClick = onToggleTheme),
            shape = RoundedCornerShape(10.dp),
            color = semantic.surfaceSubtle,
            border = BorderStroke(1.dp, semantic.borderSubtle),
        ) {
            Row(
                modifier = Modifier.padding(14.dp),
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.spacedBy(12.dp),
            ) {
                Icon(
                    imageVector = if (themeMode == ThemeMode.DARK) {
                        Icons.Outlined.DarkMode
                    } else {
                        Icons.Outlined.LightMode
                    },
                    contentDescription = null,
                    tint = MaterialTheme.colorScheme.primary,
                )
                Column(modifier = Modifier.weight(1f)) {
                    Text(
                        text = "Theme",
                        style = MaterialTheme.typography.bodyLarge,
                    )
                    Text(
                        text = if (themeMode == ThemeMode.DARK) "Sekrets Dark Charcoal" else "Sekrets Light",
                        style = MaterialTheme.typography.bodySmall,
                        color = semantic.mutedText,
                    )
                }
                Text(
                    text = "Switch",
                    style = MaterialTheme.typography.labelMedium,
                    color = MaterialTheme.colorScheme.primary,
                )
            }
        }

        // Vault Info
        Surface(
            modifier = Modifier.fillMaxWidth(),
            shape = RoundedCornerShape(10.dp),
            color = semantic.surfaceSubtle,
            border = BorderStroke(1.dp, semantic.borderSubtle),
        ) {
            Column(
                modifier = Modifier.padding(14.dp),
                verticalArrangement = Arrangement.spacedBy(8.dp),
            ) {
                Row(
                    modifier = Modifier.fillMaxWidth(),
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    Icon(
                        imageVector = Icons.Outlined.Shield,
                        contentDescription = null,
                        tint = MaterialTheme.colorScheme.primary,
                        modifier = Modifier.size(18.dp),
                    )
                    Spacer(modifier = Modifier.width(8.dp))
                    Text(
                        text = "Vault format",
                        style = MaterialTheme.typography.bodyMedium,
                        modifier = Modifier.weight(1f),
                    )
                    VaultFormatBadge(format = unlocked.format)
                }
                Text(
                    text = unlocked.vaultPath,
                    style = MaterialTheme.typography.labelSmall.copy(fontFamily = MonospaceFont),
                    color = semantic.mutedText,
                )
                Text(
                    text = "${unlocked.totalCount} stored credential(s)",
                    style = MaterialTheme.typography.bodySmall,
                    color = semantic.mutedText,
                )
            }
        }
    }
}
