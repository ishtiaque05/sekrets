package com.ishtiaque05.sekrets.ui.screens

import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.outlined.Add
import androidx.compose.material.icons.outlined.Check
import androidx.compose.material.icons.outlined.ContentCopy
import androidx.compose.material.icons.outlined.Delete
import androidx.compose.material.icons.outlined.Edit
import androidx.compose.material.icons.outlined.FileUpload
import androidx.compose.material.icons.outlined.Shield
import androidx.compose.material.icons.outlined.Visibility
import androidx.compose.material.icons.outlined.VisibilityOff
import androidx.compose.material.icons.outlined.WarningAmber
import androidx.compose.material3.Button
import androidx.compose.material3.ButtonDefaults
import androidx.compose.material3.FilledTonalButton
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.ishtiaque05.sekrets.ui.CopyFeedback
import com.ishtiaque05.sekrets.ui.CopyTargetKind
import com.ishtiaque05.sekrets.ui.components.BannerTone
import com.ishtiaque05.sekrets.ui.components.StatusBanner
import com.ishtiaque05.sekrets.ui.theme.MonospaceFont
import com.ishtiaque05.sekrets.ui.theme.SekretsTheme
import uniffi.sekrets_ffi.FfiCredential
import uniffi.sekrets_ffi.FfiHistoryEntry
import uniffi.sekrets_ffi.FfiVaultHealth

@Composable
fun EmptyDetailOverview(
    totalCount: UInt,
    health: FfiVaultHealth,
    onAddCredential: () -> Unit,
    onImportFile: () -> Unit,
    modifier: Modifier = Modifier,
) {
    val semantic = SekretsTheme.colors
    val isEmpty = totalCount == 0u

    Column(
        modifier = modifier
            .fillMaxSize()
            .verticalScroll(rememberScrollState())
            .padding(24.dp),
        verticalArrangement = Arrangement.spacedBy(16.dp),
    ) {
        Text(
            text = if (isEmpty) "Your vault is ready" else "Select a credential",
            style = MaterialTheme.typography.headlineSmall,
        )
        Text(
            text = if (isEmpty) {
                "Add your first credential or import an existing sekrets .enc backup."
            } else {
                "Pick an entry from the list to inspect, copy, or review password history."
            },
            style = MaterialTheme.typography.bodyMedium,
            color = semantic.mutedText,
        )

        Row(horizontalArrangement = Arrangement.spacedBy(10.dp)) {
            Button(
                onClick = onAddCredential,
                shape = RoundedCornerShape(10.dp),
            ) {
                Icon(
                    imageVector = Icons.Outlined.Add,
                    contentDescription = null,
                    modifier = Modifier.size(18.dp),
                )
                Spacer(modifier = Modifier.width(6.dp))
                Text("Add credential")
            }
            OutlinedButton(
                onClick = onImportFile,
                shape = RoundedCornerShape(10.dp),
            ) {
                Icon(
                    imageVector = Icons.Outlined.FileUpload,
                    contentDescription = null,
                    modifier = Modifier.size(18.dp),
                )
                Spacer(modifier = Modifier.width(6.dp))
                Text("Import .enc")
            }
        }

        Row(
            modifier = Modifier.fillMaxWidth(),
            horizontalArrangement = Arrangement.spacedBy(10.dp),
        ) {
            StatSummaryCard(
                label = "Total",
                value = health.total.toString(),
                accent = MaterialTheme.colorScheme.onSurface,
                modifier = Modifier.weight(1f),
            )
            val healthScoreInt = health.healthScore.toInt()
            StatSummaryCard(
                label = "Health",
                value = "$healthScoreInt%",
                accent = semantic.healthScoreColor(healthScoreInt),
                modifier = Modifier.weight(1f),
            )
            StatSummaryCard(
                label = "Weak",
                value = health.weakCount.toString(),
                accent = if (health.weakCount > 0u) semantic.danger else semantic.mutedText,
                modifier = Modifier.weight(1f),
            )
            StatSummaryCard(
                label = "Reused",
                value = health.reusedCount.toString(),
                accent = if (health.reusedCount > 0u) semantic.warning else semantic.mutedText,
                modifier = Modifier.weight(1f),
            )
        }

        Surface(
            modifier = Modifier.fillMaxWidth(),
            shape = RoundedCornerShape(12.dp),
            color = semantic.surfaceSubtle,
            border = BorderStroke(1.dp, semantic.borderSubtle),
        ) {
            Row(
                modifier = Modifier.padding(16.dp),
                horizontalArrangement = Arrangement.spacedBy(12.dp),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                Icon(
                    imageVector = Icons.Outlined.Shield,
                    contentDescription = null,
                    tint = MaterialTheme.colorScheme.primary,
                    modifier = Modifier.size(22.dp),
                )
                Column(verticalArrangement = Arrangement.spacedBy(2.dp)) {
                    Text(
                        text = "Hardware & Screen Protection Active",
                        style = MaterialTheme.typography.titleMedium,
                    )
                    Text(
                        text = "Screenshots and app-switcher previews are blocked via FLAG_SECURE. Copied passwords auto-clear from the clipboard after 25s, and inactive sessions lock automatically after 5 minutes.",
                        style = MaterialTheme.typography.bodySmall,
                        color = semantic.mutedText,
                    )
                }
            }
        }
    }
}

