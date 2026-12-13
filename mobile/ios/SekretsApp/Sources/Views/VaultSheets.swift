import SwiftUI
import UniformTypeIdentifiers
import SekretsFFI

// MARK: - Import .enc Sheet (Unlocked)

struct ImportVaultSheet: View {
    @Environment(\.dismiss) private var dismiss
    @EnvironmentObject private var vaultStore: VaultStore

    let initialExternalURL: URL?

    @State private var stagedFile: StagedImportFile?
    @State private var importPassword = ""
    @State private var showPassword = false
    @State private var mode: FfiImportMode = .merge
    @State private var showFileImporter = false
    @State private var isStagingFile = false
    @State private var isImporting = false
    @State private var errorMessage: String?
    @State private var summary: FfiImportSummary?

    var body: some View {
        NavigationStack {
            ScrollView {
                VStack(alignment: .leading, spacing: 16) {
                    if let summary {
                        summaryView(summary)
                    } else {
                        importFormView
                    }
                }
                .padding(16)
            }
            .background(SekretsTheme.background.ignoresSafeArea())
            .navigationTitle("Import .enc Vault")
            .navigationBarTitleDisplayMode(.inline)
            .toolbar {
                ToolbarItem(placement: .cancellationAction) {
                    Button(summary == nil ? "Cancel" : "Close") {
                        cleanupAndDismiss()
                    }
                    .disabled(isImporting)
                }
            }
            .fileImporter(
                isPresented: $showFileImporter,
                allowedContentTypes: [.sekretsVault, .data]
            ) { result in
                switch result {
                case .success(let url):
                    stageURL(url)
                case .failure(let error):
                    errorMessage = VaultErrorMapper.userMessage(for: error)
                }
            }
            .onAppear {
                if let initialExternalURL, stagedFile == nil {
                    stageURL(initialExternalURL)
                }
            }
            .onDisappear {
                vaultStore.cleanupStagedFile(stagedFile)
            }
        }
    }

    private var importFormView: some View {
        VStack(alignment: .leading, spacing: 16) {
            Text("Decrypts a Legacy v1 or Quantum-Hardened v2 `.enc` file and imports its credentials with timestamps and history.")
                .font(.subheadline)
                .foregroundStyle(SekretsTheme.textMuted)

            VStack(alignment: .leading, spacing: 8) {
                Text("Source .enc file")
                    .font(.caption.weight(.medium))
                    .foregroundStyle(SekretsTheme.textMuted)

                if let stagedFile {
                    HStack(spacing: 10) {
                        Image(systemName: "doc.fill")
                            .foregroundStyle(SekretsTheme.primary)
                        VStack(alignment: .leading, spacing: 4) {
                            Text(stagedFile.originalName)
                                .font(.subheadline.weight(.semibold))
                                .foregroundStyle(SekretsTheme.textPrimary)
                                .lineLimit(1)
                            if let fmt = stagedFile.detectedFormat {
                                VaultFormatBadgeView(format: fmt)
                            }
                        }
                        Spacer()
                        Button("Change") {
                            showFileImporter = true
                        }
                        .font(.caption.weight(.semibold))
                        .foregroundStyle(SekretsTheme.primary)
                    }
                    .sekretsSubtlePanel(padding: 12, cornerRadius: 12)
                } else {
                    Button {
                        showFileImporter = true
                    } label: {
                        HStack(spacing: 8) {
                            if isStagingFile {
                                ProgressView()
                            } else {
                                Image(systemName: "folder")
                            }
                            Text(isStagingFile ? "Reading file…" : "Browse .enc file…")
                        }
                    }
                    .buttonStyle(SekretsSecondaryButtonStyle())
                    .disabled(isStagingFile || isImporting)
                }
            }
            .sekretsCard()

            VStack(alignment: .leading, spacing: 12) {
                PasswordInputField(
                    title: "Password for the .enc file",
                    placeholder: "Import file master password",
                    text: $importPassword,
                    isRevealed: $showPassword,
                    isDisabled: isImporting,
                    submitLabel: .done
                )

                Divider().overlay(SekretsTheme.borderSubtle)

                Text("Import mode")
                    .font(.caption.weight(.medium))
                    .foregroundStyle(SekretsTheme.textMuted)

                modeOptionRow(
                    option: .merge,
                    title: "Merge (keep existing)",
                    subtitle: "Adds new credentials from the file; existing entries stay untouched."
                )

                modeOptionRow(
                    option: .replace,
                    title: "Replace (backup current first)",
                    subtitle: "Saves an automatic backup snapshot to Versions, then replaces vault credentials."
                )
            }
            .sekretsCard()

            if let errorMessage {
                StatusBannerView(tone: .danger, message: errorMessage)
            }

            Button(action: submitImport) {
                HStack(spacing: 8) {
                    if isImporting {
                        ProgressView()
                            .tint(SekretsTheme.primaryForeground)
                    }
                    Text(isImporting ? "Importing…" : "Import credentials")
                }
            }
            .buttonStyle(SekretsPrimaryButtonStyle())
            .disabled(isImporting || isStagingFile || stagedFile == nil || importPassword.isEmpty)
        }
    }

