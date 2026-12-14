import SwiftUI
import UniformTypeIdentifiers
import SekretsFFI

struct AuthView: View {
    @EnvironmentObject private var vaultStore: VaultStore
    @AppStorage("sekrets.appearance") private var appearanceRaw: String = AppearanceMode.dark.rawValue

    @State private var createPassword = ""
    @State private var createConfirm = ""
    @State private var showCreatePassword = false
    @State private var showCreateConfirm = false
    @State private var enableBiometricsOnCreate = false
    @State private var createAnalysis: FfiPasswordAnalysis?

    @State private var unlockPassword = ""
    @State private var showUnlockPassword = false
    @State private var enableBiometricsOnUnlock = false

    @State private var errorMessage: String?
    @State private var showPreUnlockImport = false

    private var appearanceMode: AppearanceMode {
        AppearanceMode(rawValue: appearanceRaw) ?? .dark
    }

    var body: some View {
        ScrollView {
            VStack(spacing: 20) {
                brandHeader

                if let startupError = vaultStore.startupError {
                    StatusBannerView(tone: .danger, message: startupError)
                }

                if let notice = vaultStore.authNotice {
                    StatusBannerView(tone: .info, message: notice) {
                        vaultStore.authNotice = nil
                    }
                }

                if vaultStore.route == .createVault {
                    createVaultForm
                } else {
                    unlockVaultForm
                }
            }
            .padding(20)
            .sekretsCard(padding: 20, cornerRadius: 20)
            .frame(maxWidth: 480)
            .padding(.horizontal, 16)
            .padding(.vertical, 28)
            .frame(maxWidth: .infinity)
        }
        .background(SekretsTheme.background.ignoresSafeArea())
        .task(id: createPassword) {
            guard vaultStore.route == .createVault else { return }
            let result = await vaultStore.analyzePassword(createPassword)
            createAnalysis = result
        }
        .onChange(of: vaultStore.pendingExternalImportURL) { url in
            if url != nil && vaultStore.route != .unlocked {
                showPreUnlockImport = true
            }
        }
        .onAppear {
            if vaultStore.pendingExternalImportURL != nil && vaultStore.route != .unlocked {
                showPreUnlockImport = true
            }
        }
        .sheet(isPresented: $showPreUnlockImport) {
            PreUnlockImportSheet(
                hasExistingVault: vaultStore.route == .unlockVault,
                initialExternalURL: vaultStore.pendingExternalImportURL,
                onConsumeExternalURL: {
                    vaultStore.pendingExternalImportURL = nil
                }
            )
            .environmentObject(vaultStore)
        }
    }

    private var brandHeader: some View {
        VStack(alignment: .leading, spacing: 12) {
            HStack(spacing: 12) {
                SekretsEmblemView(size: 44)

                VStack(alignment: .leading, spacing: 2) {
                    Text(vaultStore.route == .createVault ? "Create your vault" : "Unlock your vault")
                        .font(.title2.weight(.bold))
                        .foregroundStyle(SekretsTheme.textPrimary)

                    Text("Quantum-hardened local vault")
                        .font(.subheadline)
                        .foregroundStyle(SekretsTheme.textMuted)
                }

                Spacer()

                Button {
                    appearanceRaw = appearanceMode.next().rawValue
                } label: {
                    Image(systemName: appearanceMode.systemImage)
                        .font(.subheadline.weight(.semibold))
                        .foregroundStyle(SekretsTheme.textPrimary)
                        .frame(width: 36, height: 36)
                        .background(SekretsTheme.surfaceSubtle)
                        .clipShape(Circle())
                        .overlay(
                            Circle().stroke(SekretsTheme.borderSubtle, lineWidth: 1)
                        )
                }
                .buttonStyle(.plain)
                .accessibilityLabel("Cycle appearance mode (\(appearanceMode.label))")
            }

            if !vaultStore.vaultPathDisplay.isEmpty {
                HStack(spacing: 6) {
                    Image(systemName: "externaldrive.fill")
                        .font(.caption2)
                        .foregroundStyle(SekretsTheme.textMuted)
                    Text(vaultStore.vaultPathDisplay)
                        .font(.system(.caption2, design: .monospaced))
                        .foregroundStyle(SekretsTheme.textMuted)
                        .lineLimit(1)
                        .truncationMode(.middle)
                }
                .padding(.horizontal, 10)
                .padding(.vertical, 6)
                .frame(maxWidth: .infinity, alignment: .leading)
                .background(SekretsTheme.surfaceSubtle)
                .clipShape(RoundedRectangle(cornerRadius: 8, style: .continuous))
            }
        }
    }

