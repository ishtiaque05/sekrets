import SwiftUI
import SekretsFFI

private enum ActiveVaultSheet: Identifiable {
    case addCredential
    case editCredential(FfiCredential)
    case importVault(URL?)
    case versions
    case changeMasterPassword
    case exportBackup
    case enableBiometrics

    var id: String {
        switch self {
        case .addCredential: return "add"
        case .editCredential(let c): return "edit:\(c.account):\(c.username)"
        case .importVault: return "import"
        case .versions: return "versions"
        case .changeMasterPassword: return "change-mp"
        case .exportBackup: return "export"
        case .enableBiometrics: return "enable-bio"
        }
    }
}

struct WorkspaceView: View {
    @EnvironmentObject private var vaultStore: VaultStore
    @AppStorage("sekrets.appearance") private var appearanceRaw: String = AppearanceMode.dark.rawValue

    @State private var activeSheet: ActiveVaultSheet?
    @State private var deleteCandidate: FfiCredential?
    @State private var columnVisibility: NavigationSplitViewVisibility = .all

    private var appearanceMode: AppearanceMode {
        AppearanceMode(rawValue: appearanceRaw) ?? .dark
    }

    var body: some View {
        NavigationSplitView(columnVisibility: $columnVisibility) {
            sidebarContent
                .navigationTitle("Sekrets")
                .navigationBarTitleDisplayMode(.inline)
                .searchable(
                    text: $vaultStore.searchQuery,
                    placement: .navigationBarDrawer(displayMode: .always),
                    prompt: "Search accounts or usernames"
                )
                .toolbar {
                    ToolbarItem(placement: .topBarLeading) {
                        VaultFormatBadgeView(format: vaultStore.vaultFormat)
                    }

                    ToolbarItemGroup(placement: .topBarTrailing) {
                        Button {
                            vaultStore.recordUserActivity()
                            activeSheet = .addCredential
                        } label: {
                            Image(systemName: "plus")
                        }
                        .accessibilityLabel("Add credential")

                        Button {
                            vaultStore.lock(reason: "Vault locked.")
                        } label: {
                            Image(systemName: "lock.fill")
                        }
                        .accessibilityLabel("Lock vault")

                        toolsMenu
                    }
                }
        } detail: {
            if let credential = vaultStore.selectedCredential {
                CredentialDetailView(
                    credential: credential,
                    onEdit: {
                        vaultStore.recordUserActivity()
                        activeSheet = .editCredential(credential)
                    },
                    onDelete: {
                        vaultStore.recordUserActivity()
                        deleteCandidate = credential
                    }
                )
            } else {
                EmptyStatePlaceholderView(
                    systemImage: vaultStore.credentials.isEmpty ? "lock.shield" : "key.viewfinder",
                    title: vaultStore.credentials.isEmpty ? "No matching credentials" : "Select a credential",
                    subtitle: emptyDetailSubtitle,
                    actionTitle: vaultStore.health?.total == 0 ? "Add First Credential" : nil,
                    action: vaultStore.health?.total == 0 ? {
                        vaultStore.recordUserActivity()
                        activeSheet = .addCredential
                    } : nil
                )
                .background(SekretsTheme.background.ignoresSafeArea())
            }
        }
        .navigationSplitViewStyle(.balanced)
        .safeAreaInset(edge: .bottom) {
            if let copyFeedback = vaultStore.copyFeedback {
                clipboardToast(copyFeedback)
                    .padding(.horizontal, 16)
                    .padding(.bottom, 8)
                    .transition(.move(edge: .bottom).combined(with: .opacity))
            }
        }
        .onChange(of: vaultStore.searchQuery) { _ in
            vaultStore.recordUserActivity()
            Task {
                await vaultStore.refreshCredentials()
            }
        }
        .onChange(of: vaultStore.selectedKey) { _ in
            vaultStore.recordUserActivity()
            Task {
                await vaultStore.refreshCredentials()
            }
        }
        .onChange(of: vaultStore.pendingExternalImportURL) { url in
            if let url, vaultStore.route == .unlocked {
                vaultStore.pendingExternalImportURL = nil
                activeSheet = .importVault(url)
            }
        }
        .onAppear {
            if let url = vaultStore.pendingExternalImportURL, vaultStore.route == .unlocked {
                vaultStore.pendingExternalImportURL = nil
                activeSheet = .importVault(url)
            }
        }
        .sheet(item: $activeSheet) { sheet in
            switch sheet {
            case .addCredential:
                CredentialEditorView(existingCredential: nil)
                    .environmentObject(vaultStore)
            case .editCredential(let credential):
                CredentialEditorView(existingCredential: credential)
                    .environmentObject(vaultStore)
            case .importVault(let externalURL):
                ImportVaultSheet(initialExternalURL: externalURL)
                    .environmentObject(vaultStore)
            case .versions:
                VersionsSheet()
                    .environmentObject(vaultStore)
            case .changeMasterPassword:
                ChangeMasterPasswordSheet()
                    .environmentObject(vaultStore)
            case .exportBackup:
                ExportVaultSheet()
                    .environmentObject(vaultStore)
            case .enableBiometrics:
                EnableBiometricsSheet()
                    .environmentObject(vaultStore)
            }
        }
        .alert(
            "Delete credential?",
            isPresented: Binding(
                get: { deleteCandidate != nil },
                set: { if !$0 { deleteCandidate = nil } }
            ),
            presenting: deleteCandidate
        ) { target in
            Button("Delete", role: .destructive) {
                Task {
                    await vaultStore.deleteCredential(account: target.account, username: target.username)
                }
            }
            Button("Cancel", role: .cancel) {}
        } message: { target in
            Text("This permanently removes \(target.account) (\(target.username)) from your vault. This cannot be undone.")
        }
    }