    private func modeOptionRow(option: FfiImportMode, title: String, subtitle: String) -> some View {
        let selected = mode == option
        return Button {
            mode = option
        } label: {
            HStack(alignment: .top, spacing: 10) {
                Image(systemName: selected ? "largecircle.fill.circle" : "circle")
                    .foregroundStyle(selected ? SekretsTheme.primary : SekretsTheme.textMuted)
                    .padding(.top, 2)

                VStack(alignment: .leading, spacing: 2) {
                    Text(title)
                        .font(.subheadline.weight(.semibold))
                        .foregroundStyle(SekretsTheme.textPrimary)
                    Text(subtitle)
                        .font(.caption)
                        .foregroundStyle(SekretsTheme.textMuted)
                        .multilineTextAlignment(.leading)
                }

                Spacer()
            }
            .sekretsSubtlePanel(padding: 10, cornerRadius: 10)
        }
        .buttonStyle(.plain)
        .disabled(isImporting)
    }

    private func summaryView(_ result: FfiImportSummary) -> some View {
        VStack(alignment: .leading, spacing: 16) {
            StatusBannerView(tone: .success, message: "Import completed successfully.")

            VStack(alignment: .leading, spacing: 10) {
                LabeledContent("Source format") {
                    VaultFormatBadgeView(format: result.sourceFormat)
                }
                LabeledContent("Imported") {
                    Text("\(result.imported)")
                        .fontWeight(.semibold)
                }
                LabeledContent("Skipped existing") {
                    Text("\(result.skippedExisting)")
                        .fontWeight(.semibold)
                }
                if let slot = result.backupSlot {
                    LabeledContent("Backup snapshot") {
                        Text("Version \(slot)")
                            .fontWeight(.semibold)
                            .foregroundStyle(SekretsTheme.primary)
                    }
                }
            }
            .font(.subheadline)
            .sekretsCard()

            Button("Done") {
                cleanupAndDismiss()
            }
            .buttonStyle(SekretsPrimaryButtonStyle())
        }
    }

    private func stageURL(_ url: URL) {
        errorMessage = nil
        isStagingFile = true
        let previous = stagedFile
        Task {
            do {
                let staged = try await vaultStore.stageImportFile(from: url)
                vaultStore.cleanupStagedFile(previous)
                stagedFile = staged
            } catch {
                errorMessage = VaultErrorMapper.userMessage(for: error)
            }
            isStagingFile = false
        }
    }

    private func submitImport() {
        guard let stagedFile, !isImporting else { return }
        errorMessage = nil
        isImporting = true
        let pw = importPassword
        let selectedMode = mode

        Task {
            do {
                let result = try await vaultStore.importIntoVault(
                    stagedFile: stagedFile,
                    importPassword: pw,
                    mode: selectedMode
                )
                importPassword = ""
                self.stagedFile = nil
                self.summary = result
            } catch {
                errorMessage = VaultErrorMapper.userMessage(for: error)
            }
            isImporting = false
        }
    }

    private func cleanupAndDismiss() {
        vaultStore.cleanupStagedFile(stagedFile)
        stagedFile = nil
        importPassword = ""
        dismiss()
    }
}

// MARK: - Version Snapshots Sheet

struct VersionsSheet: View {
    @Environment(\.dismiss) private var dismiss
    @EnvironmentObject private var vaultStore: VaultStore

    @State private var versions: [FfiVersionInfo] = []
    @State private var isLoading = true
    @State private var selectedVersionNumber: UInt32?
    @State private var versionPassword = ""
    @State private var showPassword = false
    @State private var isRestoring = false
    @State private var errorMessage: String?

