package com.ishtiaque05.sekrets.ui.screens

import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.imePadding
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.statusBarsPadding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.outlined.FileUpload
import androidx.compose.material.icons.outlined.Fingerprint
import androidx.compose.material.icons.outlined.Lock
import androidx.compose.material.icons.outlined.Shield
import androidx.compose.material3.Button
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.FilledTonalButton
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.focus.FocusDirection
import androidx.compose.ui.platform.LocalFocusManager
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import com.ishtiaque05.sekrets.data.ThemeMode
import com.ishtiaque05.sekrets.ui.AppScreen
import com.ishtiaque05.sekrets.ui.components.BannerTone
import com.ishtiaque05.sekrets.ui.components.PasswordStrengthMeter
import com.ishtiaque05.sekrets.ui.components.PasswordTextField
import com.ishtiaque05.sekrets.ui.components.SekretsBrandEmblem
import com.ishtiaque05.sekrets.ui.components.StatusBanner
import com.ishtiaque05.sekrets.ui.components.ThemeToggleIconButton
import com.ishtiaque05.sekrets.ui.theme.MonospaceFont
import com.ishtiaque05.sekrets.ui.theme.SekretsTheme

@Composable
fun LocatingScreen() {
    Box(
        modifier = Modifier
            .fillMaxSize()
            .statusBarsPadding()
            .navigationBarsPadding(),
        contentAlignment = Alignment.Center,
    ) {
        Column(
            horizontalAlignment = Alignment.CenterHorizontally,
            verticalArrangement = Arrangement.spacedBy(16.dp),
        ) {
            SekretsBrandEmblem(size = 56.dp)
            CircularProgressIndicator(
                modifier = Modifier.size(28.dp),
                strokeWidth = 2.5.dp,
                color = MaterialTheme.colorScheme.primary,
            )
            Text(
                text = "Locating vault…",
                style = MaterialTheme.typography.bodyMedium,
                color = SekretsTheme.colors.mutedText,
            )
        }
    }
}

@Composable
private fun AuthCardContainer(
    content: @Composable ColumnScope.() -> Unit,
) {
    val semantic = SekretsTheme.colors
    Box(
        modifier = Modifier
            .fillMaxSize()
            .statusBarsPadding()
            .navigationBarsPadding()
            .imePadding()
            .verticalScroll(rememberScrollState())
            .padding(horizontal = 20.dp, vertical = 24.dp),
        contentAlignment = Alignment.Center,
    ) {
        Surface(
            modifier = Modifier
                .fillMaxWidth()
                .widthIn(max = 460.dp),
            shape = RoundedCornerShape(16.dp),
            color = semantic.surfaceElevated,
            border = BorderStroke(1.dp, semantic.borderSubtle),
        ) {
            Column(
                modifier = Modifier.padding(24.dp),
                verticalArrangement = Arrangement.spacedBy(14.dp),
                content = content,
            )
        }
    }
}

@Composable
private fun AuthBrandHeader(
    title: String,
    vaultPath: String,
    themeMode: ThemeMode,
    onToggleTheme: () -> Unit,
) {
    val semantic = SekretsTheme.colors
    Column(verticalArrangement = Arrangement.spacedBy(12.dp)) {
        Row(
            modifier = Modifier.fillMaxWidth(),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(12.dp),
        ) {
            SekretsBrandEmblem(size = 42.dp)
            Column(modifier = Modifier.weight(1f)) {
                Text(
                    text = title,
                    style = MaterialTheme.typography.headlineSmall,
                )
                Text(
                    text = "Quantum-hardened local vault",
                    style = MaterialTheme.typography.bodySmall,
                    color = semantic.mutedText,
                )
            }
            ThemeToggleIconButton(
                themeMode = themeMode,
                onToggle = onToggleTheme,
            )
        }

        if (vaultPath.isNotBlank()) {
            Surface(
                modifier = Modifier.fillMaxWidth(),
                shape = RoundedCornerShape(8.dp),
                color = semantic.surfaceSubtle,
                border = BorderStroke(1.dp, semantic.borderSubtle),
            ) {
                Text(
                    text = vaultPath,
                    style = MaterialTheme.typography.labelSmall.copy(fontFamily = MonospaceFont),
                    color = semantic.mutedText,
                    maxLines = 2,
                    overflow = TextOverflow.Ellipsis,
                    modifier = Modifier.padding(horizontal = 10.dp, vertical = 7.dp),
                )
            }
        }
    }
}

