import SwiftUI

@main
struct SekretsApp: App {
    @Environment(\.scenePhase) private var scenePhase
    @StateObject private var vaultStore = VaultStore()
    @AppStorage("sekrets.appearance") private var appearanceRaw: String = AppearanceMode.dark.rawValue

    private var preferredScheme: ColorScheme? {
        (AppearanceMode(rawValue: appearanceRaw) ?? .dark).colorScheme
    }

    var body: some Scene {
        WindowGroup {
            ZStack {
                rootContent

                if vaultStore.isPrivacyShieldActive {
                    privacyOverlay
                        .transition(.opacity)
                        .zIndex(100)
                }
            }
            .preferredColorScheme(preferredScheme)
            .tint(SekretsTheme.primary)
            .onAppear {
                vaultStore.initializeStorageIfNeeded()
            }
            .onChange(of: scenePhase) { newPhase in
                vaultStore.handleScenePhaseChange(newPhase)
            }
            .onOpenURL { url in
                vaultStore.handleIncomingURL(url)
            }
        }
    }

    @ViewBuilder
    private var rootContent: some View {
        switch vaultStore.route {
        case .loading:
            VStack(spacing: 16) {
                SekretsEmblemView(size: 56)
                ProgressView("Initializing vault…")
                    .foregroundStyle(SekretsTheme.textMuted)
            }
            .frame(maxWidth: .infinity, maxHeight: .infinity)
            .background(SekretsTheme.background.ignoresSafeArea())

        case .createVault, .unlockVault:
            AuthView()
                .environmentObject(vaultStore)

        case .unlocked:
            WorkspaceView()
                .environmentObject(vaultStore)
        }
    }

    private var privacyOverlay: some View {
        ZStack {
            Rectangle()
                .fill(.ultraThinMaterial)
                .ignoresSafeArea()

            SekretsTheme.background.opacity(0.75)
                .ignoresSafeArea()

            VStack(spacing: 14) {
                SekretsEmblemView(size: 60)
                Text("Sekrets")
                    .font(.title2.weight(.bold))
                    .foregroundStyle(SekretsTheme.textPrimary)
                Text("Vault contents hidden while inactive")
                    .font(.subheadline)
                    .foregroundStyle(SekretsTheme.textMuted)
            }
            .padding(24)
        }
    }
}