    var body: some View {
        NavigationStack {
            Group {
                if isLoading {
                    ProgressView("Loading backup snapshots…")
                        .frame(maxWidth: .infinity, maxHeight: .infinity)
                } else if versions.isEmpty {
                    EmptyStatePlaceholderView(
                        systemImage: "clock.arrow.circlepath",
                        title: "No earlier versions saved yet",
                        subtitle: "Backup snapshots are created automatically before upgrades, imports, master password changes, or version switches."
                    )
                } else {
                    ScrollView {
                        VStack(alignment: .leading, spacing: 14) {
                            Text("Tap a snapshot below and enter the master password that was active when it was saved.")
                                .font(.subheadline)
                                .foregroundStyle(SekretsTheme.textMuted)

                            ForEach(versions, id: \.number) { version in
                                versionRow(version)
                            }

                            if let selectedNumber = selectedVersionNumber {
                                restoreCard(for: selectedNumber)
                            }
                        }
                        .padding(16)
                    }
                }
            }
            .background(SekretsTheme.background.ignoresSafeArea())
            .navigationTitle("Version History")
            .navigationBarTitleDisplayMode(.inline)
            .toolbar {
                ToolbarItem(placement: .cancellationAction) {
                    Button("Close") {
                        dismiss()
                    }
                    .disabled(isRestoring)
                }
            }
            .task {
                await fetchVersions()
            }
        }
    }

    private func versionRow(_ version: FfiVersionInfo) -> some View {
        let isSelected = selectedVersionNumber == version.number
        return Button {
            errorMessage = nil
            selectedVersionNumber = version.number
        } label: {
            HStack(spacing: 12) {
                VStack(alignment: .leading, spacing: 4) {
                    HStack(spacing: 8) {
                        Text("Version \(version.number)")
                            .font(.headline)
                            .foregroundStyle(SekretsTheme.textPrimary)

                        if let fmt = version.format {
                            VaultFormatBadgeView(format: fmt)
                        }
                    }

                    Text(version.formattedLocal)
                        .font(.caption.monospacedDigit())
                        .foregroundStyle(SekretsTheme.textMuted)
                }

                Spacer()

                Text(isSelected ? "Selected" : "Select")
                    .font(.caption.weight(.semibold))
                    .foregroundStyle(isSelected ? SekretsTheme.primary : SekretsTheme.textMuted)
            }
            .padding(14)
            .background(isSelected ? SekretsTheme.primary.opacity(0.12) : SekretsTheme.surfaceElevated)
            .clipShape(RoundedRectangle(cornerRadius: 14, style: .continuous))
            .overlay(
                RoundedRectangle(cornerRadius: 14, style: .continuous)
                    .stroke(isSelected ? SekretsTheme.primary : SekretsTheme.borderSubtle, lineWidth: 1)
            )
        }
        .buttonStyle(.plain)
        .disabled(isRestoring)
    }

    private func restoreCard(for number: UInt32) -> some View {
        VStack(alignment: .leading, spacing: 12) {
            Text("Restore Version \(number)")
                .font(.headline)
                .foregroundStyle(SekretsTheme.textPrimary)

            Text("Your current vault will be backed up to Versions automatically before restoring.")
                .font(.caption)
                .foregroundStyle(SekretsTheme.textMuted)

            PasswordInputField(
                title: "Snapshot master password",
                placeholder: "Master password for Version \(number)",
                text: $versionPassword,
                isRevealed: $showPassword,
                isDisabled: isRestoring,
                submitLabel: .go,
                onSubmit: {
                    restoreSelected(number: number)
                }
            )

            if let errorMessage {
                StatusBannerView(tone: .danger, message: errorMessage)
            }

            Button {
                restoreSelected(number: number)
            } label: {
                HStack(spacing: 8) {
                    if isRestoring {
                        ProgressView()
                            .tint(SekretsTheme.primaryForeground)
                    }
                    Text(isRestoring ? "Restoring…" : "Restore Version \(number)")
                }
            }
            .buttonStyle(SekretsPrimaryButtonStyle())
            .disabled(isRestoring || versionPassword.isEmpty)
        }
        .sekretsCard()
    }

    private func fetchVersions() async {
        isLoading = true
        do {
            versions = try await vaultStore.loadVersions()
        } catch {
            errorMessage = VaultErrorMapper.userMessage(for: error)
        }
        isLoading = false
    }

    private func restoreSelected(number: UInt32) {
        guard !isRestoring else { return }
        errorMessage = nil
        isRestoring = true
        let pw = versionPassword

        Task {
            do {
                try await vaultStore.restoreVersion(number: number, versionPassword: pw)
                versionPassword = ""
                dismiss()
            } catch {
                errorMessage = VaultErrorMapper.userMessage(for: error)
            }
            isRestoring = false
        }
    }
}

// MARK: - Change Master Password Sheet

