import SwiftUI
import SekretsFFI

/// Vector brand shield + keyhole emblem matching `assets/icons/sekrets.svg`.
struct SekretsEmblemView: View {
    var size: CGFloat = 44

    var body: some View {
        Canvas { context, canvasSize in
            let scale = min(canvasSize.width, canvasSize.height) / 512.0
            let transform = CGAffineTransform(scaleX: scale, y: scale)

            // Outer rounded card
            let cardRect = CGRect(x: 16, y: 16, width: 480, height: 480)
            let cardPath = Path(roundedRect: cardRect, cornerRadius: 108, style: .continuous)
                .applying(transform)
            context.fill(cardPath, with: .color(Color(red: 0x14 / 255, green: 0x16 / 255, blue: 0x1B / 255)))
            context.stroke(
                cardPath,
                with: .color(Color(red: 0x2B / 255, green: 0x31 / 255, blue: 0x3C / 255)),
                lineWidth: 8 * scale
            )

            // Shield outline
            var shield = Path()
            shield.move(to: CGPoint(x: 256, y: 96))
            shield.addLine(to: CGPoint(x: 374, y: 136))
            shield.addLine(to: CGPoint(x: 374, y: 246))
            shield.addCurve(
                to: CGPoint(x: 256, y: 416),
                control1: CGPoint(x: 374, y: 330),
                control2: CGPoint(x: 320, y: 386)
            )
            shield.addCurve(
                to: CGPoint(x: 138, y: 246),
                control1: CGPoint(x: 192, y: 386),
                control2: CGPoint(x: 138, y: 330)
            )
            shield.addLine(to: CGPoint(x: 138, y: 136))
            shield.closeSubpath()

            let teal = Color(red: 0x4F / 255, green: 0xD6 / 255, blue: 0xC0 / 255)
            let scaledShield = shield.applying(transform)
            context.fill(scaledShield, with: .color(teal.opacity(0.08)))
            context.stroke(
                scaledShield,
                with: .color(teal),
                style: StrokeStyle(lineWidth: 24 * scale, lineCap: .round, lineJoin: .round)
            )

            // Keyhole circle + stem
            let headRect = CGRect(x: 226, y: 196, width: 60, height: 60)
            let headPath = Path(ellipseIn: headRect).applying(transform)
            context.fill(headPath, with: .color(teal))

            var stem = Path()
            stem.move(to: CGPoint(x: 241.5, y: 252.3))
            stem.addLine(to: CGPoint(x: 234, y: 318))
            stem.addQuadCurve(to: CGPoint(x: 240, y: 324), control: CGPoint(x: 234, y: 324))
            stem.addLine(to: CGPoint(x: 272, y: 324))
            stem.addQuadCurve(to: CGPoint(x: 278, y: 318), control: CGPoint(x: 278, y: 324))
            stem.addLine(to: CGPoint(x: 270.5, y: 252.3))
            stem.closeSubpath()
            context.fill(stem.applying(transform), with: .color(teal))
        }
        .frame(width: size, height: size)
        .accessibilityHidden(true)
    }
}

enum BannerTone {
    case info
    case warning
    case danger
    case success

    var color: Color {
        switch self {
        case .info: return SekretsTheme.info
        case .warning: return SekretsTheme.warning
        case .danger: return SekretsTheme.danger
        case .success: return SekretsTheme.success
        }
    }

    var systemImage: String {
        switch self {
        case .info: return "info.circle.fill"
        case .warning: return "exclamationmark.triangle.fill"
        case .danger: return "xmark.octagon.fill"
        case .success: return "checkmark.shield.fill"
        }
    }
}

struct StatusBannerView: View {
    let tone: BannerTone
    let message: String
    var onDismiss: (() -> Void)?

