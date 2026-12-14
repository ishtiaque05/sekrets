package com.ishtiaque05.sekrets.ui.screens

import androidx.activity.compose.BackHandler
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.automirrored.outlined.ArrowBack
import androidx.compose.material.icons.outlined.Add
import androidx.compose.material.icons.outlined.Close
import androidx.compose.material.icons.outlined.DarkMode
import androidx.compose.material.icons.outlined.FileDownload
import androidx.compose.material.icons.outlined.FileUpload
import androidx.compose.material.icons.outlined.History
import androidx.compose.material.icons.outlined.Key
import androidx.compose.material.icons.outlined.LightMode
import androidx.compose.material.icons.outlined.Lock
import androidx.compose.material.icons.outlined.MoreVert
import androidx.compose.material.icons.outlined.Search
import androidx.compose.material.icons.outlined.Settings
import androidx.compose.material.icons.outlined.Shield
import androidx.compose.material.icons.outlined.WarningAmber
import androidx.compose.material3.Button
import androidx.compose.material3.ButtonDefaults
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.DropdownMenu
import androidx.compose.material3.DropdownMenuItem
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.FilterChip
import androidx.compose.material3.FilterChipDefaults
import androidx.compose.material3.FloatingActionButton
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Scaffold
import androidx.compose.material3.SnackbarHost
import androidx.compose.material3.SnackbarHostState
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.material3.TopAppBar
import androidx.compose.material3.TopAppBarDefaults
import androidx.compose.material3.VerticalDivider
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import com.ishtiaque05.sekrets.data.ThemeMode
import com.ishtiaque05.sekrets.ui.AppScreen
import com.ishtiaque05.sekrets.ui.CredentialKey
import com.ishtiaque05.sekrets.ui.components.ClipboardCountdownBar
import com.ishtiaque05.sekrets.ui.components.PillBadge
import com.ishtiaque05.sekrets.ui.components.SekretsBrandEmblem
import com.ishtiaque05.sekrets.ui.components.VaultFormatBadge
import com.ishtiaque05.sekrets.ui.theme.SekretsTheme
import uniffi.sekrets_ffi.FfiCredential
import uniffi.sekrets_ffi.FfiHealthFilter
import uniffi.sekrets_ffi.FfiVaultHealth

