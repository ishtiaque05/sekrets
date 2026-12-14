package com.ishtiaque05.sekrets.ui.components

import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.Image
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.KeyboardActions
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.outlined.DarkMode
import androidx.compose.material.icons.outlined.LightMode
import androidx.compose.material.icons.outlined.Shield
import androidx.compose.material.icons.outlined.Timer
import androidx.compose.material.icons.outlined.Visibility
import androidx.compose.material.icons.outlined.VisibilityOff
import androidx.compose.material.icons.outlined.WarningAmber
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.Button
import androidx.compose.material3.ButtonDefaults
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.text.input.KeyboardCapitalization
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.text.input.PasswordVisualTransformation
import androidx.compose.ui.text.input.VisualTransformation
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import com.ishtiaque05.sekrets.R
import com.ishtiaque05.sekrets.data.ThemeMode
import com.ishtiaque05.sekrets.ui.theme.MonospaceFont
import com.ishtiaque05.sekrets.ui.theme.SekretsTheme
import uniffi.sekrets_ffi.FfiPasswordAnalysis
import uniffi.sekrets_ffi.FfiVaultFormat

enum class BannerTone {
    DANGER,
    WARNING,
    INFO,
}

@Composable
fun SekretsBrandEmblem(
    size: Dp = 40.dp,
    modifier: Modifier = Modifier,
) {
    Image(
        painter = painterResource(id = R.drawable.ic_sekrets_emblem),
        contentDescription = "Sekrets emblem",
        modifier = modifier.size(size),
    )
}

@Composable
fun ThemeToggleIconButton(
    themeMode: ThemeMode,
    onToggle: () -> Unit,
    modifier: Modifier = Modifier,
) {
    val isDark = themeMode == ThemeMode.DARK
    IconButton(onClick = onToggle, modifier = modifier) {
        Icon(
            imageVector = if (isDark) Icons.Outlined.LightMode else Icons.Outlined.DarkMode,
            contentDescription = if (isDark) "Switch to Light theme" else "Switch to Dark theme",
            tint = SekretsTheme.colors.mutedText,
        )
    }
}

@Composable
fun VaultFormatBadge(
    format: FfiVaultFormat,
    modifier: Modifier = Modifier,
) {
    val semantic = SekretsTheme.colors
    val (label, color, icon) = when (format) {
        FfiVaultFormat.V2_QUANTUM_HARDENED -> Triple(
            "PQ-Hardened v2",
            MaterialTheme.colorScheme.primary,
            Icons.Outlined.Shield,
        )
        FfiVaultFormat.V1_LEGACY_AES_GCM -> Triple(
            "Legacy v1",
            semantic.warning,
            Icons.Outlined.WarningAmber,
        )
    }
    PillBadge(label = label, accent = color, icon = icon, modifier = modifier)
}

@Composable
fun PillBadge(
    label: String,
    accent: Color,
    icon: ImageVector? = null,
    modifier: Modifier = Modifier,
) {
    Surface(
        modifier = modifier,
        shape = RoundedCornerShape(999.dp),
        color = accent.copy(alpha = 0.14f),
        border = BorderStroke(1.dp, accent.copy(alpha = 0.32f)),
    ) {
        Row(
            modifier = Modifier.padding(horizontal = 9.dp, vertical = 4.dp),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(4.dp),
        ) {
            if (icon != null) {
                Icon(
                    imageVector = icon,
                    contentDescription = null,
                    tint = accent,
                    modifier = Modifier.size(13.dp),
                )
            }
            Text(
                text = label,
                style = MaterialTheme.typography.labelSmall,
                color = accent,
                maxLines = 1,
                overflow = TextOverflow.Ellipsis,
            )
        }
    }
}