@Composable
private fun StatSummaryCard(
    label: String,
    value: String,
    accent: Color,
    modifier: Modifier = Modifier,
) {
    val semantic = SekretsTheme.colors
    Surface(
        modifier = modifier,
        shape = RoundedCornerShape(12.dp),
        color = semantic.surfaceSubtle,
        border = BorderStroke(1.dp, semantic.borderSubtle),
    ) {
        Column(
            modifier = Modifier.padding(12.dp),
            verticalArrangement = Arrangement.spacedBy(2.dp),
        ) {
            Text(
                text = label,
                style = MaterialTheme.typography.labelSmall,
                color = semantic.mutedText,
            )
            Text(
                text = value,
                style = MaterialTheme.typography.titleLarge,
                color = accent,
            )
        }
    }
}

@Composable
fun CredentialDetailPane(
    credential: FfiCredential,
    passwordRevealed: Boolean,
    revealedHistoryIndices: Set<Int>,
    copyFeedback: CopyFeedback?,
    onToggleReveal: () -> Unit,
    onToggleHistoryReveal: (Int) -> Unit,
    onCopyUsername: (String) -> Unit,
    onCopyPassword: (String) -> Unit,
    onCopyHistoryPassword: (Int, String) -> Unit,
    onEdit: () -> Unit,
    onDelete: () -> Unit,
    modifier: Modifier = Modifier,
) {
    val semantic = SekretsTheme.colors
    val userCopied = copyFeedback?.kind == CopyTargetKind.USERNAME
    val pwCopied = copyFeedback?.kind == CopyTargetKind.PASSWORD

    Column(
        modifier = modifier
            .fillMaxSize()
            .verticalScroll(rememberScrollState())
            .padding(horizontal = 20.dp, vertical = 16.dp),
        verticalArrangement = Arrangement.spacedBy(16.dp),
    ) {
        // Header with Account, Username + Copy Username, and Edit/Delete actions
        Column(verticalArrangement = Arrangement.spacedBy(10.dp)) {
            Text(
                text = credential.account,
                style = MaterialTheme.typography.headlineSmall,
            )

            Row(
                modifier = Modifier.fillMaxWidth(),
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.spacedBy(8.dp),
            ) {
                Text(
                    text = credential.username,
                    style = MaterialTheme.typography.bodyLarge,
                    color = semantic.mutedText,
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis,
                    modifier = Modifier.weight(1f, fill = false),
                )
                TextButton(
                    onClick = { onCopyUsername(credential.username) },
                    contentPadding = PaddingValues(horizontal = 10.dp, vertical = 4.dp),
                ) {
                    Icon(
                        imageVector = if (userCopied) Icons.Outlined.Check else Icons.Outlined.ContentCopy,
                        contentDescription = null,
                        tint = if (userCopied) semantic.success else semantic.mutedText,
                        modifier = Modifier.size(15.dp),
                    )
                    Spacer(modifier = Modifier.width(4.dp))
                    Text(
                        text = if (userCopied) "Copied" else "Copy username",
                        style = MaterialTheme.typography.labelMedium,
                        color = if (userCopied) semantic.success else MaterialTheme.colorScheme.primary,
                    )
                }
            }

            Row(horizontalArrangement = Arrangement.spacedBy(10.dp)) {
                FilledTonalButton(
                    onClick = onEdit,
                    shape = RoundedCornerShape(10.dp),
                ) {
                    Icon(
                        imageVector = Icons.Outlined.Edit,
                        contentDescription = null,
                        modifier = Modifier.size(16.dp),
                    )
                    Spacer(modifier = Modifier.width(6.dp))
                    Text("Edit")
                }

                OutlinedButton(
                    onClick = onDelete,
                    shape = RoundedCornerShape(10.dp),
                    colors = ButtonDefaults.outlinedButtonColors(contentColor = semantic.danger),
                    border = BorderStroke(1.dp, semantic.danger.copy(alpha = 0.5f)),
                ) {
                    Icon(
                        imageVector = Icons.Outlined.Delete,
                        contentDescription = null,
                        modifier = Modifier.size(16.dp),
                    )
                    Spacer(modifier = Modifier.width(6.dp))
                    Text("Delete")
                }
            }
        }

        // Masked / Revealed Password Chip
        Surface(
            modifier = Modifier.fillMaxWidth(),
            shape = RoundedCornerShape(12.dp),
            color = MaterialTheme.colorScheme.background,
            border = BorderStroke(1.dp, semantic.borderStrong),
        ) {
            Row(
                modifier = Modifier
                    .fillMaxWidth()
                    .padding(horizontal = 14.dp, vertical = 12.dp),
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.spacedBy(6.dp),
            ) {
                Text(
                    text = if (passwordRevealed) credential.password else "••••••••••••",
                    style = MaterialTheme.typography.titleLarge.copy(
                        fontFamily = MonospaceFont,
                        fontSize = 18.sp,
                    ),
                    modifier = Modifier.weight(1f),
                )

                IconButton(onClick = onToggleReveal) {
                    Icon(
                        imageVector = if (passwordRevealed) Icons.Outlined.VisibilityOff else Icons.Outlined.Visibility,
                        contentDescription = if (passwordRevealed) "Hide password" else "Show password",
                        tint = semantic.mutedText,
                    )
                }

                FilledTonalButton(
                    onClick = { onCopyPassword(credential.password) },
                    contentPadding = PaddingValues(horizontal = 12.dp, vertical = 8.dp),
                    shape = RoundedCornerShape(8.dp),
                ) {
                    Icon(
                        imageVector = if (pwCopied) Icons.Outlined.Check else Icons.Outlined.ContentCopy,
                        contentDescription = null,
                        tint = if (pwCopied) semantic.success else MaterialTheme.colorScheme.onSecondaryContainer,
                        modifier = Modifier.size(16.dp),
                    )
                    Spacer(modifier = Modifier.width(5.dp))
                    Text(
                        text = if (pwCopied) "Copied" else "Copy",
                        style = MaterialTheme.typography.labelMedium,
                        color = if (pwCopied) semantic.success else MaterialTheme.colorScheme.onSecondaryContainer,
                    )
                }
            }
        }

        // Strength & Usage Analytics Card
        DetailAnalyticsCard(credential = credential)

        // Interactive Password History Card
        DetailHistoryCard(
            history = credential.history,
            revealedIndices = revealedHistoryIndices,
            copyFeedback = copyFeedback,
            onToggleReveal = onToggleHistoryReveal,
            onCopyPassword = onCopyHistoryPassword,
        )
    }
}