@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun VaultScreen(
    state: AppScreen.Unlocked,
    themeMode: ThemeMode,
    clipboardRemainingSeconds: Int?,
    snackbarHostState: SnackbarHostState,
    onToggleTheme: () -> Unit,
    onLockNow: () -> Unit,
    onSearchChanged: (String) -> Unit,
    onFilterSelected: (FfiHealthFilter) -> Unit,
    onResetFilters: () -> Unit,
    onSelectCredential: (String, String) -> Unit,
    onClearSelection: () -> Unit,
    onToggleReveal: () -> Unit,
    onToggleHistoryReveal: (Int) -> Unit,
    onCopyUsername: (String) -> Unit,
    onCopyPassword: (String) -> Unit,
    onCopyHistoryPassword: (Int, String) -> Unit,
    onClearClipboardNow: () -> Unit,
    onUpgradeToV2: () -> Unit,
    onDismissUpgradeBanner: () -> Unit,
    onNavigateToAdd: () -> Unit,
    onNavigateToEdit: (String, String) -> Unit,
    onRequestDelete: (String, String) -> Unit,
    onNavigateToImport: () -> Unit,
    onExportBackupUri: (android.net.Uri) -> Unit,
    onNavigateToVersions: () -> Unit,
    onNavigateToChangeMasterPassword: () -> Unit,
    onNavigateToSettings: () -> Unit,
) {
    val semantic = SekretsTheme.colors
    var menuExpanded by remember { mutableStateOf(false) }
    val exportLauncher = rememberLauncherForActivityResult(
        contract = ActivityResultContracts.CreateDocument("application/octet-stream"),
    ) { uri ->
        if (uri != null) {
            onExportBackupUri(uri)
        }
    }

    BoxWithConstraints(modifier = Modifier.fillMaxSize()) {
        val isWideLayout = maxWidth >= 600.dp
        val compactShowingDetail = !isWideLayout && state.selectedCredential != null

        if (compactShowingDetail) {
            BackHandler { onClearSelection() }
        }

        Scaffold(
            snackbarHost = { SnackbarHost(hostState = snackbarHostState) },
            topBar = {
                if (compactShowingDetail) {
                    TopAppBar(
                        colors = TopAppBarDefaults.topAppBarColors(
                            containerColor = semantic.surfaceElevated,
                        ),
                        navigationIcon = {
                            IconButton(onClick = onClearSelection) {
                                Icon(
                                    imageVector = Icons.AutoMirrored.Outlined.ArrowBack,
                                    contentDescription = "Back to vault list",
                                )
                            }
                        },
                        title = {
                            Text(
                                text = state.selectedCredential?.account ?: "Credential",
                                maxLines = 1,
                                overflow = TextOverflow.Ellipsis,
                            )
                        },
                        actions = {
                            IconButton(onClick = onLockNow) {
                                Icon(
                                    imageVector = Icons.Outlined.Lock,
                                    contentDescription = "Lock vault",
                                )
                            }
                        },
                    )
                } else {
                    TopAppBar(
                        colors = TopAppBarDefaults.topAppBarColors(
                            containerColor = semantic.surfaceElevated,
                        ),
                        title = {
                            Row(
                                verticalAlignment = Alignment.CenterVertically,
                                horizontalArrangement = Arrangement.spacedBy(8.dp),
                            ) {
                                SekretsBrandEmblem(size = 28.dp)
                                Text(
                                    text = "Sekrets",
                                    maxLines = 1,
                                )
                                VaultFormatBadge(format = state.format)
                            }
                        },
                        actions = {
                            IconButton(onClick = onLockNow) {
                                Icon(
                                    imageVector = Icons.Outlined.Lock,
                                    contentDescription = "Lock now",
                                )
                            }
                            Box {
                                IconButton(onClick = { menuExpanded = true }) {
                                    Icon(
                                        imageVector = Icons.Outlined.MoreVert,
                                        contentDescription = "More actions",
                                    )
                                }
                                DropdownMenu(
                                    expanded = menuExpanded,
                                    onDismissRequest = { menuExpanded = false },
                                ) {
                                    DropdownMenuItem(
                                        text = { Text("Import .enc") },
                                        leadingIcon = {
                                            Icon(Icons.Outlined.FileUpload, contentDescription = null)
                                        },
                                        onClick = {
                                            menuExpanded = false
                                            onNavigateToImport()
                                        },
                                    )
                                    DropdownMenuItem(
                                        text = { Text("Export .enc backup") },
                                        leadingIcon = {
                                            Icon(Icons.Outlined.FileDownload, contentDescription = null)
                                        },
                                        onClick = {
                                            menuExpanded = false
                                            exportLauncher.launch("sekrets-backup.enc")
                                        },
                                    )
                                    DropdownMenuItem(
                                        text = { Text("Version snapshots") },
                                        leadingIcon = {
                                            Icon(Icons.Outlined.History, contentDescription = null)
                                        },
                                        onClick = {
                                            menuExpanded = false
                                            onNavigateToVersions()
                                        },
                                    )
                                    DropdownMenuItem(
                                        text = { Text("Change master password") },
                                        leadingIcon = {
                                            Icon(Icons.Outlined.Key, contentDescription = null)
                                        },
                                        onClick = {
                                            menuExpanded = false
                                            onNavigateToChangeMasterPassword()
                                        },
                                    )
                                    DropdownMenuItem(
                                        text = { Text("Security & Settings") },
                                        leadingIcon = {
                                            Icon(Icons.Outlined.Settings, contentDescription = null)
                                        },
                                        onClick = {
                                            menuExpanded = false
                                            onNavigateToSettings()
                                        },
                                    )
                                    HorizontalDivider()
                                    DropdownMenuItem(
                                        text = {
                                            Text(
                                                if (themeMode == ThemeMode.DARK) "Light theme" else "Dark theme",
                                            )
                                        },
                                        leadingIcon = {
                                            Icon(
                                                if (themeMode == ThemeMode.DARK) {
                                                    Icons.Outlined.LightMode
                                                } else {
                                                    Icons.Outlined.DarkMode
                                                },
                                                contentDescription = null,
                                            )
                                        },
                                        onClick = {
                                            menuExpanded = false
                                            onToggleTheme()
                                        },
                                    )
                                    DropdownMenuItem(
                                        text = { Text("Lock now") },
                                        leadingIcon = {
                                            Icon(Icons.Outlined.Lock, contentDescription = null)
                                        },
                                        onClick = {
                                            menuExpanded = false
                                            onLockNow()
                                        },
                                    )
                                }
                            }
                        },
                    )
                }
            },
            floatingActionButton = {
                if (!compactShowingDetail && !isWideLayout) {
                    FloatingActionButton(
                        onClick = onNavigateToAdd,
                        containerColor = MaterialTheme.colorScheme.primary,
                        contentColor = MaterialTheme.colorScheme.onPrimary,
                    ) {
                        Icon(
                            imageVector = Icons.Outlined.Add,
                            contentDescription = "Add credential",
                        )
                    }
                }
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
            Column(
                modifier = Modifier
                    .fillMaxSize()
                    .padding(innerPadding),
            ) {
                if (!compactShowingDetail &&
                    (state.needsCryptoUpgrade || state.needsMigration) &&
                    !state.upgradeBannerDismissed
                ) {
                    UpgradeVaultBanner(
                        needsCryptoUpgrade = state.needsCryptoUpgrade,
                        upgrading = state.upgradeInProgress,
                        onUpgrade = onUpgradeToV2,
                        onDismiss = onDismissUpgradeBanner,
                    )
                }

                if (compactShowingDetail) {
                    val selected = state.selectedCredential!!
                    CredentialDetailPane(
                        credential = selected,
                        passwordRevealed = state.passwordRevealed,
                        revealedHistoryIndices = state.revealedHistoryIndices,
                        copyFeedback = state.copyFeedback,
                        onToggleReveal = onToggleReveal,
                        onToggleHistoryReveal = onToggleHistoryReveal,
                        onCopyUsername = onCopyUsername,
                        onCopyPassword = onCopyPassword,
                        onCopyHistoryPassword = onCopyHistoryPassword,
                        onEdit = { onNavigateToEdit(selected.account, selected.username) },
                        onDelete = { onRequestDelete(selected.account, selected.username) },
                    )
                } else if (isWideLayout) {
                    Row(modifier = Modifier.fillMaxSize()) {
                        CredentialListPane(
                            state = state,
                            showInlineAddButton = true,
                            onSearchChanged = onSearchChanged,
                            onFilterSelected = onFilterSelected,
                            onResetFilters = onResetFilters,
                            onSelectCredential = onSelectCredential,
                            onAddCredential = onNavigateToAdd,
                            modifier = Modifier
                                .width(340.dp)
                                .fillMaxHeight()
                                .background(semantic.surfaceSubtle),
                        )

                        VerticalDivider(color = semantic.borderSubtle)

                        Box(
                            modifier = Modifier
                                .weight(1f)
                                .fillMaxHeight(),
                        ) {
                            val selected = state.selectedCredential
                            if (selected != null) {
                                CredentialDetailPane(
                                    credential = selected,
                                    passwordRevealed = state.passwordRevealed,
                                    revealedHistoryIndices = state.revealedHistoryIndices,
                                    copyFeedback = state.copyFeedback,
                                    onToggleReveal = onToggleReveal,
                                    onToggleHistoryReveal = onToggleHistoryReveal,
                                    onCopyUsername = onCopyUsername,
                                    onCopyPassword = onCopyPassword,
                                    onCopyHistoryPassword = onCopyHistoryPassword,
                                    onEdit = { onNavigateToEdit(selected.account, selected.username) },
                                    onDelete = { onRequestDelete(selected.account, selected.username) },
                                )
                            } else {
                                EmptyDetailOverview(
                                    totalCount = state.totalCount,
                                    health = state.health,
                                    onAddCredential = onNavigateToAdd,
                                    onImportFile = onNavigateToImport,
                                )
                            }
                        }
                    }
                } else {
                    CredentialListPane(
                        state = state,
                        showInlineAddButton = false,
                        onSearchChanged = onSearchChanged,
                        onFilterSelected = onFilterSelected,
                        onResetFilters = onResetFilters,
                        onSelectCredential = onSelectCredential,
                        onAddCredential = onNavigateToAdd,
                        modifier = Modifier.fillMaxSize(),
                    )
                }
            }
        }
    }
}

@Composable
private fun UpgradeVaultBanner(
    needsCryptoUpgrade: Boolean,
    upgrading: Boolean,
    onUpgrade: () -> Unit,
    onDismiss: () -> Unit,
) {
    val semantic = SekretsTheme.colors
    val desc = if (needsCryptoUpgrade) {
        "This vault uses Legacy v1 (AES-256-GCM). Upgrade to Quantum-Hardened v2 (Argon2id + AES-256-GCM + XChaCha20-Poly1305); an automatic backup is saved in Versions first."
    } else {
        "This vault uses a legacy payload format. Upgrade to structured Quantum-Hardened v2; an automatic backup is saved in Versions first."
    }

    Surface(
        modifier = Modifier
            .fillMaxWidth()
            .padding(horizontal = 12.dp, vertical = 8.dp),
        shape = RoundedCornerShape(12.dp),
        color = semantic.warning.copy(alpha = 0.12f),
        border = BorderStroke(1.dp, semantic.warning.copy(alpha = 0.35f)),
    ) {
        Column(
            modifier = Modifier.padding(12.dp),
            verticalArrangement = Arrangement.spacedBy(8.dp),
        ) {
            Row(
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.spacedBy(8.dp),
            ) {
                Icon(
                    imageVector = Icons.Outlined.WarningAmber,
                    contentDescription = null,
                    tint = semantic.warning,
                    modifier = Modifier.size(18.dp),
                )
                Text(
                    text = "Upgrade available: Quantum-Hardened v2",
                    style = MaterialTheme.typography.titleMedium,
                    color = semantic.warning,
                )
            }
            Text(
                text = desc,
                style = MaterialTheme.typography.bodySmall,
                color = MaterialTheme.colorScheme.onSurface,
            )
            Row(
                horizontalArrangement = Arrangement.spacedBy(8.dp),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                Button(
                    onClick = onUpgrade,
                    enabled = !upgrading,
                    contentPadding = PaddingValues(horizontal = 14.dp, vertical = 6.dp),
                    shape = RoundedCornerShape(8.dp),
                ) {
                    if (upgrading) {
                        CircularProgressIndicator(
                            modifier = Modifier.size(15.dp),
                            strokeWidth = 2.dp,
                            color = MaterialTheme.colorScheme.onPrimary,
                        )
                        Spacer(modifier = Modifier.width(6.dp))
                        Text("Upgrading…", style = MaterialTheme.typography.labelMedium)
                    } else {
                        Text("Upgrade to v2", style = MaterialTheme.typography.labelMedium)
                    }
                }
                TextButton(
                    onClick = onDismiss,
                    enabled = !upgrading,
                ) {
                    Text("Dismiss", style = MaterialTheme.typography.labelMedium)
                }
            }
        }
    }
}

@Composable
private fun VaultHealthCard(
    health: FfiVaultHealth,
    activeFilter: FfiHealthFilter,
    onFilterSelected: (FfiHealthFilter) -> Unit,
) {
    val semantic = SekretsTheme.colors
    val scoreInt = health.healthScore.toInt().coerceIn(0, 100)
    val scoreColor = semantic.healthScoreColor(scoreInt)

    Surface(
        modifier = Modifier.fillMaxWidth(),
        shape = RoundedCornerShape(12.dp),
        color = semantic.surfaceElevated,
        border = BorderStroke(1.dp, semantic.borderSubtle),
    ) {
        Column(
            modifier = Modifier.padding(horizontal = 12.dp, vertical = 10.dp),
            verticalArrangement = Arrangement.spacedBy(8.dp),
        ) {
            Row(
                modifier = Modifier.fillMaxWidth(),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                PillBadge(
                    label = "Health $scoreInt%",
                    accent = scoreColor,
                    icon = Icons.Outlined.Shield,
                )
                Spacer(modifier = Modifier.weight(1f))
                Text(
                    text = "${health.strongCount} strong",
                    style = MaterialTheme.typography.bodySmall,
                    color = semantic.mutedText,
                )
            }

            Row(
                modifier = Modifier
                    .fillMaxWidth()
                    .horizontalScroll(rememberScrollState()),
                horizontalArrangement = Arrangement.spacedBy(6.dp),
            ) {
                HealthFilterChip(
                    label = "All (${health.total})",
                    selected = activeFilter == FfiHealthFilter.ALL,
                    accent = MaterialTheme.colorScheme.primary,
                    onClick = { onFilterSelected(FfiHealthFilter.ALL) },
                )
                HealthFilterChip(
                    label = "Weak (${health.weakCount})",
                    selected = activeFilter == FfiHealthFilter.WEAK,
                    accent = semantic.danger,
                    onClick = { onFilterSelected(FfiHealthFilter.WEAK) },
                )
                HealthFilterChip(
                    label = "Reused (${health.reusedCount})",
                    selected = activeFilter == FfiHealthFilter.REUSED,
                    accent = semantic.warning,
                    onClick = { onFilterSelected(FfiHealthFilter.REUSED) },
                )
                HealthFilterChip(
                    label = "Stale >90d (${health.staleCount})",
                    selected = activeFilter == FfiHealthFilter.STALE,
                    accent = semantic.info,
                    onClick = { onFilterSelected(FfiHealthFilter.STALE) },
                )
            }
        }
    }
}

@Composable
private fun HealthFilterChip(
    label: String,
    selected: Boolean,
    accent: Color,
    onClick: () -> Unit,
) {
    FilterChip(
        selected = selected,
        onClick = onClick,
        label = {
            Text(
                text = label,
                style = MaterialTheme.typography.labelMedium,
            )
        },
        colors = FilterChipDefaults.filterChipColors(
            selectedContainerColor = accent.copy(alpha = 0.16f),
            selectedLabelColor = accent,
        ),
        border = FilterChipDefaults.filterChipBorder(
            enabled = true,
            selected = selected,
            selectedBorderColor = accent.copy(alpha = 0.45f),
        ),
    )
}

@Composable
private fun CredentialListPane(
    state: AppScreen.Unlocked,
    showInlineAddButton: Boolean,
    onSearchChanged: (String) -> Unit,
    onFilterSelected: (FfiHealthFilter) -> Unit,
    onResetFilters: () -> Unit,
    onSelectCredential: (String, String) -> Unit,
    onAddCredential: () -> Unit,
    modifier: Modifier = Modifier,
) {
    val semantic = SekretsTheme.colors

    Column(
        modifier = modifier.padding(horizontal = 12.dp, vertical = 10.dp),
        verticalArrangement = Arrangement.spacedBy(10.dp),
    ) {
        VaultHealthCard(
            health = state.health,
            activeFilter = state.filter,
            onFilterSelected = onFilterSelected,
        )

        Row(
            modifier = Modifier.fillMaxWidth(),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(8.dp),
        ) {
            OutlinedTextField(
                value = state.query,
                onValueChange = onSearchChanged,
                modifier = Modifier.weight(1f),
                singleLine = true,
                placeholder = { Text("Search accounts or usernames…") },
                leadingIcon = {
                    Icon(
                        imageVector = Icons.Outlined.Search,
                        contentDescription = null,
                        tint = semantic.mutedText,
                    )
                },
                trailingIcon = {
                    if (state.query.isNotEmpty()) {
                        IconButton(onClick = { onSearchChanged("") }) {
                            Icon(
                                imageVector = Icons.Outlined.Close,
                                contentDescription = "Clear search",
                                tint = semantic.mutedText,
                            )
                        }
                    }
                },
                shape = RoundedCornerShape(10.dp),
            )

            if (showInlineAddButton) {
                Button(
                    onClick = onAddCredential,
                    modifier = Modifier.height(52.dp),
                    shape = RoundedCornerShape(10.dp),
                    contentPadding = PaddingValues(horizontal = 14.dp),
                ) {
                    Icon(
                        imageVector = Icons.Outlined.Add,
                        contentDescription = null,
                        modifier = Modifier.size(18.dp),
                    )
                    Spacer(modifier = Modifier.width(4.dp))
                    Text("New")
                }
            }
        }

        val total = state.totalCount
        val countCaption = if (state.query.isEmpty() && state.filter == FfiHealthFilter.ALL) {
            "$total credential${if (total == 1u) "" else "s"}"
        } else {
            "${state.credentials.size} of $total"
        }
        Text(
            text = countCaption,
            style = MaterialTheme.typography.labelSmall,
            color = semantic.mutedText,
            modifier = Modifier.padding(horizontal = 4.dp),
        )

        if (state.credentials.isEmpty()) {
            Box(
                modifier = Modifier
                    .fillMaxWidth()
                    .weight(1f),
                contentAlignment = Alignment.Center,
            ) {
                Column(
                    horizontalAlignment = Alignment.CenterHorizontally,
                    verticalArrangement = Arrangement.spacedBy(10.dp),
                    modifier = Modifier.padding(24.dp),
                ) {
                    Text(
                        text = if (total == 0u) {
                            "No credentials yet. Tap + to add one."
                        } else {
                            "No credentials match your search or filter."
                        },
                        style = MaterialTheme.typography.bodyMedium,
                        color = semantic.mutedText,
                    )
                    if (total > 0u && (state.query.isNotEmpty() || state.filter != FfiHealthFilter.ALL)) {
                        TextButton(onClick = onResetFilters) {
                            Text("Reset search & filter")
                        }
                    }
                }
            }
        } else {
            LazyColumn(
                modifier = Modifier
                    .fillMaxWidth()
                    .weight(1f),
                verticalArrangement = Arrangement.spacedBy(6.dp),
                contentPadding = PaddingValues(bottom = 84.dp),
            ) {
                items(
                    items = state.credentials,
                    key = { "${it.account}\u0000${it.username}" },
                ) { cred ->
                    val isSelected = state.selectedKey == CredentialKey(cred.account, cred.username)
                    CredentialListRow(
                        credential = cred,
                        selected = isSelected,
                        onClick = { onSelectCredential(cred.account, cred.username) },
                    )
                }
            }
        }
    }
}

@Composable
private fun CredentialListRow(
    credential: FfiCredential,
    selected: Boolean,
    onClick: () -> Unit,
) {
    val semantic = SekretsTheme.colors
    val score = credential.strengthScore.toInt().coerceIn(0, 4)
    val bgColor = if (selected) {
        MaterialTheme.colorScheme.primary.copy(alpha = 0.14f)
    } else {
        semantic.surfaceElevated
    }
    val borderColor = if (selected) {
        MaterialTheme.colorScheme.primary.copy(alpha = 0.55f)
    } else {
        semantic.borderSubtle
    }

    Surface(
        modifier = Modifier
            .fillMaxWidth()
            .clip(RoundedCornerShape(10.dp))
            .clickable(onClick = onClick),
        shape = RoundedCornerShape(10.dp),
        color = bgColor,
        border = BorderStroke(1.dp, borderColor),
    ) {
        Row(
            modifier = Modifier.padding(horizontal = 12.dp, vertical = 11.dp),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(12.dp),
        ) {
            Box(
                modifier = Modifier
                    .size(9.dp)
                    .clip(CircleShape)
                    .background(semantic.strengthColor(score)),
            )

            Column(
                modifier = Modifier.weight(1f),
                verticalArrangement = Arrangement.spacedBy(2.dp),
            ) {
                Text(
                    text = credential.account,
                    style = MaterialTheme.typography.bodyLarge,
                    fontWeight = FontWeight.Medium,
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis,
                )
                Text(
                    text = credential.username,
                    style = MaterialTheme.typography.bodySmall,
                    color = semantic.mutedText,
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis,
                )
            }

            Column(
                horizontalAlignment = Alignment.End,
                verticalArrangement = Arrangement.spacedBy(2.dp),
            ) {
                Text(
                    text = credential.relativeAge,
                    style = MaterialTheme.typography.labelSmall,
                    color = semantic.mutedText,
                )
                if (credential.reuseCount > 0u) {
                    Text(
                        text = "Reused",
                        style = MaterialTheme.typography.labelSmall,
                        color = semantic.warning,
                    )
                } else if (credential.isStale) {
                    Text(
                        text = "Stale",
                        style = MaterialTheme.typography.labelSmall,
                        color = semantic.info,
                    )
                }
            }
        }
    }
}