    private var emptyDetailSubtitle: String {
        if let health = vaultStore.health, health.total == 0 {
            return "Add your first credential or import an encrypted .enc backup from the menu."
        }
        if vaultStore.credentials.isEmpty {
            return "Try clearing your search query or switching health filter pills."
        }
        return "Choose an account from the list to inspect its password, strength metrics, and history."
    }

    private var toolsMenu: some View {
        Menu {
            Button {
                vaultStore.recordUserActivity()
                activeSheet = .importVault(nil)
            } label: {
                Label("Import .enc Vault", systemImage: "square.and.arrow.down")
            }

            Button {
                vaultStore.recordUserActivity()
                activeSheet = .versions
            } label: {
                Label("Version Snapshots", systemImage: "clock.arrow.circlepath")
            }

            Button {
                vaultStore.recordUserActivity()
                activeSheet = .exportBackup
            } label: {
                Label("Export .enc Backup", systemImage: "square.and.arrow.up")
            }

            Button {
                vaultStore.recordUserActivity()
                activeSheet = .changeMasterPassword
            } label: {
                Label("Change Master Password", systemImage: "key.horizontal")
            }

            Divider()

            if let bio = vaultStore.biometricKind {
                if vaultStore.isBiometricEnrolled {
                    Button(role: .destructive) {
                        vaultStore.disableBiometricUnlock()
                    } label: {
                        Label("Disable \(bio.displayName) Unlock", systemImage: bio.systemImage)
                    }
                } else {
                    Button {
                        vaultStore.recordUserActivity()
                        activeSheet = .enableBiometrics
                    } label: {
                        Label("Enable \(bio.displayName) Unlock", systemImage: bio.systemImage)
                    }
                }
            }

            Button {
                appearanceRaw = appearanceMode.next().rawValue
            } label: {
                Label("Theme: \(appearanceMode.label)", systemImage: appearanceMode.systemImage)
            }

            Divider()

            Button(role: .destructive) {
                vaultStore.lock(reason: "Vault locked.")
            } label: {
                Label("Lock Now", systemImage: "lock.fill")
            }
        } label: {
            Image(systemName: "ellipsis.circle")
        }
        .accessibilityLabel("Vault actions")
    }

    private var sidebarContent: some View {
        VStack(spacing: 0) {
            if let banner = vaultStore.statusBanner {
                StatusBannerView(tone: banner.tone, message: banner.text) {
                    vaultStore.statusBanner = nil
                }
                .padding(.horizontal, 12)
                .padding(.top, 10)
            }

            if vaultStore.needsUpgradeBanner {
                upgradeBanner
                    .padding(.horizontal, 12)
                    .padding(.top, 10)
            }

            if let health = vaultStore.health {
                healthSummarySection(health)
                    .padding(.horizontal, 12)
                    .padding(.vertical, 10)
            }

            Divider()
                .overlay(SekretsTheme.borderSubtle)

            if vaultStore.credentials.isEmpty {
                EmptyStatePlaceholderView(
                    systemImage: "magnifyingglass",
                    title: vaultStore.health?.total == 0 ? "Vault is empty" : "No matches",
                    subtitle: vaultStore.health?.total == 0
                        ? "Tap + above to store your first credential."
                        : "Adjust your search or health filter.",
                    actionTitle: vaultStore.activeFilter != .all ? "Show All" : nil,
                    action: vaultStore.activeFilter != .all ? {
                        vaultStore.selectFilter(.all)
                    } : nil
                )
            } else {
                List(selection: $vaultStore.selectedKey) {
                    ForEach(vaultStore.credentials, id: \.credentialKey) { cred in
                        CredentialListRow(credential: cred)
                            .tag(cred.credentialKey)
                            .listRowBackground(
                                (vaultStore.selectedKey == cred.credentialKey
                                    ? SekretsTheme.primary.opacity(0.14)
                                    : SekretsTheme.surfaceElevated)
                            )
                            .swipeActions(edge: .trailing, allowsFullSwipe: false) {
                                Button(role: .destructive) {
                                    deleteCandidate = cred
                                } label: {
                                    Label("Delete", systemImage: "trash")
                                }

                                Button {
                                    activeSheet = .editCredential(cred)
                                } label: {
                                    Label("Edit", systemImage: "pencil")
                                }
                                .tint(SekretsTheme.info)
                            }
                            .swipeActions(edge: .leading, allowsFullSwipe: true) {
                                Button {
                                    vaultStore.copySecret(
                                        cred.password,
                                        label: "\(cred.account) password",
                                        credentialKey: cred.credentialKey
                                    )
                                } label: {
                                    Label("Copy Password", systemImage: "doc.on.doc")
                                }
                                .tint(SekretsTheme.primary)
                            }
                    }
                }
                .listStyle(.plain)
                .scrollContentBackground(.hidden)
            }
        }
        .background(SekretsTheme.background.ignoresSafeArea())
    }