struct ChangeMasterPasswordSheet: View {
    @Environment(\.dismiss) private var dismiss
    @EnvironmentObject private var vaultStore: VaultStore

    @State private var newPassword = ""
    @State private var confirmPassword = ""
    @State private var showNew = false
    @State private var showConfirm = false
    @State private var analysis: FfiPasswordAnalysis?
    @State private var isSaving = false
    @State private var errorMessage: String?

    var body: some View {
        NavigationStack {
            ScrollView {
                VStack(alignment: .leading, spacing: 16) {
                    StatusBannerView(
                        tone: .info,
                        message: "A backup snapshot of your current vault is saved automatically in Versions before re-encrypting."
                    )

                    VStack(alignment: .leading, spacing: 14) {
                        PasswordInputField(
                            title: "New master password",
                            placeholder: "Enter new master password",
                            text: $newPassword,
                            isRevealed: $showNew,
                            isDisabled: isSaving,
                            submitLabel: .next
                        )

                        StrengthMeterView(analysis: analysis, showChecklist: true)

                        PasswordInputField(
                            title: "Confirm new master password",
                            placeholder: "Re-enter new master password",
                            text: $confirmPassword,
                            isRevealed: $showConfirm,
                            isDisabled: isSaving,
                            submitLabel: .go,
                            onSubmit: submitChange
                        )

                        if !confirmPassword.isEmpty && newPassword != confirmPassword {
                            Text("Passwords do not match yet.")
                                .font(.caption)
                                .foregroundStyle(SekretsTheme.danger)
                        }
                    }
                    .sekretsCard()

                    if let errorMessage {
                        StatusBannerView(tone: .danger, message: errorMessage)
                    }

                    Button(action: submitChange) {
                        HStack(spacing: 8) {
                            if isSaving {
                                ProgressView()
                                    .tint(SekretsTheme.primaryForeground)
                            }
                            Text(isSaving ? "Re-encrypting…" : "Update master password")
                        }
                    }
                    .buttonStyle(SekretsPrimaryButtonStyle())
                    .disabled(isSaving || newPassword.isEmpty || newPassword != confirmPassword)
                }
                .padding(16)
            }
            .background(SekretsTheme.background.ignoresSafeArea())
            .navigationTitle("Change Master Password")
            .navigationBarTitleDisplayMode(.inline)
            .toolbar {
                ToolbarItem(placement: .cancellationAction) {
                    Button("Cancel") {
                        dismiss()
                    }
                    .disabled(isSaving)
                }
            }
            .task(id: newPassword) {
                analysis = await vaultStore.analyzePassword(newPassword)
            }
        }
    }

    private func submitChange() {
        guard !isSaving else { return }
        errorMessage = nil
        isSaving = true
        let pw = newPassword
        let confirm = confirmPassword

        Task {
            do {
                try await vaultStore.changeMasterPassword(newPassword: pw, confirmPassword: confirm)
                newPassword = ""
                confirmPassword = ""
                dismiss()
            } catch {
                errorMessage = VaultErrorMapper.userMessage(for: error)
            }
            isSaving = false
        }
    }
}

// MARK: - Export .enc Backup Sheet

struct ExportVaultSheet: View {
    @Environment(\.dismiss) private var dismiss
    @EnvironmentObject private var vaultStore: VaultStore

    @State private var exportedURL: URL?
    @State private var isPreparing = false
    @State private var errorMessage: String?