@Composable
private fun DetailAnalyticsCard(credential: FfiCredential) {
    val semantic = SekretsTheme.colors
    val score = credential.strengthScore.toInt().coerceIn(0, 4)
    val litSegments = (score + 1).coerceIn(1, 5)
    val scoreColor = semantic.strengthColor(score)

    Surface(
        modifier = Modifier.fillMaxWidth(),
        shape = RoundedCornerShape(12.dp),
        color = semantic.surfaceSubtle,
        border = BorderStroke(1.dp, semantic.borderSubtle),
    ) {
        Column(
            modifier = Modifier.padding(16.dp),
            verticalArrangement = Arrangement.spacedBy(10.dp),
        ) {
            Row(
                modifier = Modifier.fillMaxWidth(),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                Text(
                    text = "Strength & Usage",
                    style = MaterialTheme.typography.titleMedium,
                )
                Spacer(modifier = Modifier.weight(1f))
                Text(
                    text = credential.strengthLabel,
                    style = MaterialTheme.typography.labelMedium,
                    color = scoreColor,
                )
            }

            Row(
                modifier = Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.spacedBy(5.dp),
            ) {
                repeat(5) { idx ->
                    val segColor = if (idx < litSegments) {
                        scoreColor
                    } else {
                        semantic.borderStrong.copy(alpha = 0.45f)
                    }
                    Box(
                        modifier = Modifier
                            .weight(1f)
                            .height(6.dp)
                            .clip(RoundedCornerShape(999.dp))
                            .background(segColor),
                    )
                }
            }

            Text(
                text = "Estimated offline crack time: ${credential.crackTimeDisplay}",
                style = MaterialTheme.typography.bodySmall,
                color = semantic.mutedText,
            )

            if (credential.reuseCount > 0u) {
                val count = credential.reuseCount
                StatusBanner(
                    message = "Reused across $count other credential${if (count == 1u) "" else "s"} — consider generating a unique password.",
                    tone = BannerTone.WARNING,
                    icon = Icons.Outlined.WarningAmber,
                )
            }

            if (credential.isStale) {
                StatusBanner(
                    message = "Password is older than 90 days (${credential.relativeAge}). Consider rotating it.",
                    tone = BannerTone.INFO,
                )
            }

            HorizontalDivider(color = semantic.borderSubtle)

            Row(
                modifier = Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.spacedBy(16.dp),
            ) {
                Column(
                    modifier = Modifier.weight(1f),
                    verticalArrangement = Arrangement.spacedBy(2.dp),
                ) {
                    Text(
                        text = "Last changed",
                        style = MaterialTheme.typography.labelSmall,
                        color = semantic.mutedText,
                    )
                    Text(
                        text = "${credential.formattedLocal} (${credential.relativeAge})",
                        style = MaterialTheme.typography.bodySmall,
                    )
                }
                Column(verticalArrangement = Arrangement.spacedBy(2.dp)) {
                    Text(
                        text = "History",
                        style = MaterialTheme.typography.labelSmall,
                        color = semantic.mutedText,
                    )
                    val changes = credential.changeCount
                    Text(
                        text = "$changes previous password${if (changes == 1u) "" else "s"}",
                        style = MaterialTheme.typography.bodySmall,
                    )
                }
            }
        }
    }
}