    private var createVaultForm: some View {
        VStack(alignment: .leading, spacing: 14) {
            Text("Choose a strong master password to encrypt your new vault with Argon2id + AES-256-GCM + XChaCha20-Poly1305.")
                .font(.subheadline)
                .foregroundStyle(SekretsTheme.textMuted)

            PasswordInputField(
                title: "Master password",
                placeholder: "Enter master password",
                text: $createPassword,
                isRevealed: $showCreatePassword,
                isDisabled: vaultStore.isWorking,
                submitLabel: .next
            )

            StrengthMeterView(analysis: createAnalysis, showChecklist: true)

            PasswordInputField(
                title: "Confirm master password",
                placeholder: "Re-enter master password",
                text: $createConfirm,
                isRevealed: $showCreateConfirm,
                isDisabled: vaultStore.isWorking,
                submitLabel: .go,
                onSubmit: submitCreate
            )

            if !createConfirm.isEmpty && createPassword != createConfirm {
                Text("Passwords do not match yet.")
                    .font(.caption)
                    .foregroundStyle(SekretsTheme.danger)
            }

            if let bio = vaultStore.biometricKind {
                Toggle(isOn: $enableBiometricsOnCreate) {
                    Label("Enable \(bio.displayName) quick unlock", systemImage: bio.systemImage)
                        .font(.subheadline)
                        .foregroundStyle(SekretsTheme.textPrimary)
                }
                .tint(SekretsTheme.primary)
                .disabled(vaultStore.isWorking)
            }

            if let errorMessage {
                StatusBannerView(tone: .danger, message: errorMessage)
            }

            Button(action: submitCreate) {
                HStack(spacing: 8) {
                    if vaultStore.isWorking {
                        ProgressView()
                            .tint(SekretsTheme.primaryForeground)
                    }
                    Text(vaultStore.isWorking ? "Creating vault…" : "Create vault")
                }
            }
            .buttonStyle(SekretsPrimaryButtonStyle())
            .disabled(vaultStore.isWorking || createPassword.isEmpty || createPassword != createConfirm)

            Divider()
                .overlay(SekretsTheme.borderSubtle)

            Button {
                errorMessage = nil
                showPreUnlockImport = true
            } label: {
                Label("Import existing .enc file", systemImage: "square.and.arrow.down")
            }
            .buttonStyle(SekretsSecondaryButtonStyle())
            .disabled(vaultStore.isWorking)
        }
    }

    private var unlockVaultForm: some View {
        VStack(alignment: .leading, spacing: 14) {
            Text("Enter your master password to decrypt your local credentials.")
                .font(.subheadline)
                .foregroundStyle(SekretsTheme.textMuted)

            if let bio = vaultStore.biometricKind, vaultStore.isBiometricEnrolled {
                Button(action: submitBiometricUnlock) {
                    HStack(spacing: 8) {
                        Image(systemName: bio.systemImage)
                        Text("Unlock with \(bio.displayName)")
                    }
                }
                .buttonStyle(SekretsSecondaryButtonStyle())
                .disabled(vaultStore.isWorking)
            }

            PasswordInputField(
                title: "Master password",
                placeholder: "Master password",
                text: $unlockPassword,
                isRevealed: $showUnlockPassword,
                isDisabled: vaultStore.isWorking,
                submitLabel: .go,
                onSubmit: submitUnlock
            )

            if let bio = vaultStore.biometricKind, !vaultStore.isBiometricEnrolled {
                Toggle(isOn: $enableBiometricsOnUnlock) {
                    Label("Enable \(bio.displayName) quick unlock", systemImage: bio.systemImage)
                        .font(.subheadline)
                        .foregroundStyle(SekretsTheme.textPrimary)
                }
                .tint(SekretsTheme.primary)
                .disabled(vaultStore.isWorking)
            }

            if let errorMessage {
                StatusBannerView(tone: .danger, message: errorMessage)
            }

            Button(action: submitUnlock) {
                HStack(spacing: 8) {
                    if vaultStore.isWorking {
                        ProgressView()
                            .tint(SekretsTheme.primaryForeground)
                    }
                    Text(vaultStore.isWorking ? "Decrypting…" : "Unlock vault")
                }
            }
            .buttonStyle(SekretsPrimaryButtonStyle())
            .disabled(vaultStore.isWorking || unlockPassword.isEmpty)

            Divider()
                .overlay(SekretsTheme.borderSubtle)

            Button {
                errorMessage = nil
                showPreUnlockImport = true
            } label: {
                Label("Import existing .enc file", systemImage: "square.and.arrow.down")
            }
            .buttonStyle(SekretsSecondaryButtonStyle())
            .disabled(vaultStore.isWorking)
        }
    }

    private func submitCreate() {
        guard !vaultStore.isWorking else { return }
        errorMessage = nil
        let pw = createPassword
        let confirm = createConfirm
        let bio = enableBiometricsOnCreate

        Task {
            let err = await vaultStore.createVault(
                masterPassword: pw,
                confirmPassword: confirm,
                enableBiometrics: bio
            )
            if let err {
                errorMessage = err
            } else {
                createPassword = ""
                createConfirm = ""
            }
        }
    }