    var body: some View {
        HStack(alignment: .top, spacing: 10) {
            Image(systemName: tone.systemImage)
                .foregroundStyle(tone.color)
                .font(.subheadline.weight(.semibold))
                .padding(.top, 1)

            Text(message)
                .font(.subheadline)
                .foregroundStyle(SekretsTheme.textPrimary)
                .frame(maxWidth: .infinity, alignment: .leading)
                .fixedSize(horizontal: false, vertical: true)

            if let onDismiss {
                Button {
                    onDismiss()
                } label: {
                    Image(systemName: "xmark")
                        .font(.caption.weight(.bold))
                        .foregroundStyle(SekretsTheme.textMuted)
                }
                .buttonStyle(.plain)
                .accessibilityLabel("Dismiss message")
            }
        }
        .padding(12)
        .background(tone.color.opacity(0.13))
        .clipShape(RoundedRectangle(cornerRadius: 12, style: .continuous))
        .overlay(
            RoundedRectangle(cornerRadius: 12, style: .continuous)
                .stroke(tone.color.opacity(0.35), lineWidth: 1)
        )
    }
}

struct PillBadgeView: View {
    var systemImage: String?
    let text: String
    let color: Color

    var body: some View {
        HStack(spacing: 4) {
            if let systemImage {
                Image(systemName: systemImage)
                    .font(.caption2.weight(.semibold))
            }
            Text(text)
                .font(.caption2.weight(.semibold))
        }
        .foregroundStyle(color)
        .padding(.horizontal, 8)
        .padding(.vertical, 4)
        .background(color.opacity(0.14))
        .clipShape(Capsule())
        .overlay(
            Capsule()
                .stroke(color.opacity(0.32), lineWidth: 1)
        )
    }
}

struct PasswordInputField: View {
    let title: String
    let placeholder: String
    @Binding var text: String
    @Binding var isRevealed: Bool
    var isMonospaced: Bool = false
    var isDisabled: Bool = false
    var submitLabel: SubmitLabel = .done
    var onSubmit: (() -> Void)?

    var body: some View {
        VStack(alignment: .leading, spacing: 6) {
            if !title.isEmpty {
                Text(title)
                    .font(.caption.weight(.medium))
                    .foregroundStyle(SekretsTheme.textMuted)
            }

            HStack(spacing: 8) {
                Group {
                    if isRevealed {
                        TextField(placeholder, text: $text)
                    } else {
                        SecureField(placeholder, text: $text)
                    }
                }
                .font(isMonospaced ? .system(.body, design: .monospaced) : .body)
                .textInputAutocapitalization(.never)
                .autocorrectionDisabled(true)
                .textContentType(.none)
                .disabled(isDisabled)
                .submitLabel(submitLabel)
                .onSubmit {
                    onSubmit?()
                }

                Button {
                    isRevealed.toggle()
                } label: {
                    Image(systemName: isRevealed ? "eye.slash" : "eye")
                        .font(.subheadline)
                        .foregroundStyle(SekretsTheme.textMuted)
                        .frame(width: 28, height: 28)
                }
                .buttonStyle(.plain)
                .disabled(isDisabled)
                .accessibilityLabel(isRevealed ? "Hide password" : "Reveal password")
            }
            .padding(.horizontal, 12)
            .padding(.vertical, 10)
            .background(SekretsTheme.surfaceSubtle)
            .clipShape(RoundedRectangle(cornerRadius: 10, style: .continuous))
            .overlay(
                RoundedRectangle(cornerRadius: 10, style: .continuous)
                    .stroke(SekretsTheme.borderSubtle, lineWidth: 1)
            )
        }
    }
}

struct StrengthMeterView: View {
    let analysis: FfiPasswordAnalysis?
    var showChecklist: Bool = true

    private var score: UInt8 {
        analysis?.score ?? 0
    }

    private var length: UInt32 {
        analysis?.length ?? 0
    }

    private var color: Color {
        SekretsTheme.strengthColor(score: score)
    }

