import SwiftUI
import SekretsFFI

struct CredentialDetailView: View {
    @EnvironmentObject private var vaultStore: VaultStore

    let credential: FfiCredential
    let onEdit: () -> Void
    let onDelete: () -> Void

    @State private var isPasswordRevealed = false
    @State private var revealedHistoryIndices: Set<Int> = []

    private var credentialKey: CredentialKey {
        CredentialKey(account: credential.account, username: credential.username)
    }

    private var activePasswordCopyCountdown: Int? {
        guard let feedback = vaultStore.copyFeedback,
              feedback.credentialKey == credentialKey,
              feedback.historyIndex == nil else {
            return nil
        }
        return feedback.remainingSeconds
    }

    var body: some View {
        ScrollView {
            VStack(alignment: .leading, spacing: 16) {
                headerCard
                passwordCard
                analyticsCard
                historyCard

                Button(role: .destructive) {
                    onDelete()
                } label: {
                    Label("Delete Credential", systemImage: "trash")
                }
                .buttonStyle(SekretsPrimaryButtonStyle(isDestructive: true))
                .padding(.top, 4)
            }
            .padding(16)
            .frame(maxWidth: 700)
            .frame(maxWidth: .infinity)
        }
        .background(SekretsTheme.background.ignoresSafeArea())
        .navigationTitle(credential.account)
        .navigationBarTitleDisplayMode(.inline)
        .toolbar {
            ToolbarItem(placement: .topBarTrailing) {
                Button("Edit") {
                    onEdit()
                }
            }
        }
        .onChange(of: credentialKey) { _ in
            isPasswordRevealed = false
            revealedHistoryIndices = []
        }
    }

    private var headerCard: some View {
        VStack(alignment: .leading, spacing: 12) {
            HStack(spacing: 12) {
                let initial = String(credential.account.trimmingCharacters(in: .whitespacesAndNewlines).prefix(1)).uppercased()
                Text(initial.isEmpty ? "?" : initial)
                    .font(.title2.weight(.bold))
                    .foregroundStyle(SekretsTheme.primary)
                    .frame(width: 48, height: 48)
                    .background(SekretsTheme.primary.opacity(0.14))
                    .clipShape(RoundedRectangle(cornerRadius: 12, style: .continuous))

                VStack(alignment: .leading, spacing: 2) {
                    Text(credential.account)
                        .font(.title3.weight(.bold))
                        .foregroundStyle(SekretsTheme.textPrimary)
                    Text("Last updated \(credential.relativeAge)")
                        .font(.caption)
                        .foregroundStyle(SekretsTheme.textMuted)
                }

                Spacer()
            }

            Divider().overlay(SekretsTheme.borderSubtle)

            HStack(spacing: 10) {
                VStack(alignment: .leading, spacing: 2) {
                    Text("Username")
                        .font(.caption.weight(.medium))
                        .foregroundStyle(SekretsTheme.textMuted)
                    Text(credential.username)
                        .font(.body)
                        .foregroundStyle(SekretsTheme.textPrimary)
                        .textSelection(.enabled)
                }

                Spacer()

                Button {
                    vaultStore.copySecret(
                        credential.username,
                        label: "username",
                        credentialKey: credentialKey
                    )
                } label: {
                    Label("Copy", systemImage: "doc.on.doc")
                        .font(.caption.weight(.semibold))
                        .foregroundStyle(SekretsTheme.primary)
                        .padding(.horizontal, 10)
                        .padding(.vertical, 6)
                        .background(SekretsTheme.primary.opacity(0.14))
                        .clipShape(Capsule())
                }
                .buttonStyle(.plain)
            }
        }
        .sekretsCard()
    }

    private var passwordCard: some View {
        VStack(alignment: .leading, spacing: 12) {
            HStack {
                Text("Password")
                    .font(.caption.weight(.medium))
                    .foregroundStyle(SekretsTheme.textMuted)

                Spacer()

                if let remaining = activePasswordCopyCountdown {
                    PillBadgeView(
                        systemImage: "timer",
                        text: "Copied · \(remaining)s",
                        color: SekretsTheme.primary
                    )
                }
            }

            HStack(spacing: 10) {
                Group {
                    if isPasswordRevealed {
                        Text(credential.password)
                            .textSelection(.enabled)
                    } else {
                        Text(String(repeating: "•", count: min(max(credential.password.count, 10), 22)))
                    }
                }
                .font(.system(.title3, design: .monospaced).weight(.medium))
                .foregroundStyle(SekretsTheme.textPrimary)
                .frame(maxWidth: .infinity, alignment: .leading)
                .lineLimit(3)

                Button {
                    vaultStore.recordUserActivity()
                    isPasswordRevealed.toggle()
                } label: {
                    Image(systemName: isPasswordRevealed ? "eye.slash" : "eye")
                        .font(.body)
                        .foregroundStyle(SekretsTheme.textPrimary)
                        .frame(width: 36, height: 36)
                        .background(SekretsTheme.surfaceElevated)
                        .clipShape(RoundedRectangle(cornerRadius: 8, style: .continuous))
                }
                .buttonStyle(.plain)
                .accessibilityLabel(isPasswordRevealed ? "Hide password" : "Reveal password")
            }
            .sekretsSubtlePanel(padding: 12, cornerRadius: 12)

            Button {
                vaultStore.copySecret(
                    credential.password,
                    label: "\(credential.account) password",
                    credentialKey: credentialKey
                )
            } label: {
                HStack(spacing: 8) {
                    Image(systemName: activePasswordCopyCountdown != nil ? "checkmark" : "doc.on.doc.fill")
                    Text(
                        activePasswordCopyCountdown.map { "Copied · Auto-clears in \($0)s" }
                            ?? "Copy Password (25s auto-clear)"
                    )
                }
            }
            .buttonStyle(SekretsPrimaryButtonStyle())
        }
        .sekretsCard()
    }