    private func submitUnlock() {
        guard !vaultStore.isWorking else { return }
        errorMessage = nil
        let pw = unlockPassword
        let bio = enableBiometricsOnUnlock

        Task {
            let err = await vaultStore.unlockVault(masterPassword: pw, enableBiometrics: bio)
            if let err {
                errorMessage = err
            } else {
                unlockPassword = ""
            }
        }
    }

    private func submitBiometricUnlock() {
        guard !vaultStore.isWorking else { return }
        errorMessage = nil
        Task {
            if let err = await vaultStore.unlockWithBiometrics() {
                errorMessage = err
            }
        }
    }
}

private struct PreUnlockImportSheet: View {
    @Environment(\.dismiss) private var dismiss
    @EnvironmentObject private var vaultStore: VaultStore

    let hasExistingVault: Bool
    let initialExternalURL: URL?
    let onConsumeExternalURL: () -> Void

    @State private var stagedFile: StagedImportFile?
    @State private var importPassword = ""
    @State private var showPassword = false
    @State private var showFileImporter = false
    @State private var isStagingFile = false
    @State private var errorMessage: String?

    var body: some View {
        NavigationStack {
            ScrollView {
                VStack(alignment: .leading, spacing: 16) {
                    Text("Import an existing Legacy v1 or Quantum-Hardened v2 `.enc` vault file.")
                        .font(.subheadline)
                        .foregroundStyle(SekretsTheme.textMuted)

                    if hasExistingVault {
                        StatusBannerView(
                            tone: .info,
                            message: "A vault already exists on this device. A backup snapshot will be saved automatically in Versions before replacing it."
                        )
                    }

                    filePickerSection

                    PasswordInputField(
                        title: "Master password for this .enc file",
                        placeholder: "Enter .enc file password",
                        text: $importPassword,
                        isRevealed: $showPassword,
                        isDisabled: vaultStore.isWorking,
                        submitLabel: .go,
                        onSubmit: submitImport
                    )

                    if let errorMessage {
                        StatusBannerView(tone: .danger, message: errorMessage)
                    }

                    Button(action: submitImport) {
                        HStack(spacing: 8) {
                            if vaultStore.isWorking {
                                ProgressView()
                                    .tint(SekretsTheme.primaryForeground)
                            }
                            Text(vaultStore.isWorking ? "Importing…" : "Import & unlock")
                        }
                    }
                    .buttonStyle(SekretsPrimaryButtonStyle())
                    .disabled(vaultStore.isWorking || isStagingFile || stagedFile == nil || importPassword.isEmpty)
                }
                .padding(20)
            }
            .background(SekretsTheme.background.ignoresSafeArea())
            .navigationTitle("Import .enc Vault")
            .navigationBarTitleDisplayMode(.inline)
            .toolbar {
                ToolbarItem(placement: .cancellationAction) {
                    Button("Cancel") {
                        cleanupAndDismiss()
                    }
                    .disabled(vaultStore.isWorking)
                }
            }
            .fileImporter(
                isPresented: $showFileImporter,
                allowedContentTypes: [.sekretsVault, .data]
            ) { result in
                handleImporterResult(result)
            }
            .onAppear {
                if let url = initialExternalURL, stagedFile == nil {
                    onConsumeExternalURL()
                    stageURL(url)
                }
            }
            .onDisappear {
                vaultStore.cleanupStagedFile(stagedFile)
            }
        }
    }

    private var filePickerSection: some View {
        VStack(alignment: .leading, spacing: 10) {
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
                        if let format = stagedFile.detectedFormat {
                            VaultFormatBadgeView(format: format)
                        } else {
                            Text("Format will be verified on decrypt")
                                .font(.caption2)
                                .foregroundStyle(SekretsTheme.textMuted)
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
                .disabled(isStagingFile || vaultStore.isWorking)
            }
        }
    }

    private func handleImporterResult(_ result: Result<URL, Error>) {
        switch result {
        case .success(let url):
            stageURL(url)
        case .failure(let error):
            errorMessage = VaultErrorMapper.userMessage(for: error)
        }
    }

    private func stageURL(_ url: URL) {
        errorMessage = nil
        isStagingFile = true
        let oldStaged = stagedFile
        Task {
            do {
                let staged = try await vaultStore.stageImportFile(from: url)
                vaultStore.cleanupStagedFile(oldStaged)
                stagedFile = staged
            } catch {
                errorMessage = VaultErrorMapper.userMessage(for: error)
            }
            isStagingFile = false
        }
    }

    private func submitImport() {
        guard let stagedFile, !vaultStore.isWorking else { return }
        errorMessage = nil
        let pw = importPassword
        Task {
            if let err = await vaultStore.importAsNewVault(stagedFile: stagedFile, importPassword: pw) {
                errorMessage = err
            } else {
                importPassword = ""
                dismiss()
            }
        }
    }

    private func cleanupAndDismiss() {
        vaultStore.cleanupStagedFile(stagedFile)
        stagedFile = nil
        importPassword = ""
        dismiss()
    }
}