@Composable
private fun DetailHistoryCard(
    history: List<FfiHistoryEntry>,
    revealedIndices: Set<Int>,
    copyFeedback: CopyFeedback?,
    onToggleReveal: (Int) -> Unit,
    onCopyPassword: (Int, String) -> Unit,
) {
    val semantic = SekretsTheme.colors

    Surface(
        modifier = Modifier.fillMaxWidth(),
        shape = RoundedCornerShape(12.dp),
        color = semantic.surfaceSubtle,
        border = BorderStroke(1.dp, semantic.borderSubtle),
    ) {
        Column(
            modifier = Modifier.padding(16.dp),
            verticalArrangement = Arrangement.spacedBy(10.dp),
        ) {
            Row(
                modifier = Modifier.fillMaxWidth(),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                Text(
                    text = "Password history",
                    style = MaterialTheme.typography.titleMedium,
                )
                Spacer(modifier = Modifier.weight(1f))
                Text(
                    text = "${history.size} recorded",
                    style = MaterialTheme.typography.bodySmall,
                    color = semantic.mutedText,
                )
            }

            if (history.isEmpty()) {
                Text(
                    text = "No previous passwords recorded yet.",
                    style = MaterialTheme.typography.bodySmall,
                    color = semantic.mutedText,
                )
            } else {
                history.forEachIndexed { idx, entry ->
                    val isRevealed = idx in revealedIndices
                    val isCopied = copyFeedback?.kind == CopyTargetKind.HISTORY &&
                        copyFeedback.historyIndex == idx
                    val entryScore = entry.strengthScore.toInt().coerceIn(0, 4)

                    Surface(
                        modifier = Modifier.fillMaxWidth(),
                        shape = RoundedCornerShape(10.dp),
                        color = semantic.surfaceElevated,
                        border = BorderStroke(1.dp, semantic.borderSubtle),
                    ) {
                        Row(
                            modifier = Modifier.padding(12.dp),
                            verticalAlignment = Alignment.CenterVertically,
                            horizontalArrangement = Arrangement.spacedBy(8.dp),
                        ) {
                            Column(
                                modifier = Modifier.weight(1f),
                                verticalArrangement = Arrangement.spacedBy(3.dp),
                            ) {
                                Row(
                                    verticalAlignment = Alignment.CenterVertically,
                                    horizontalArrangement = Arrangement.spacedBy(6.dp),
                                ) {
                                    Text(
                                        text = "v${idx + 1}",
                                        style = MaterialTheme.typography.labelMedium.copy(fontFamily = MonospaceFont),
                                        color = semantic.mutedText,
                                    )
                                    Text(
                                        text = entry.strengthLabel,
                                        style = MaterialTheme.typography.labelSmall,
                                        color = semantic.strengthColor(entryScore),
                                    )
                                    Text(
                                        text = "· ${entry.relativeAge}",
                                        style = MaterialTheme.typography.labelSmall,
                                        color = semantic.mutedText,
                                    )
                                }

                                Text(
                                    text = if (isRevealed) entry.password else "••••••••",
                                    style = MaterialTheme.typography.bodyMedium.copy(fontFamily = MonospaceFont),
                                )

                                Text(
                                    text = entry.formattedLocal,
                                    style = MaterialTheme.typography.labelSmall,
                                    color = semantic.mutedText,
                                )
                            }

                            IconButton(onClick = { onToggleReveal(idx) }) {
                                Icon(
                                    imageVector = if (isRevealed) Icons.Outlined.VisibilityOff else Icons.Outlined.Visibility,
                                    contentDescription = if (isRevealed) "Hide historical password" else "Reveal historical password",
                                    tint = semantic.mutedText,
                                    modifier = Modifier.size(19.dp),
                                )
                            }

                            OutlinedButton(
                                onClick = { onCopyPassword(idx, entry.password) },
                                contentPadding = PaddingValues(horizontal = 10.dp, vertical = 6.dp),
                                shape = RoundedCornerShape(8.dp),
                            ) {
                                Icon(
                                    imageVector = if (isCopied) Icons.Outlined.Check else Icons.Outlined.ContentCopy,
                                    contentDescription = null,
                                    tint = if (isCopied) semantic.success else MaterialTheme.colorScheme.primary,
                                    modifier = Modifier.size(15.dp),
                                )
                                Spacer(modifier = Modifier.width(4.dp))
                                Text(
                                    text = if (isCopied) "Copied" else "Copy",
                                    style = MaterialTheme.typography.labelSmall,
                                    color = if (isCopied) semantic.success else MaterialTheme.colorScheme.primary,
                                )
                            }
                        }
                    }
                }
            }
        }
    }
}