    var body: some View {
        NavigationStack {
            ScrollView {
                VStack(alignment: .leading, spacing: 16) {
                    VStack(alignment: .leading, spacing: 10) {
                        HStack(spacing: 10) {
                            Image(systemName: "lock.doc.fill")
                                .font(.title2)
                                .foregroundStyle(SekretsTheme.primary)

                            VStack(alignment: .leading, spacing: 2) {
                                Text("Encrypted Vault Backup")
                                    .font(.headline)
                                    .foregroundStyle(SekretsTheme.textPrimary)
                                VaultFormatBadgeView(format: vaultStore.vaultFormat)
                            }
                        }

                        Text("Exports an encrypted `.enc` copy protected by your current master password. You can save it to Files, iCloud Drive, or AirDrop it to another device running Sekrets.")
                            .font(.subheadline)
                            .foregroundStyle(SekretsTheme.textMuted)
                    }
                    .sekretsCard()

                    if let errorMessage {
                        StatusBannerView(tone: .danger, message: errorMessage)
                    }

                    if let exportedURL {
                        VStack(alignment: .leading, spacing: 12) {
                            HStack(spacing: 8) {
                                Image(systemName: "checkmark.circle.fill")
                                    .foregroundStyle(SekretsTheme.success)
                                Text(exportedURL.lastPathComponent)
                                    .font(.system(.subheadline, design: .monospaced))
                                    .foregroundStyle(SekretsTheme.textPrimary)
                                    .lineLimit(1)
                                    .truncationMode(.middle)
                            }

                            ShareLink(
                                item: exportedURL,
                                preview: SharePreview(exportedURL.lastPathComponent)
                            ) {
                                Label("Share or Save .enc Backup", systemImage: "square.and.arrow.up")
                            }
                            .buttonStyle(SekretsPrimaryButtonStyle())
                        }
                        .sekretsCard()
                    } else {
                        Button(action: prepareBackup) {
                            HStack(spacing: 8) {
                                if isPreparing {
                                    ProgressView()
                                        .tint(SekretsTheme.primaryForeground)
                                }
                                Text(isPreparing ? "Preparing encrypted copy…" : "Prepare Encrypted Backup")
                            }
                        }
                        .buttonStyle(SekretsPrimaryButtonStyle())
                        .disabled(isPreparing)
                    }
                }
                .padding(16)
            }
            .background(SekretsTheme.background.ignoresSafeArea())
            .navigationTitle("Export Backup")
            .navigationBarTitleDisplayMode(.inline)
            .toolbar {
                ToolbarItem(placement: .cancellationAction) {
                    Button("Done") {
                        cleanupAndDismiss()
                    }
                }
            }
            .onDisappear {
                vaultStore.cleanupTemporaryFile(at: exportedURL)
            }
        }
    }

    private func prepareBackup() {
        guard !isPreparing else { return }
        errorMessage = nil
        isPreparing = true
        Task {
            do {
                exportedURL = try await vaultStore.prepareEncryptedBackupURL()
            } catch {
                errorMessage = VaultErrorMapper.userMessage(for: error)
            }
            isPreparing = false
        }
    }

    private func cleanupAndDismiss() {
        vaultStore.cleanupTemporaryFile(at: exportedURL)
        exportedURL = nil
        dismiss()
    }
}

// MARK: - Enable Biometrics Sheet

struct EnableBiometricsSheet: View {
    @Environment(\.dismiss) private var dismiss
    @EnvironmentObject private var vaultStore: VaultStore

    @State private var masterPassword = ""
    @State private var showPassword = false
    @State private var isEnabling = false
    @State private var errorMessage: String?

    private var biometricLabel: String {
        vaultStore.biometricKind?.displayName ?? "Biometrics"
    }

    var body: some View {
        NavigationStack {
            ScrollView {
                VStack(alignment: .leading, spacing: 16) {
                    Text("Verify your master password to save it in the device Keychain protected by \(biometricLabel) (`biometryCurrentSet`, local-device only).")
                        .font(.subheadline)
                        .foregroundStyle(SekretsTheme.textMuted)

                    PasswordInputField(
                        title: "Current master password",
                        placeholder: "Enter master password",
                        text: $masterPassword,
                        isRevealed: $showPassword,
                        isDisabled: isEnabling,
                        submitLabel: .go,
                        onSubmit: submitEnable
                    )

                    if let errorMessage {
                        StatusBannerView(tone: .danger, message: errorMessage)
                    }

                    Button(action: submitEnable) {
                        HStack(spacing: 8) {
                            if isEnabling {
                                ProgressView()
                                    .tint(SekretsTheme.primaryForeground)
                            }
                            Text(isEnabling ? "Verifying…" : "Enable \(biometricLabel)")
                        }
                    }
                    .buttonStyle(SekretsPrimaryButtonStyle())
                    .disabled(isEnabling || masterPassword.isEmpty)
                }
                .padding(16)
            }
            .background(SekretsTheme.background.ignoresSafeArea())
            .navigationTitle("Enable \(biometricLabel)")
            .navigationBarTitleDisplayMode(.inline)
            .toolbar {
                ToolbarItem(placement: .cancellationAction) {
                    Button("Cancel") {
                        dismiss()
                    }
                    .disabled(isEnabling)
                }
            }
        }
    }

    private func submitEnable() {
        guard !isEnabling else { return }
        errorMessage = nil
        isEnabling = true
        let pw = masterPassword

        Task {
            do {
                try await vaultStore.enableBiometricUnlock(verifyingMasterPassword: pw)
                masterPassword = ""
                dismiss()
            } catch VaultStoreError.biometricCancelled {
                // User cancelled biometric prompt.
            } catch {
                errorMessage = VaultErrorMapper.userMessage(for: error)
            }
            isEnabling = false
        }
    }
}