    private var upgradeBanner: some View {
        VStack(alignment: .leading, spacing: 10) {
            HStack(alignment: .top, spacing: 8) {
                Image(systemName: "exclamationmark.triangle.fill")
                    .foregroundStyle(SekretsTheme.warning)
                    .padding(.top, 2)

                VStack(alignment: .leading, spacing: 3) {
                    Text("Upgrade available: Quantum-Hardened v2")
                        .font(.subheadline.weight(.semibold))
                        .foregroundStyle(SekretsTheme.textPrimary)

                    Text(
                        vaultStore.needsCryptoUpgrade
                            ? "This vault uses Legacy v1 (AES-256-GCM). Upgrade to Argon2id + AES-256-GCM + XChaCha20-Poly1305; a backup snapshot is saved in Versions first."
                            : "This vault uses a legacy payload format. Upgrade to structured Quantum-Hardened v2; a backup snapshot is saved in Versions first."
                    )
                    .font(.caption)
                    .foregroundStyle(SekretsTheme.textMuted)
                }
            }

            HStack(spacing: 10) {
                Button {
                    Task {
                        await vaultStore.upgradeVaultToV2()
                    }
                } label: {
                    HStack(spacing: 6) {
                        if vaultStore.isWorking {
                            ProgressView()
                                .tint(SekretsTheme.primaryForeground)
                        }
                        Text(vaultStore.isWorking ? "Upgrading…" : "Upgrade to v2")
                            .font(.caption.weight(.semibold))
                    }
                    .foregroundStyle(SekretsTheme.primaryForeground)
                    .padding(.horizontal, 12)
                    .padding(.vertical, 8)
                    .background(SekretsTheme.primary)
                    .clipShape(RoundedRectangle(cornerRadius: 8, style: .continuous))
                }
                .buttonStyle(.plain)
                .disabled(vaultStore.isWorking)

                Button("Dismiss") {
                    vaultStore.upgradeBannerDismissed = true
                }
                .font(.caption.weight(.semibold))
                .foregroundStyle(SekretsTheme.textMuted)
                .buttonStyle(.plain)
                .disabled(vaultStore.isWorking)

                Spacer()
            }
        }
        .padding(12)
        .background(SekretsTheme.warning.opacity(0.13))
        .clipShape(RoundedRectangle(cornerRadius: 12, style: .continuous))
        .overlay(
            RoundedRectangle(cornerRadius: 12, style: .continuous)
                .stroke(SekretsTheme.warning.opacity(0.35), lineWidth: 1)
        )
    }

    private func healthSummarySection(_ health: FfiVaultHealth) -> some View {
        VStack(alignment: .leading, spacing: 10) {
            HStack {
                let scoreColor = SekretsTheme.healthScoreColor(score: health.healthScore)
                PillBadgeView(
                    systemImage: "shield.lefthalf.filled",
                    text: "Health \(health.healthScore)%",
                    color: scoreColor
                )

                Spacer()

                Text("\(health.strongCount) strong · \(health.total) total")
                    .font(.caption)
                    .foregroundStyle(SekretsTheme.textMuted)
            }

            ScrollView(.horizontal, showsIndicators: false) {
                HStack(spacing: 8) {
                    healthFilterChip(
                        title: "All (\(health.total))",
                        filter: .all,
                        accent: SekretsTheme.primary
                    )
                    healthFilterChip(
                        title: "Weak (\(health.weakCount))",
                        filter: .weak,
                        accent: SekretsTheme.danger
                    )
                    healthFilterChip(
                        title: "Reused (\(health.reusedCount))",
                        filter: .reused,
                        accent: SekretsTheme.warning
                    )
                    healthFilterChip(
                        title: "Stale >90d (\(health.staleCount))",
                        filter: .stale,
                        accent: SekretsTheme.info
                    )
                }
            }
        }
    }