@Composable
fun NoVaultFoundScreen(
    state: AppScreen.NoVaultFound,
    themeMode: ThemeMode,
    onToggleTheme: () -> Unit,
    onPasswordChange: (String) -> Unit,
    onConfirmChange: (String) -> Unit,
    onToggleShowPassword: () -> Unit,
    onToggleShowConfirm: () -> Unit,
    onSubmitCreate: () -> Unit,
    onNavigateToImport: () -> Unit,
) {
    val focusManager = LocalFocusManager.current
    val semantic = SekretsTheme.colors

    AuthCardContainer {
        AuthBrandHeader(
            title = "Create your vault",
            vaultPath = state.vaultPath,
            themeMode = themeMode,
            onToggleTheme = onToggleTheme,
        )

        Text(
            text = "Choose a strong master password to encrypt your new vault with Argon2id + AES-256-GCM + XChaCha20-Poly1305.",
            style = MaterialTheme.typography.bodyMedium,
            color = semantic.mutedText,
        )

        PasswordTextField(
            value = state.password,
            onValueChange = onPasswordChange,
            label = "Master password",
            shown = state.showPassword,
            onToggleShown = onToggleShowPassword,
            enabled = !state.isCreating,
            imeAction = ImeAction.Next,
            onImeAction = { focusManager.moveFocus(FocusDirection.Down) },
        )

        PasswordStrengthMeter(
            password = state.password,
            analysis = state.passwordAnalysis,
            showFeedback = true,
        )

        PasswordTextField(
            value = state.confirm,
            onValueChange = onConfirmChange,
            label = "Confirm master password",
            shown = state.showConfirm,
            onToggleShown = onToggleShowConfirm,
            enabled = !state.isCreating,
            imeAction = ImeAction.Done,
            onImeAction = onSubmitCreate,
        )

        state.error?.let { err ->
            StatusBanner(
                message = err,
                tone = BannerTone.DANGER,
            )
        }

        Button(
            onClick = onSubmitCreate,
            enabled = !state.isCreating,
            modifier = Modifier
                .fillMaxWidth()
                .height(48.dp),
            shape = RoundedCornerShape(10.dp),
        ) {
            if (state.isCreating) {
                CircularProgressIndicator(
                    modifier = Modifier.size(18.dp),
                    strokeWidth = 2.dp,
                    color = MaterialTheme.colorScheme.onPrimary,
                )
                Spacer(modifier = Modifier.width(8.dp))
                Text("Creating…")
            } else {
                Text("Create vault", fontWeight = FontWeight.SemiBold)
            }
        }

        HorizontalDivider(color = semantic.borderSubtle)

        OutlinedButton(
            onClick = onNavigateToImport,
            enabled = !state.isCreating,
            modifier = Modifier
                .fillMaxWidth()
                .height(46.dp),
            shape = RoundedCornerShape(10.dp),
        ) {
            Icon(
                imageVector = Icons.Outlined.FileUpload,
                contentDescription = null,
                modifier = Modifier.size(18.dp),
            )
            Spacer(modifier = Modifier.width(8.dp))
            Text("Import existing .enc file")
        }
    }
}