    private var analyticsCard: some View {
        let strengthColor = SekretsTheme.strengthColor(score: credential.strengthScore)

        return VStack(alignment: .leading, spacing: 12) {
            Text("Security Analytics")
                .font(.headline)
                .foregroundStyle(SekretsTheme.textPrimary)

            VStack(alignment: .leading, spacing: 6) {
                HStack(spacing: 5) {
                    ForEach(0..<5, id: \.self) { idx in
                        let active = UInt8(idx) <= credential.strengthScore
                        RoundedRectangle(cornerRadius: 3, style: .continuous)
                            .fill(active ? strengthColor : SekretsTheme.borderSubtle)
                            .frame(height: 6)
                    }
                }

                HStack {
                    Text(credential.strengthLabel)
                        .font(.subheadline.weight(.semibold))
                        .foregroundStyle(strengthColor)
                    Spacer()
                    Text("Crack time: \(credential.crackTimeDisplay)")
                        .font(.caption)
                        .foregroundStyle(SekretsTheme.textMuted)
                }
            }

            if credential.reuseCount > 0 {
                StatusBannerView(
                    tone: .warning,
                    message: "Password reused across \(credential.reuseCount) other credential\(credential.reuseCount == 1 ? "" : "s"). Consider rotating to a unique password."
                )
            }

            Divider().overlay(SekretsTheme.borderSubtle)

            LabeledContent("Last changed") {
                HStack(spacing: 6) {
                    Text(credential.relativeAge)
                        .foregroundStyle(SekretsTheme.textPrimary)
                    if credential.isStale {
                        PillBadgeView(systemImage: "clock.badge.exclamationmark", text: ">90d", color: SekretsTheme.info)
                    }
                }
            }
            .font(.subheadline)

            LabeledContent("Timestamp") {
                Text(credential.formattedLocal)
                    .font(.caption.monospacedDigit())
                    .foregroundStyle(SekretsTheme.textMuted)
            }
            .font(.subheadline)

            LabeledContent("Password changes") {
                Text("\(credential.changeCount)")
                    .font(.subheadline.monospacedDigit().weight(.semibold))
                    .foregroundStyle(SekretsTheme.textPrimary)
            }
            .font(.subheadline)
        }
        .sekretsCard()
    }

    private var historyCard: some View {
        VStack(alignment: .leading, spacing: 12) {
            HStack {
                Text("Password History")
                    .font(.headline)
                    .foregroundStyle(SekretsTheme.textPrimary)
                Spacer()
                Text("\(credential.history.count)")
                    .font(.caption.monospacedDigit().weight(.semibold))
                    .foregroundStyle(SekretsTheme.textMuted)
            }

            if credential.history.isEmpty {
                Text("No previous passwords recorded yet. Updating this password will preserve up to 5 previous entries automatically.")
                    .font(.caption)
                    .foregroundStyle(SekretsTheme.textMuted)
            } else {
                VStack(spacing: 10) {
                    ForEach(Array(credential.history.enumerated()), id: \.offset) { index, entry in
                        historyRow(index: index, entry: entry)
                    }
                }
            }
        }
        .sekretsCard()
    }

    private func historyRow(index: Int, entry: FfiHistoryEntry) -> some View {
        let isRevealed = revealedHistoryIndices.contains(index)
        let isCopied = vaultStore.copyFeedback?.credentialKey == credentialKey
            && vaultStore.copyFeedback?.historyIndex == index

        return VStack(alignment: .leading, spacing: 8) {
            HStack {
                Text(entry.relativeAge)
                    .font(.caption.weight(.semibold))
                    .foregroundStyle(SekretsTheme.textPrimary)

                PillBadgeView(
                    text: entry.strengthLabel,
                    color: SekretsTheme.strengthColor(score: entry.strengthScore)
                )

                Spacer()

                Text(entry.formattedLocal)
                    .font(.caption2.monospacedDigit())
                    .foregroundStyle(SekretsTheme.textMuted)
            }

            HStack(spacing: 8) {
                Group {
                    if isRevealed {
                        Text(entry.password)
                            .textSelection(.enabled)
                    } else {
                        Text(String(repeating: "•", count: min(max(entry.password.count, 8), 20)))
                    }
                }
                .font(.system(.subheadline, design: .monospaced))
                .foregroundStyle(SekretsTheme.textPrimary)
                .frame(maxWidth: .infinity, alignment: .leading)

                Button {
                    vaultStore.recordUserActivity()
                    if isRevealed {
                        revealedHistoryIndices.remove(index)
                    } else {
                        revealedHistoryIndices.insert(index)
                    }
                } label: {
                    Image(systemName: isRevealed ? "eye.slash" : "eye")
                        .font(.caption)
                        .foregroundStyle(SekretsTheme.textMuted)
                        .frame(width: 30, height: 30)
                }
                .buttonStyle(.plain)
                .accessibilityLabel(isRevealed ? "Hide historical password" : "Reveal historical password")

                Button {
                    vaultStore.copySecret(
                        entry.password,
                        label: "previous \(credential.account) password",
                        credentialKey: credentialKey,
                        historyIndex: index
                    )
                } label: {
                    Image(systemName: isCopied ? "checkmark" : "doc.on.doc")
                        .font(.caption.weight(.semibold))
                        .foregroundStyle(SekretsTheme.primary)
                        .frame(width: 30, height: 30)
                }
                .buttonStyle(.plain)
                .accessibilityLabel("Copy historical password")
            }
        }
        .sekretsSubtlePanel(padding: 10, cornerRadius: 10)
    }
}