@Composable
fun StatusBanner(
    message: String,
    tone: BannerTone,
    modifier: Modifier = Modifier,
    title: String? = null,
    icon: ImageVector? = null,
) {
    val semantic = SekretsTheme.colors
    val accent = when (tone) {
        BannerTone.DANGER -> semantic.danger
        BannerTone.WARNING -> semantic.warning
        BannerTone.INFO -> semantic.info
    }
    Surface(
        modifier = modifier.fillMaxWidth(),
        shape = RoundedCornerShape(10.dp),
        color = accent.copy(alpha = 0.12f),
        border = BorderStroke(1.dp, accent.copy(alpha = 0.35f)),
    ) {
        Row(
            modifier = Modifier.padding(12.dp),
            horizontalArrangement = Arrangement.spacedBy(10.dp),
            verticalAlignment = Alignment.Top,
        ) {
            if (icon != null) {
                Icon(
                    imageVector = icon,
                    contentDescription = null,
                    tint = accent,
                    modifier = Modifier
                        .padding(top = 1.dp)
                        .size(18.dp),
                )
            }
            Column(verticalArrangement = Arrangement.spacedBy(2.dp)) {
                if (!title.isNullOrBlank()) {
                    Text(
                        text = title,
                        style = MaterialTheme.typography.labelMedium,
                        fontWeight = FontWeight.SemiBold,
                        color = accent,
                    )
                }
                Text(
                    text = message,
                    style = MaterialTheme.typography.bodySmall,
                    color = if (tone == BannerTone.DANGER) accent else MaterialTheme.colorScheme.onSurface,
                )
            }
        }
    }
}

@Composable
fun PasswordTextField(
    value: String,
    onValueChange: (String) -> Unit,
    label: String,
    shown: Boolean,
    onToggleShown: () -> Unit,
    modifier: Modifier = Modifier,
    enabled: Boolean = true,
    monospace: Boolean = false,
    imeAction: ImeAction = ImeAction.Done,
    onImeAction: (() -> Unit)? = null,
    isError: Boolean = false,
) {
    OutlinedTextField(
        value = value,
        onValueChange = onValueChange,
        modifier = modifier.fillMaxWidth(),
        enabled = enabled,
        isError = isError,
        singleLine = true,
        label = { Text(label) },
        textStyle = if (monospace) {
            MaterialTheme.typography.bodyLarge.merge(TextStyle(fontFamily = MonospaceFont))
        } else {
            MaterialTheme.typography.bodyLarge
        },
        visualTransformation = if (shown) VisualTransformation.None else PasswordVisualTransformation(),
        keyboardOptions = KeyboardOptions(
            capitalization = KeyboardCapitalization.None,
            autoCorrectEnabled = false,
            keyboardType = KeyboardType.Password,
            imeAction = imeAction,
        ),
        keyboardActions = KeyboardActions(
            onDone = { onImeAction?.invoke() },
            onNext = { onImeAction?.invoke() },
            onGo = { onImeAction?.invoke() },
        ),
        trailingIcon = {
            IconButton(
                onClick = onToggleShown,
                enabled = enabled,
            ) {
                Icon(
                    imageVector = if (shown) Icons.Outlined.VisibilityOff else Icons.Outlined.Visibility,
                    contentDescription = if (shown) "Hide password" else "Show password",
                    tint = SekretsTheme.colors.mutedText,
                )
            }
        },
        shape = RoundedCornerShape(10.dp),
    )
}

