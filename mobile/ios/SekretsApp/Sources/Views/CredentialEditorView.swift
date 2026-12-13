import SwiftUI
import SekretsFFI

struct CredentialEditorView: View {
    @Environment(\.dismiss) private var dismiss
    @EnvironmentObject private var vaultStore: VaultStore

    let existingCredential: FfiCredential?

    @State private var account: String
    @State private var username: String
    @State private var password: String
    @State private var showPassword: Bool

    @State private var generatorLength: Double = 20
    @State private var genUpper = true
    @State private var genLower = true
    @State private var genDigits = true
    @State private var genSymbols = true

    @State private var analysis: FfiPasswordAnalysis?

    @State private var isSaving = false
    @State private var errorMessage: String?

    init(existingCredential: FfiCredential?) {
        self.existingCredential = existingCredential
        _account = State(initialValue: existingCredential?.account ?? "")
        _username = State(initialValue: existingCredential?.username ?? "")
        _password = State(initialValue: existingCredential?.password ?? "")
        _showPassword = State(initialValue: existingCredential == nil)
    }

    private var isEditing: Bool {
        existingCredential != nil
    }

    private var trimmedAccount: String {
        account.trimmingCharacters(in: .whitespacesAndNewlines)
    }

    private var trimmedUsername: String {
        username.trimmingCharacters(in: .whitespacesAndNewlines)
    }

    private var canSave: Bool {
        !isSaving && !trimmedAccount.isEmpty && !trimmedUsername.isEmpty && !password.isEmpty
    }

    private var analysisTaskKey: String {
        "\(account)\u{0000}\(username)\u{0000}\(password)"
    }

    var body: some View {
        NavigationStack {
            ScrollView {
                VStack(alignment: .leading, spacing: 16) {
                    credentialFieldsCard
                    generatorCard
                    StrengthMeterView(analysis: analysis, showChecklist: true)

                    if let errorMessage {
                        StatusBannerView(tone: .danger, message: errorMessage)
                    }

                    Button(action: submitSave) {
                        HStack(spacing: 8) {
                            if isSaving {
                                ProgressView()
                                    .tint(SekretsTheme.primaryForeground)
                            }
                            Text(isSaving ? "Saving…" : (isEditing ? "Save changes" : "Save credential"))
                        }
                    }
                    .buttonStyle(SekretsPrimaryButtonStyle())
                    .disabled(!canSave)
                }
                .padding(16)
            }
            .background(SekretsTheme.background.ignoresSafeArea())
            .navigationTitle(isEditing ? "Edit Credential" : "Add Credential")
            .navigationBarTitleDisplayMode(.inline)
            .toolbar {
                ToolbarItem(placement: .cancellationAction) {
                    Button("Cancel") {
                        dismiss()
                    }
                    .disabled(isSaving)
                }
            }
            .task(id: analysisTaskKey) {
                let result = await vaultStore.analyzePassword(
                    password,
                    userInputs: [trimmedAccount, trimmedUsername]
                )
                analysis = result
            }
        }
    }

    private var credentialFieldsCard: some View {
        VStack(alignment: .leading, spacing: 14) {
            VStack(alignment: .leading, spacing: 6) {
                Text("Account")
                    .font(.caption.weight(.medium))
                    .foregroundStyle(SekretsTheme.textMuted)

                TextField("Account (e.g. GitHub)", text: $account)
                    .textInputAutocapitalization(.never)
                    .autocorrectionDisabled(true)
                    .textContentType(.none)
                    .disabled(isSaving)
                    .padding(.horizontal, 12)
                    .padding(.vertical, 10)
                    .background(SekretsTheme.surfaceSubtle)
                    .clipShape(RoundedRectangle(cornerRadius: 10, style: .continuous))
                    .overlay(
                        RoundedRectangle(cornerRadius: 10, style: .continuous)
                            .stroke(SekretsTheme.borderSubtle, lineWidth: 1)
                    )
            }

            VStack(alignment: .leading, spacing: 6) {
                Text("Username or email")
                    .font(.caption.weight(.medium))
                    .foregroundStyle(SekretsTheme.textMuted)

                TextField("Username or email", text: $username)
                    .keyboardType(.emailAddress)
                    .textInputAutocapitalization(.never)
                    .autocorrectionDisabled(true)
                    .textContentType(.none)
                    .disabled(isSaving)
                    .padding(.horizontal, 12)
                    .padding(.vertical, 10)
                    .background(SekretsTheme.surfaceSubtle)
                    .clipShape(RoundedRectangle(cornerRadius: 10, style: .continuous))
                    .overlay(
                        RoundedRectangle(cornerRadius: 10, style: .continuous)
                            .stroke(SekretsTheme.borderSubtle, lineWidth: 1)
                    )
            }

            PasswordInputField(
                title: "Password",
                placeholder: "Enter or generate a strong password",
                text: $password,
                isRevealed: $showPassword,
                isMonospaced: true,
                isDisabled: isSaving,
                submitLabel: .done
            )
        }
        .sekretsCard()
    }