    var body: some View {
        VStack(alignment: .leading, spacing: 8) {
            HStack(spacing: 5) {
                ForEach(0..<5, id: \.self) { index in
                    let active = length > 0 && UInt8(index) <= score
                    RoundedRectangle(cornerRadius: 3, style: .continuous)
                        .fill(active ? color : SekretsTheme.borderSubtle)
                        .frame(height: 6)
                }
            }

            HStack {
                Text(length == 0 ? "Enter a password" : (analysis?.label ?? ""))
                    .font(.caption.weight(.semibold))
                    .foregroundStyle(length == 0 ? SekretsTheme.textMuted : color)

                Spacer()

                if let analysis, analysis.length > 0 {
                    Text("Crack time: \(analysis.crackTimeDisplay)")
                        .font(.caption)
                        .foregroundStyle(SekretsTheme.textMuted)
                }
            }

            if showChecklist {
                HStack(spacing: 6) {
                    characterChip("A-Z", active: analysis?.hasUpper ?? false)
                    characterChip("a-z", active: analysis?.hasLower ?? false)
                    characterChip("0-9", active: analysis?.hasDigit ?? false)
                    characterChip("!@#", active: analysis?.hasSymbol ?? false)
                    Spacer()
                    Text("\(length) chars")
                        .font(.caption2.monospacedDigit())
                        .foregroundStyle(SekretsTheme.textMuted)
                }
            }

            if let warning = analysis?.warning, !warning.isEmpty, length > 0 {
                Text(warning)
                    .font(.caption)
                    .foregroundStyle(SekretsTheme.warning)
                    .fixedSize(horizontal: false, vertical: true)
            }

            if let analysis, !analysis.suggestions.isEmpty, analysis.length > 0, analysis.score < 4 {
                VStack(alignment: .leading, spacing: 2) {
                    ForEach(analysis.suggestions, id: \.self) { suggestion in
                        Text("• \(suggestion)")
                            .font(.caption2)
                            .foregroundStyle(SekretsTheme.textMuted)
                            .fixedSize(horizontal: false, vertical: true)
                    }
                }
            }
        }
        .sekretsSubtlePanel(padding: 12, cornerRadius: 12)
    }

    private func characterChip(_ label: String, active: Bool) -> some View {
        Text(label)
            .font(.caption2.weight(.semibold))
            .foregroundStyle(active ? SekretsTheme.primary : SekretsTheme.textMuted)
            .padding(.horizontal, 7)
            .padding(.vertical, 3)
            .background(active ? SekretsTheme.primary.opacity(0.14) : SekretsTheme.surfaceElevated)
            .clipShape(Capsule())
            .overlay(
                Capsule()
                    .stroke(active ? SekretsTheme.primary.opacity(0.35) : SekretsTheme.borderSubtle, lineWidth: 1)
            )
    }
}

struct VaultFormatBadgeView: View {
    let format: FfiVaultFormat

    var body: some View {
        switch format {
        case .v2QuantumHardened:
            PillBadgeView(
                systemImage: "checkmark.shield.fill",
                text: "PQ-Hardened v2",
                color: SekretsTheme.primary
            )
        case .v1LegacyAesGcm:
            PillBadgeView(
                systemImage: "exclamationmark.triangle.fill",
                text: "Legacy v1",
                color: SekretsTheme.warning
            )
        }
    }
}

struct EmptyStatePlaceholderView: View {
    let systemImage: String
    let title: String
    let subtitle: String
    var actionTitle: String?
    var action: (() -> Void)?

    var body: some View {
        VStack(spacing: 12) {
            Image(systemName: systemImage)
                .font(.system(size: 36, weight: .light))
                .foregroundStyle(SekretsTheme.textMuted)

            Text(title)
                .font(.headline)
                .foregroundStyle(SekretsTheme.textPrimary)
                .multilineTextAlignment(.center)

            Text(subtitle)
                .font(.subheadline)
                .foregroundStyle(SekretsTheme.textMuted)
                .multilineTextAlignment(.center)
                .frame(maxWidth: 340)

            if let actionTitle, let action {
                Button(actionTitle, action: action)
                    .buttonStyle(SekretsPrimaryButtonStyle())
                    .frame(maxWidth: 240)
                    .padding(.top, 4)
            }
        }
        .padding(24)
        .frame(maxWidth: .infinity, maxHeight: .infinity)
    }
}