@Composable
fun PasswordStrengthMeter(
    password: String,
    analysis: FfiPasswordAnalysis?,
    modifier: Modifier = Modifier,
    showFeedback: Boolean = true,
) {
    val semantic = SekretsTheme.colors
    val score = analysis?.score?.toInt()?.coerceIn(0, 4) ?: 0
    val litSegments = if (password.isEmpty()) 0 else (score + 1).coerceIn(1, 5)
    val activeColor = if (litSegments == 0) semantic.mutedText else semantic.strengthColor(score)

    Column(
        modifier = modifier.fillMaxWidth(),
        verticalArrangement = Arrangement.spacedBy(6.dp),
    ) {
        Row(
            modifier = Modifier.fillMaxWidth(),
            horizontalArrangement = Arrangement.spacedBy(5.dp),
        ) {
            repeat(5) { idx ->
                val segmentColor = if (idx < litSegments) {
                    semantic.strengthColor(score)
                } else {
                    semantic.borderStrong.copy(alpha = 0.45f)
                }
                Box(
                    modifier = Modifier
                        .weight(1f)
                        .height(6.dp)
                        .clip(RoundedCornerShape(999.dp))
                        .background(segmentColor),
                )
            }
        }

        Row(
            modifier = Modifier.fillMaxWidth(),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Text(
                text = if (password.isEmpty()) "No password entered" else (analysis?.label ?: "Checking…"),
                style = MaterialTheme.typography.labelMedium,
                color = activeColor,
            )
            Spacer(modifier = Modifier.weight(1f))
            if (password.isNotEmpty() && analysis != null) {
                Text(
                    text = "Crack time: ${analysis.crackTimeDisplay}",
                    style = MaterialTheme.typography.bodySmall,
                    color = semantic.mutedText,
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis,
                )
            }
        }

        if (showFeedback && password.isNotEmpty() && analysis != null && score <= 2) {
            analysis.warning?.takeIf { it.isNotBlank() }?.let { warning ->
                Text(
                    text = warning,
                    style = MaterialTheme.typography.bodySmall,
                    color = semantic.warning,
                )
            }
            analysis.suggestions.firstOrNull()?.takeIf { it.isNotBlank() }?.let { suggestion ->
                Text(
                    text = suggestion,
                    style = MaterialTheme.typography.bodySmall,
                    color = semantic.mutedText,
                )
            }
        }
    }
}

@Composable
fun ClipboardCountdownBar(
    remainingSeconds: Int,
    onClearNow: () -> Unit,
    modifier: Modifier = Modifier,
) {
    val semantic = SekretsTheme.colors
    Surface(
        modifier = modifier.fillMaxWidth(),
        color = semantic.surfaceElevated,
        tonalElevation = 3.dp,
        border = BorderStroke(1.dp, semantic.borderSubtle),
    ) {
        Row(
            modifier = Modifier
                .fillMaxWidth()
                .padding(horizontal = 16.dp, vertical = 10.dp),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(10.dp),
        ) {
            Icon(
                imageVector = Icons.Outlined.Timer,
                contentDescription = null,
                tint = semantic.warning,
                modifier = Modifier.size(18.dp),
            )
            Text(
                text = "Clipboard clears in ${remainingSeconds}s",
                style = MaterialTheme.typography.bodySmall,
                color = semantic.warning,
                modifier = Modifier.weight(1f),
            )
            OutlinedButton(
                onClick = onClearNow,
                contentPadding = PaddingValues(horizontal = 12.dp, vertical = 4.dp),
                shape = RoundedCornerShape(8.dp),
            ) {
                Text(
                    text = "Clear now",
                    style = MaterialTheme.typography.labelMedium,
                )
            }
        }
    }
}

@Composable
fun DeleteCredentialDialog(
    account: String,
    username: String,
    busy: Boolean,
    onConfirm: () -> Unit,
    onDismiss: () -> Unit,
) {
    val semantic = SekretsTheme.colors
    AlertDialog(
        onDismissRequest = { if (!busy) onDismiss() },
        title = {
            Text(
                text = "Delete credential?",
                style = MaterialTheme.typography.titleLarge,
            )
        },
        text = {
            Text(
                text = "This permanently removes $account ($username) from your vault. This cannot be undone.",
                style = MaterialTheme.typography.bodyMedium,
                color = semantic.mutedText,
            )
        },
        confirmButton = {
            Button(
                onClick = onConfirm,
                enabled = !busy,
                colors = ButtonDefaults.buttonColors(
                    containerColor = semantic.danger,
                    contentColor = Color.White,
                ),
            ) {
                Text(if (busy) "Deleting…" else "Delete")
            }
        },
        dismissButton = {
            TextButton(onClick = onDismiss, enabled = !busy) {
                Text("Cancel")
            }
        },
    )
}
