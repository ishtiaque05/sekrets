import SwiftUI
import UIKit

enum AppearanceMode: String, CaseIterable, Identifiable {
    case dark
    case light
    case system

    var id: String { rawValue }

    var label: String {
        switch self {
        case .dark: return "Dark"
        case .light: return "Light"
        case .system: return "System"
        }
    }

    var systemImage: String {
        switch self {
        case .dark: return "moon.fill"
        case .light: return "sun.max.fill"
        case .system: return "circle.lefthalf.filled"
        }
    }

    var colorScheme: ColorScheme? {
        switch self {
        case .dark: return .dark
        case .light: return .light
        case .system: return nil
        }
    }

    func next() -> AppearanceMode {
        switch self {
        case .dark: return .light
        case .light: return .system
        case .system: return .dark
        }
    }
}

enum SekretsTheme {
    private static func adaptive(dark: UIColor, light: UIColor) -> Color {
        Color(uiColor: UIColor { traits in
            traits.userInterfaceStyle == .dark ? dark : light
        })
    }

    private static func rgb(_ r: CGFloat, _ g: CGFloat, _ b: CGFloat, _ a: CGFloat = 1.0) -> UIColor {
        UIColor(red: r / 255.0, green: g / 255.0, blue: b / 255.0, alpha: a)
    }

    // Core surfaces matching Sekrets desktop palette (#14161B / #4FD6C0 / #F2685B)
    static let background = adaptive(
        dark: rgb(0x14, 0x16, 0x1B),
        light: rgb(0xF6, 0xF8, 0xFB)
    )

    static let surfaceElevated = adaptive(
        dark: rgb(0x1B, 0x1E, 0x26),
        light: rgb(0xFF, 0xFF, 0xFF)
    )

    static let surfaceSubtle = adaptive(
        dark: rgb(0x17, 0x1A, 0x21),
        light: rgb(0xEE, 0xF2, 0xF7)
    )

    static let borderSubtle = adaptive(
        dark: rgb(0x28, 0x2D, 0x38),
        light: rgb(0xD9, 0xE0, 0xEA)
    )

    static let borderStrong = adaptive(
        dark: rgb(0x35, 0x3C, 0x4B),
        light: rgb(0xC2, 0xCC, 0xDA)
    )

    // Typography & accents
    static let textPrimary = adaptive(
        dark: rgb(0xE7, 0xE8, 0xEC),
        light: rgb(0x17, 0x1C, 0x26)
    )

    static let textMuted = adaptive(
        dark: rgb(0xE7, 0xE8, 0xEC, 0.64),
        light: rgb(0x17, 0x1C, 0x26, 0.62)
    )

    static let primary = adaptive(
        dark: rgb(0x4F, 0xD6, 0xC0),
        light: rgb(0x0F, 0x8B, 0x79)
    )

    static let primaryForeground = adaptive(
        dark: rgb(0x0B, 0x16, 0x14),
        light: rgb(0xFF, 0xFF, 0xFF)
    )

    static let success = adaptive(
        dark: rgb(0x6E, 0xE7, 0xA0),
        light: rgb(0x16, 0x80, 0x4B)
    )

    static let danger = adaptive(
        dark: rgb(0xF2, 0x68, 0x5B),
        light: rgb(0xC9, 0x3B, 0x31)
    )

    static let warning = adaptive(
        dark: rgb(0xF5, 0xB0, 0x41),
        light: rgb(0xB4, 0x53, 0x09)
    )

    static let info = adaptive(
        dark: rgb(0x60, 0xA5, 0xFA),
        light: rgb(0x1D, 0x4E, 0xD8)
    )

    static func strengthColor(score: UInt8) -> Color {
        switch score {
        case 0:
            return danger
        case 1:
            return adaptive(dark: rgb(0xF5, 0x9E, 0x0B), light: rgb(0xC2, 0x41, 0x0C))
        case 2:
            return warning
        case 3:
            return adaptive(dark: rgb(0x2D, 0xD4, 0xBF), light: rgb(0x0D, 0x94, 0x88))
        default:
            return success
        }
    }

    static func healthScoreColor(score: UInt8) -> Color {
        if score >= 80 {
            return success
        } else if score >= 55 {
            return warning
        } else {
            return danger
        }
    }
}

struct SekretsCardModifier: ViewModifier {
    var padding: CGFloat = 16
    var cornerRadius: CGFloat = 16

    func body(content: Content) -> some View {
        content
            .padding(padding)
            .background(SekretsTheme.surfaceElevated)
            .clipShape(RoundedRectangle(cornerRadius: cornerRadius, style: .continuous))
            .overlay(
                RoundedRectangle(cornerRadius: cornerRadius, style: .continuous)
                    .stroke(SekretsTheme.borderSubtle, lineWidth: 1)
            )
    }
}

struct SekretsSubtlePanelModifier: ViewModifier {
    var padding: CGFloat = 12
    var cornerRadius: CGFloat = 12

    func body(content: Content) -> some View {
        content
            .padding(padding)
            .background(SekretsTheme.surfaceSubtle)
            .clipShape(RoundedRectangle(cornerRadius: cornerRadius, style: .continuous))
            .overlay(
                RoundedRectangle(cornerRadius: cornerRadius, style: .continuous)
                    .stroke(SekretsTheme.borderSubtle, lineWidth: 1)
            )
    }
}

struct SekretsPrimaryButtonStyle: ButtonStyle {
    var isDestructive: Bool = false

    func makeBody(configuration: Configuration) -> some View {
        configuration.label
            .font(.headline.weight(.semibold))
            .foregroundStyle(isDestructive ? Color.white : SekretsTheme.primaryForeground)
            .frame(maxWidth: .infinity)
            .padding(.vertical, 14)
            .padding(.horizontal, 16)
            .background(
                (isDestructive ? SekretsTheme.danger : SekretsTheme.primary)
                    .opacity(configuration.isPressed ? 0.82 : 1.0)
            )
            .clipShape(RoundedRectangle(cornerRadius: 12, style: .continuous))
            .scaleEffect(configuration.isPressed ? 0.99 : 1.0)
            .animation(.easeOut(duration: 0.12), value: configuration.isPressed)
    }
}

struct SekretsSecondaryButtonStyle: ButtonStyle {
    func makeBody(configuration: Configuration) -> some View {
        configuration.label
            .font(.subheadline.weight(.semibold))
            .foregroundStyle(SekretsTheme.textPrimary)
            .frame(maxWidth: .infinity)
            .padding(.vertical, 12)
            .padding(.horizontal, 16)
            .background(SekretsTheme.surfaceSubtle.opacity(configuration.isPressed ? 0.7 : 1.0))
            .clipShape(RoundedRectangle(cornerRadius: 12, style: .continuous))
            .overlay(
                RoundedRectangle(cornerRadius: 12, style: .continuous)
                    .stroke(SekretsTheme.borderStrong, lineWidth: 1)
            )
            .animation(.easeOut(duration: 0.12), value: configuration.isPressed)
    }
}

extension View {
    func sekretsCard(padding: CGFloat = 16, cornerRadius: CGFloat = 16) -> some View {
        modifier(SekretsCardModifier(padding: padding, cornerRadius: cornerRadius))
    }

    func sekretsSubtlePanel(padding: CGFloat = 12, cornerRadius: CGFloat = 12) -> some View {
        modifier(SekretsSubtlePanelModifier(padding: padding, cornerRadius: cornerRadius))
    }
}