    private func healthFilterChip(title: String, filter: FfiHealthFilter, accent: Color) -> some View {
        let isSelected = vaultStore.activeFilter == filter
        return Button {
            vaultStore.selectFilter(filter)
        } label: {
            Text(title)
                .font(.caption.weight(.semibold))
                .foregroundStyle(isSelected ? SekretsTheme.primaryForeground : SekretsTheme.textPrimary)
                .padding(.horizontal, 12)
                .padding(.vertical, 6)
                .background(isSelected ? accent : SekretsTheme.surfaceElevated)
                .clipShape(Capsule())
                .overlay(
                    Capsule()
                        .stroke(isSelected ? accent : SekretsTheme.borderSubtle, lineWidth: 1)
                )
        }
        .buttonStyle(.plain)
    }

    private func clipboardToast(_ feedback: CopyFeedbackState) -> some View {
        HStack(spacing: 10) {
            Image(systemName: "checkmark.circle.fill")
                .foregroundStyle(SekretsTheme.primary)

            VStack(alignment: .leading, spacing: 1) {
                Text("Copied \(feedback.label)")
                    .font(.caption.weight(.semibold))
                    .foregroundStyle(SekretsTheme.textPrimary)
                Text("Local-only clipboard clears in \(feedback.remainingSeconds)s")
                    .font(.caption2.monospacedDigit())
                    .foregroundStyle(SekretsTheme.textMuted)
            }

            Spacer()

            Button {
                vaultStore.dismissCopyFeedback()
            } label: {
                Image(systemName: "xmark")
                    .font(.caption.weight(.bold))
                    .foregroundStyle(SekretsTheme.textMuted)
            }
            .buttonStyle(.plain)
            .accessibilityLabel("Dismiss clipboard countdown")
        }
        .padding(.horizontal, 14)
        .padding(.vertical, 10)
        .background(SekretsTheme.surfaceElevated)
        .clipShape(RoundedRectangle(cornerRadius: 14, style: .continuous))
        .overlay(
            RoundedRectangle(cornerRadius: 14, style: .continuous)
                .stroke(SekretsTheme.primary.opacity(0.45), lineWidth: 1)
        )
        .shadow(color: Color.black.opacity(0.24), radius: 10, y: 4)
    }
}

private struct CredentialListRow: View {
    let credential: FfiCredential

    private var initial: String {
        let trimmed = credential.account.trimmingCharacters(in: .whitespacesAndNewlines)
        return String(trimmed.prefix(1)).uppercased().isEmpty ? "?" : String(trimmed.prefix(1)).uppercased()
    }

    var body: some View {
        HStack(spacing: 12) {
            Text(initial)
                .font(.headline.weight(.bold))
                .foregroundStyle(SekretsTheme.primary)
                .frame(width: 38, height: 38)
                .background(SekretsTheme.primary.opacity(0.14))
                .clipShape(RoundedRectangle(cornerRadius: 10, style: .continuous))

            VStack(alignment: .leading, spacing: 3) {
                Text(credential.account)
                    .font(.body.weight(.semibold))
                    .foregroundStyle(SekretsTheme.textPrimary)
                    .lineLimit(1)

                Text(credential.username)
                    .font(.caption)
                    .foregroundStyle(SekretsTheme.textMuted)
                    .lineLimit(1)
            }

            Spacer(minLength: 8)

            HStack(spacing: 6) {
                if credential.reuseCount > 0 {
                    Image(systemName: "exclamationmark.2")
                        .font(.caption2.weight(.bold))
                        .foregroundStyle(SekretsTheme.warning)
                        .accessibilityLabel("Reused password")
                }

                if credential.isStale {
                    Image(systemName: "clock.badge.exclamationmark")
                        .font(.caption2)
                        .foregroundStyle(SekretsTheme.info)
                        .accessibilityLabel("Stale over 90 days")
                }

                Circle()
                    .fill(SekretsTheme.strengthColor(score: credential.strengthScore))
                    .frame(width: 9, height: 9)
                    .accessibilityLabel("Strength \(credential.strengthLabel)")
            }
        }
        .padding(.vertical, 4)
    }
}

private extension FfiCredential {
    var credentialKey: CredentialKey {
        CredentialKey(account: account, username: username)
    }
}