@Composable
fun LockedScreen(
    state: AppScreen.Locked,
    themeMode: ThemeMode,
    biometricAvailable: Boolean,
    biometricEnabled: Boolean,
    onToggleTheme: () -> Unit,
    onPasswordChange: (String) -> Unit,
    onToggleShowPassword: () -> Unit,
    onSubmitUnlock: () -> Unit,
    onRequestBiometricUnlock: () -> Unit,
    onNavigateToImport: () -> Unit,
) {
    val semantic = SekretsTheme.colors

    AuthCardContainer {
        AuthBrandHeader(
            title = "Unlock your vault",
            vaultPath = state.vaultPath,
            themeMode = themeMode,
            onToggleTheme = onToggleTheme,
        )

        state.notice?.let { notice ->
            StatusBanner(
                message = notice,
                tone = BannerTone.INFO,
                icon = Icons.Outlined.Lock,
            )
        }

        Text(
            text = "Enter your master password to decrypt your credentials.",
            style = MaterialTheme.typography.bodyMedium,
            color = semantic.mutedText,
        )

        PasswordTextField(
            value = state.password,
            onValueChange = onPasswordChange,
            label = "Master password",
            shown = state.showPassword,
            onToggleShown = onToggleShowPassword,
            enabled = !state.isUnlocking,
            imeAction = ImeAction.Done,
            onImeAction = onSubmitUnlock,
            isError = state.error != null,
        )

        state.error?.let { err ->
            StatusBanner(
                message = err,
                tone = BannerTone.DANGER,
            )
        }

        Button(
            onClick = onSubmitUnlock,
            enabled = !state.isUnlocking,
            modifier = Modifier
                .fillMaxWidth()
                .height(48.dp),
            shape = RoundedCornerShape(10.dp),
        ) {
            if (state.isUnlocking) {
                CircularProgressIndicator(
                    modifier = Modifier.size(18.dp),
                    strokeWidth = 2.dp,
                    color = MaterialTheme.colorScheme.onPrimary,
                )
                Spacer(modifier = Modifier.width(8.dp))
                Text("Unlocking…")
            } else {
                Text("Unlock", fontWeight = FontWeight.SemiBold)
            }
        }

        if (biometricAvailable && biometricEnabled) {
            FilledTonalButton(
                onClick = onRequestBiometricUnlock,
                enabled = !state.isUnlocking,
                modifier = Modifier
                    .fillMaxWidth()
                    .height(46.dp),
                shape = RoundedCornerShape(10.dp),
            ) {
                Icon(
                    imageVector = Icons.Outlined.Fingerprint,
                    contentDescription = null,
                    modifier = Modifier.size(20.dp),
                )
                Spacer(modifier = Modifier.width(8.dp))
                Text("Unlock with Biometrics")
            }
        }

        HorizontalDivider(color = semantic.borderSubtle)

        OutlinedButton(
            onClick = onNavigateToImport,
            enabled = !state.isUnlocking,
            modifier = Modifier
                .fillMaxWidth()
                .height(46.dp),
            shape = RoundedCornerShape(10.dp),
        ) {
            Icon(
                imageVector = Icons.Outlined.FileUpload,
                contentDescription = null,
                modifier = Modifier.size(18.dp),
            )
            Spacer(modifier = Modifier.width(8.dp))
            Text("Import existing .enc file")
        }
    }
}

@Composable
fun MigrationPromptScreen(
    state: AppScreen.MigrationPrompt,
    themeMode: ThemeMode,
    onToggleTheme: () -> Unit,
    onAcceptMigration: () -> Unit,
    onDeclineMigration: () -> Unit,
) {
    val semantic = SekretsTheme.colors

    AuthCardContainer {
        AuthBrandHeader(
            title = "Upgrade vault format",
            vaultPath = state.vaultPath,
            themeMode = themeMode,
            onToggleTheme = onToggleTheme,
        )

        Row(
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(8.dp),
        ) {
            Icon(
                imageVector = Icons.Outlined.Shield,
                contentDescription = null,
                tint = MaterialTheme.colorScheme.primary,
                modifier = Modifier.size(20.dp),
            )
            Text(
                text = "Your sekrets file uses an older format.",
                style = MaterialTheme.typography.titleMedium,
            )
        }

        Text(
            text = "Upgrading converts your credentials to Quantum-Hardened v2 (Argon2id + AES-256-GCM + XChaCha20-Poly1305) with structured password history. A backup snapshot is saved automatically in Versions first.",
            style = MaterialTheme.typography.bodyMedium,
            color = semantic.mutedText,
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
                onClick = onAcceptMigration,
                enabled = !state.isMigrating,
                modifier = Modifier
                    .weight(1f)
                    .height(46.dp),
                shape = RoundedCornerShape(10.dp),
            ) {
                if (state.isMigrating) {
                    CircularProgressIndicator(
                        modifier = Modifier.size(18.dp),
                        strokeWidth = 2.dp,
                        color = MaterialTheme.colorScheme.onPrimary,
                    )
                    Spacer(modifier = Modifier.width(8.dp))
                    Text("Upgrading…")
                } else {
                    Text("Upgrade now")
                }
            }
            TextButton(
                onClick = onDeclineMigration,
                enabled = !state.isMigrating,
                contentPadding = PaddingValues(horizontal = 14.dp, vertical = 12.dp),
            ) {
                Text("Not now")
            }
        }
    }
}