    private var generatorCard: some View {
        VStack(alignment: .leading, spacing: 12) {
            HStack {
                Label("Password Generator", systemImage: "sparkles")
                    .font(.subheadline.weight(.semibold))
                    .foregroundStyle(SekretsTheme.textPrimary)

                Spacer()

                Text("Length: \(Int(generatorLength))")
                    .font(.caption.monospacedDigit().weight(.semibold))
                    .foregroundStyle(SekretsTheme.primary)
            }

            Slider(value: $generatorLength, in: 12...64, step: 1)
                .tint(SekretsTheme.primary)
                .disabled(isSaving)

            HStack(spacing: 8) {
                generatorToggleChip("A-Z", isOn: $genUpper)
                generatorToggleChip("a-z", isOn: $genLower)
                generatorToggleChip("0-9", isOn: $genDigits)
                generatorToggleChip("!@#", isOn: $genSymbols)
            }

            Button(action: runGenerator) {
                Label("Generate Password", systemImage: "arrow.triangle.2.circlepath")
            }
            .buttonStyle(SekretsSecondaryButtonStyle())
            .disabled(isSaving)
        }
        .sekretsCard()
    }

    private func generatorToggleChip(_ label: String, isOn: Binding<Bool>) -> some View {
        Button {
            if isOn.wrappedValue {
                // Keep at least one character class active.
                let activeCount = [genUpper, genLower, genDigits, genSymbols].filter { $0 }.count
                if activeCount > 1 {
                    isOn.wrappedValue = false
                }
            } else {
                isOn.wrappedValue = true
            }
        } label: {
            Text(label)
                .font(.caption.weight(.semibold))
                .foregroundStyle(isOn.wrappedValue ? SekretsTheme.primaryForeground : SekretsTheme.textMuted)
                .frame(maxWidth: .infinity)
                .padding(.vertical, 8)
                .background(isOn.wrappedValue ? SekretsTheme.primary : SekretsTheme.surfaceSubtle)
                .clipShape(RoundedRectangle(cornerRadius: 8, style: .continuous))
                .overlay(
                    RoundedRectangle(cornerRadius: 8, style: .continuous)
                        .stroke(isOn.wrappedValue ? SekretsTheme.primary : SekretsTheme.borderSubtle, lineWidth: 1)
                )
        }
        .buttonStyle(.plain)
        .disabled(isSaving)
    }

    private func runGenerator() {
        Task {
            let generated = await vaultStore.generatePassword(
                length: Int(generatorLength),
                upper: genUpper,
                lower: genLower,
                digits: genDigits,
                symbols: genSymbols
            )
            password = generated
            showPassword = true
        }
    }

    private func submitSave() {
        guard canSave else { return }
        errorMessage = nil
        isSaving = true

        let targetAccount = trimmedAccount
        let targetUsername = trimmedUsername
        let targetPassword = password

        Task {
            do {
                if let existing = existingCredential {
                    try await vaultStore.updateCredential(
                        oldAccount: existing.account,
                        oldUsername: existing.username,
                        newAccount: targetAccount,
                        newUsername: targetUsername,
                        newPassword: targetPassword
                    )
                } else {
                    try await vaultStore.addCredential(
                        account: targetAccount,
                        username: targetUsername,
                        password: targetPassword
                    )
                }
                dismiss()
            } catch {
                errorMessage = VaultErrorMapper.userMessage(for: error)
                isSaving = false
            }
        }
    }
}
