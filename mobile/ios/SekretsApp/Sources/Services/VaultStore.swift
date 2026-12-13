import Foundation
import LocalAuthentication
import Security
import SwiftUI
import UIKit
import UniformTypeIdentifiers
import SekretsFFI

extension UTType {
    static let sekretsVault = UTType(exportedAs: "com.ishtiaque05.sekrets.enc", conformingTo: .data)
}

struct CredentialKey: Hashable, Identifiable, Sendable {
    let account: String
    let username: String

    var id: String {
        "\(account)\u{0000}\(username)"
    }
}

struct CopyFeedbackState: Equatable {
    let id: UUID
    let label: String
    let credentialKey: CredentialKey?
    let historyIndex: Int?
    let expiresAt: Date
    var remainingSeconds: Int
}

struct StagedImportFile: Identifiable, Equatable {
    let id: UUID
    let originalName: String
    let localTempURL: URL
    let detectedFormat: FfiVaultFormat?
}

struct StatusMessage: Identifiable, Equatable {
    let id = UUID()
    let tone: BannerTone
    let text: String
}

enum BiometricKind: Equatable {
    case faceID
    case touchID
    case biometrics

    var displayName: String {
        switch self {
        case .faceID: return "Face ID"
        case .touchID: return "Touch ID"
        case .biometrics: return "Biometrics"
        }
    }

    var systemImage: String {
        switch self {
        case .faceID: return "faceid"
        case .touchID: return "touchid"
        case .biometrics: return "lock.shield"
        }
    }
}

enum VaultRoute: Equatable {
    case loading
    case createVault
    case unlockVault
    case unlocked
}

enum VaultErrorMapper {
    static func isWrongPassword(_ error: Error) -> Bool {
        if case .WrongPassword = error as? FfiError {
            return true
        }
        return false
    }

    static func userMessage(for error: Error) -> String {
        if let localError = error as? VaultStoreError {
            return localError.localizedDescription
        }
        if let ffiError = error as? FfiError {
            switch ffiError {
            case .WrongPassword:
                return "Incorrect master password (or the vault file was altered)."
            case .FileNotFound(let path):
                return path.isEmpty
                    ? "Vault or import file could not be found."
                    : "Vault or import file could not be found at \(path)."
            case .Corrupt(let message):
                let trimmed = message.trimmingCharacters(in: .whitespacesAndNewlines)
                if trimmed.isEmpty {
                    return "The vault file appears corrupt or unreadable."
                }
                return trimmed.localizedCaseInsensitiveContains("corrupt")
                    ? trimmed
                    : "Vault file is corrupt: \(trimmed)"
            case .UnsupportedVersion(let version):
                return "Vault format v\(version) is newer or unsupported by this app. Please update Sekrets."
            case .AccountNotFound(let account):
                return "No credentials found for '\(account)'."
            case .AccountAlreadyExists(let account, let username):
                return "A credential already exists for '\(account)' / '\(username)'."
            case .AccountWithUsernameNotFound(let account, let username):
                return "No credential found for '\(account)' / '\(username)'."
            case .Validation(let message):
                let trimmed = message.trimmingCharacters(in: .whitespacesAndNewlines)
                return trimmed.isEmpty ? "Please check the entered fields and try again." : trimmed
            case .Io(let message):
                let trimmed = message.trimmingCharacters(in: .whitespacesAndNewlines)
                return trimmed.isEmpty ? "A file system error occurred while accessing the vault." : "I/O error: \(trimmed)"
            }
        }
        return error.localizedDescription
    }
}

enum VaultStoreError: LocalizedError {
    case storageUnavailable
    case sessionLocked
    case passwordMismatch
    case emptyMasterPassword
    case biometricUnavailable
    case biometricCancelled
    case keychainFailure(OSStatus)
    case fileCopyFailed(String)

    var errorDescription: String? {
        switch self {
        case .storageUnavailable:
            return "Could not initialize local Application Support storage."
        case .sessionLocked:
            return "Vault session is locked. Please unlock to continue."
        case .passwordMismatch:
            return "Master passwords do not match."
        case .emptyMasterPassword:
            return "Master password cannot be empty."
        case .biometricUnavailable:
            return "Biometric authentication is not available on this device."
        case .biometricCancelled:
            return "Biometric authentication was cancelled."
        case .keychainFailure(let status):
            return "Keychain error (status \(status))."
        case .fileCopyFailed(let detail):
            return "Could not read selected .enc file: \(detail)"
        }
    }
}

private enum BiometricKeychainHelper {
    private static let service = "com.ishtiaque05.sekrets.biometric-master"
    private static let account = "default-vault"

    static func availableBiometricKind() -> BiometricKind? {
        let context = LAContext()
        var authError: NSError?
        guard context.canEvaluatePolicy(.deviceOwnerAuthenticationWithBiometrics, error: &authError) else {
            return nil
        }
        switch context.biometryType {
        case .faceID:
            return .faceID
        case .touchID:
            return .touchID
        default:
            return .biometrics
        }
    }

    static func hasStoredPassword() -> Bool {
        let context = LAContext()
        context.interactionNotAllowed = true
        let query: [String: Any] = [
            kSecClass as String: kSecClassGenericPassword,
            kSecAttrService as String: service,
            kSecAttrAccount as String: account,
            kSecReturnAttributes as String: true,
            kSecUseAuthenticationContext as String: context,
        ]
        let status = SecItemCopyMatching(query as CFDictionary, nil)
        return status == errSecSuccess || status == errSecInteractionNotAllowed
    }

    static func saveMasterPassword(_ password: String) throws {
        deleteMasterPassword()

        var cfError: Unmanaged<CFError>?
        guard let accessControl = SecAccessControlCreateWithFlags(
            kCFAllocatorDefault,
            kSecAttrAccessibleWhenUnlockedThisDeviceOnly,
            .biometryCurrentSet,
            &cfError
        ) else {
            if let err = cfError?.takeRetainedValue() as Error? {
                throw err
            }
            throw VaultStoreError.keychainFailure(errSecParam)
        }

        let data = Data(password.utf8)
        let query: [String: Any] = [
            kSecClass as String: kSecClassGenericPassword,
            kSecAttrService as String: service,
            kSecAttrAccount as String: account,
            kSecAttrAccessControl as String: accessControl,
            kSecValueData as String: data,
        ]
        let status = SecItemAdd(query as CFDictionary, nil)
        guard status == errSecSuccess else {
            throw VaultStoreError.keychainFailure(status)
        }
    }

    static func readMasterPassword(reason: String) async throws -> String {
        let context = LAContext()
        context.localizedFallbackTitle = ""

        do {
            let ok = try await context.evaluatePolicy(
                .deviceOwnerAuthenticationWithBiometrics,
                localizedReason: reason
            )
            guard ok else {
                throw VaultStoreError.biometricCancelled
            }
        } catch let laError as LAError {
            switch laError.code {
            case .userCancel, .appCancel, .systemCancel, .userFallback:
                throw VaultStoreError.biometricCancelled
            default:
                throw laError
            }
        }

        return try await Task.detached(priority: .userInitiated) {
            let query: [String: Any] = [
                kSecClass as String: kSecClassGenericPassword,
                kSecAttrService as String: service,
                kSecAttrAccount as String: account,
                kSecReturnData as String: true,
                kSecMatchLimit as String: kSecMatchLimitOne,
                kSecUseAuthenticationContext as String: context,
            ]
            var item: CFTypeRef?
            let status = SecItemCopyMatching(query as CFDictionary, &item)
            if status == errSecUserCanceled {
                throw VaultStoreError.biometricCancelled
            }
            guard status == errSecSuccess,
                  let data = item as? Data,
                  let password = String(data: data, encoding: .utf8) else {
                throw VaultStoreError.keychainFailure(status)
            }
            return password
        }.value
    }

    static func deleteMasterPassword() {
        let query: [String: Any] = [
            kSecClass as String: kSecClassGenericPassword,
            kSecAttrService as String: service,
            kSecAttrAccount as String: account,
        ]
        SecItemDelete(query as CFDictionary)
    }
}

private struct VaultSnapshot {
    let credentials: [FfiCredential]
    let health: FfiVaultHealth
    let format: FfiVaultFormat
    let needsCryptoUpgrade: Bool
    let needsMigration: Bool
    let selectedDetail: FfiCredential?
}

/// Serializes all `FfiVaultSession` access on a dedicated background queue so Argon2id
/// key derivation and encrypted disk I/O never block `@MainActor` or contend concurrently.
private final class VaultSerialExecutor: @unchecked Sendable {
    private let queue = DispatchQueue(label: "com.ishtiaque05.sekrets.ffi", qos: .userInitiated)
    private var session: FfiVaultSession?

    func run<T>(_ work: @escaping () throws -> T) async throws -> T {
        try await withCheckedThrowingContinuation { continuation in
            queue.async {
                do {
                    continuation.resume(returning: try work())
                } catch {
                    continuation.resume(throwing: error)
                }
            }
        }
    }

    func openWithSession(
        _ opener: @escaping () throws -> FfiVaultSession,
        query: String,
        filter: FfiHealthFilter
    ) async throws -> VaultSnapshot {
        try await run {
            let newSession = try opener()
            self.session = newSession
            return self.makeSnapshot(session: newSession, query: query, filter: filter, selectedKey: nil)
        }
    }

    func withSession<T>(_ work: @escaping (FfiVaultSession) throws -> T) async throws -> T {
        try await run {
            guard let session = self.session else {
                throw VaultStoreError.sessionLocked
            }
            return try work(session)
        }
    }

    func mutateAndSnapshot(
        query: String,
        filter: FfiHealthFilter,
        selectedKey: CredentialKey?,
        _ mutation: @escaping (FfiVaultSession) throws -> CredentialKey?
    ) async throws -> (VaultSnapshot, CredentialKey?) {
        try await run {
            guard let session = self.session else {
                throw VaultStoreError.sessionLocked
            }
            let updatedSelection = try mutation(session)
            let snapshot = self.makeSnapshot(
                session: session,
                query: query,
                filter: filter,
                selectedKey: updatedSelection ?? selectedKey
            )
            return (snapshot, updatedSelection)
        }
    }

    func fetchSnapshot(
        query: String,
        filter: FfiHealthFilter,
        selectedKey: CredentialKey?
    ) async throws -> VaultSnapshot {
        try await run {
            guard let session = self.session else {
                throw VaultStoreError.sessionLocked
            }
            return self.makeSnapshot(
                session: session,
                query: query,
                filter: filter,
                selectedKey: selectedKey
            )
        }
    }

    func clearSession() {
        queue.async {
            self.session = nil
        }
    }

    private func makeSnapshot(
        session: FfiVaultSession,
        query: String,
        filter: FfiHealthFilter,
        selectedKey: CredentialKey?
    ) -> VaultSnapshot {
        let credentials = session.search(query: query, filter: filter)
        let health = session.healthSummary()
        let format = session.format()
        let needsCrypto = session.needsCryptoUpgrade()
        let needsMig = session.needsMigration()
        let detail: FfiCredential? = selectedKey.flatMap { key in
            session.getCredential(account: key.account, username: key.username)
        }
        return VaultSnapshot(
            credentials: credentials,
            health: health,
            format: format,
            needsCryptoUpgrade: needsCrypto,
            needsMigration: needsMig,
            selectedDetail: detail
        )
    }
}

@MainActor
final class VaultStore: ObservableObject {
    static let idleTimeoutSeconds: TimeInterval = 300 // 5 minutes
    static let clipboardExpirationSeconds: Int = 25

    @Published private(set) var route: VaultRoute = .loading
    @Published private(set) var vaultPathDisplay: String = ""
    @Published private(set) var startupError: String?
    @Published var authNotice: String?
    @Published private(set) var isWorking: Bool = false

    @Published private(set) var vaultFormat: FfiVaultFormat = .v2QuantumHardened
    @Published private(set) var needsCryptoUpgrade: Bool = false
    @Published private(set) var needsMigration: Bool = false
    @Published var upgradeBannerDismissed: Bool = false

    @Published private(set) var credentials: [FfiCredential] = []
    @Published private(set) var health: FfiVaultHealth?
    @Published var searchQuery: String = ""
    @Published var activeFilter: FfiHealthFilter = .all
    @Published var selectedKey: CredentialKey?
    @Published private(set) var selectedDetail: FfiCredential?

    @Published private(set) var copyFeedback: CopyFeedbackState?
    @Published var statusBanner: StatusMessage?

    @Published private(set) var biometricKind: BiometricKind?
    @Published private(set) var isBiometricEnrolled: Bool = false
    @Published var pendingExternalImportURL: URL?
    @Published var isPrivacyShieldActive: Bool = false

    private let executor = VaultSerialExecutor()
    private var sessionGeneration: UInt64 = 0
    private var lastActivityDate: Date = Date()
    private var copyCountdownTimer: Timer?
    private var idleCheckTimer: Timer?
    private var hasInitializedStorage = false
    private var trackedTempFiles: [URL] = []

    var needsUpgradeBanner: Bool {
        (needsCryptoUpgrade || needsMigration) && !upgradeBannerDismissed
    }

    var selectedCredential: FfiCredential? {
        guard let selectedKey else { return nil }
        if let inList = credentials.first(where: { $0.account == selectedKey.account && $0.username == selectedKey.username }) {
            return inList
        }
        return selectedDetail
    }

    init() {
        refreshBiometricState()
        startIdleMonitor()
    }

    deinit {
        copyCountdownTimer?.invalidate()
        idleCheckTimer?.invalidate()
    }

    func initializeStorageIfNeeded() {
        guard !hasInitializedStorage else { return }

        do {
            guard let appSupport = FileManager.default.urls(for: .applicationSupportDirectory, in: .userDomainMask).first else {
                throw VaultStoreError.storageUnavailable
            }
            let dataDir = appSupport.appendingPathComponent("sekrets", isDirectory: true)
            try FileManager.default.createDirectory(at: dataDir, withIntermediateDirectories: true)
            try? (dataDir as NSURL).setResourceValue(true, forKey: .isExcludedFromBackupKey)

            try initStorageDir(dataDir: dataDir.path)
            hasInitializedStorage = true
            vaultPathDisplay = vaultFilePath()
            startupError = nil
            route = vaultExists() ? .unlockVault : .createVault
        } catch {
            startupError = VaultErrorMapper.userMessage(for: error)
            route = .createVault
        }

        refreshBiometricState()
    }

    func refreshBiometricState() {
        biometricKind = BiometricKeychainHelper.availableBiometricKind()
        isBiometricEnrolled = BiometricKeychainHelper.hasStoredPassword()
    }

    func recordUserActivity() {
        lastActivityDate = Date()
    }

    func handleScenePhaseChange(_ phase: ScenePhase) {
        switch phase {
        case .inactive:
            isPrivacyShieldActive = route == .unlocked
        case .background:
            isPrivacyShieldActive = route == .unlocked
            if route == .unlocked {
                checkIdleLockIfNeeded()
            }
        case .active:
            if route == .unlocked {
                checkIdleLockIfNeeded()
            }
            isPrivacyShieldActive = false
            refreshBiometricState()
        @unknown default:
            isPrivacyShieldActive = route == .unlocked
        }
    }

    func checkIdleLockIfNeeded() {
        guard route == .unlocked else { return }
        if Date().timeIntervalSince(lastActivityDate) >= Self.idleTimeoutSeconds {
            lock(reason: "Vault locked automatically after 5 minutes of inactivity.")
        }
    }

    func handleIncomingURL(_ url: URL) {
        guard url.isFileURL else { return }
        pendingExternalImportURL = url
    }

    // MARK: - Auth & Session Lifecycle

    func createVault(masterPassword: String, confirmPassword: String, enableBiometrics: Bool) async -> String? {
        if masterPassword.isEmpty {
            return VaultStoreError.emptyMasterPassword.localizedDescription
        }
        if masterPassword != confirmPassword {
            return VaultStoreError.passwordMismatch.localizedDescription
        }

        isWorking = true
        defer { isWorking = false }

        let gen = sessionGeneration
        do {
            let snapshot = try await executor.openWithSession(
                { try SekretsFFI.createVault(masterPassword: masterPassword) },
                query: "",
                filter: .all
            )
            guard gen == sessionGeneration else { return nil }

            if enableBiometrics, biometricKind != nil {
                try? BiometricKeychainHelper.saveMasterPassword(masterPassword)
            } else {
                BiometricKeychainHelper.deleteMasterPassword()
            }
            refreshBiometricState()

            applyUnlockedSnapshot(snapshot, resetFilters: true)
            authNotice = nil
            statusBanner = StatusMessage(tone: .success, text: "Vault created with Quantum-Hardened v2 encryption.")
            return nil
        } catch {
            return VaultErrorMapper.userMessage(for: error)
        }
    }

    func unlockVault(masterPassword: String, enableBiometrics: Bool) async -> String? {
        if masterPassword.isEmpty {
            return VaultStoreError.emptyMasterPassword.localizedDescription
        }

        isWorking = true
        defer { isWorking = false }

        let gen = sessionGeneration
        do {
            let snapshot = try await executor.openWithSession(
                { try SekretsFFI.unlockVault(masterPassword: masterPassword) },
                query: "",
                filter: .all
            )
            guard gen == sessionGeneration else { return nil }

            if enableBiometrics, biometricKind != nil {
                try? BiometricKeychainHelper.saveMasterPassword(masterPassword)
                refreshBiometricState()
            }

            applyUnlockedSnapshot(snapshot, resetFilters: true)
            authNotice = nil
            return nil
        } catch {
            return VaultErrorMapper.userMessage(for: error)
        }
    }

    func unlockWithBiometrics() async -> String? {
        guard let kind = biometricKind, isBiometricEnrolled else {
            return VaultStoreError.biometricUnavailable.localizedDescription
        }

        isWorking = true
        defer { isWorking = false }

        let gen = sessionGeneration
        do {
            let storedPassword = try await BiometricKeychainHelper.readMasterPassword(
                reason: "Unlock your Sekrets vault with \(kind.displayName)"
            )
            let snapshot = try await executor.openWithSession(
                { try SekretsFFI.unlockVault(masterPassword: storedPassword) },
                query: "",
                filter: .all
            )
            guard gen == sessionGeneration else { return nil }

            applyUnlockedSnapshot(snapshot, resetFilters: true)
            authNotice = nil
            return nil
        } catch VaultStoreError.biometricCancelled {
            return nil
        } catch {
            if VaultErrorMapper.isWrongPassword(error) {
                BiometricKeychainHelper.deleteMasterPassword()
                refreshBiometricState()
                return "Saved \(kind.displayName) credential no longer matches this vault. Please unlock with your master password."
            }
            return VaultErrorMapper.userMessage(for: error)
        }
    }

    func importAsNewVault(stagedFile: StagedImportFile, importPassword: String) async -> String? {
        if importPassword.isEmpty {
            return "Please enter the master password for this .enc file."
        }

        isWorking = true
        defer { isWorking = false }

        let gen = sessionGeneration
        let path = stagedFile.localTempURL.path
        do {
            let snapshot = try await executor.openWithSession(
                { try importAsNewVaultFfi(importPath: path, importPassword: importPassword) },
                query: "",
                filter: .all
            )
            cleanupStagedFile(stagedFile)
            guard gen == sessionGeneration else { return nil }

            BiometricKeychainHelper.deleteMasterPassword()
            refreshBiometricState()
            vaultPathDisplay = vaultFilePath()
            applyUnlockedSnapshot(snapshot, resetFilters: true)
            authNotice = nil
            statusBanner = StatusMessage(
                tone: .success,
                text: "Imported vault and unlocked (\(snapshot.credentials.count) credential\(snapshot.credentials.count == 1 ? "" : "s"))."
            )
            return nil
        } catch {
            return VaultErrorMapper.userMessage(for: error)
        }
    }

    func lock(reason: String? = "Vault locked.") {
        sessionGeneration &+= 1
        executor.clearSession()

        // Purge clipboard immediately only if a secret copied in this session is still active.
        if let activeCopy = copyFeedback, Date() < activeCopy.expiresAt {
            UIPasteboard.general.items = []
        }
        copyCountdownTimer?.invalidate()
        copyCountdownTimer = nil
        copyFeedback = nil

        credentials = []
        health = nil
        selectedKey = nil
        selectedDetail = nil
        searchQuery = ""
        activeFilter = .all
        upgradeBannerDismissed = false
        statusBanner = nil
        isWorking = false
        isPrivacyShieldActive = false

        cleanupAllTrackedTempFiles()
        authNotice = reason
        if hasInitializedStorage {
            route = vaultExists() ? .unlockVault : .createVault
        } else {
            route = .createVault
        }
    }

    // MARK: - Search, Selection & Upgrade

    func refreshCredentials() async {
        guard route == .unlocked else { return }
        let gen = sessionGeneration
        let query = searchQuery
        let filter = activeFilter
        let key = selectedKey

        do {
            let snapshot = try await executor.fetchSnapshot(query: query, filter: filter, selectedKey: key)
            guard gen == sessionGeneration else { return }
            applySnapshot(snapshot)
        } catch {
            // If session was concurrently cleared, ignore.
        }
    }

    func selectFilter(_ filter: FfiHealthFilter) {
        recordUserActivity()
        activeFilter = filter
        Task {
            await refreshCredentials()
        }
    }

    func selectCredential(_ key: CredentialKey?) {
        recordUserActivity()
        selectedKey = key
        Task {
            await refreshCredentials()
        }
    }

    func upgradeVaultToV2() async {
        recordUserActivity()
        isWorking = true
        defer { isWorking = false }

        let gen = sessionGeneration
        let query = searchQuery
        let filter = activeFilter
        let key = selectedKey

        do {
            var backupSlot: UInt32?
            let (snapshot, _) = try await executor.mutateAndSnapshot(
                query: query,
                filter: filter,
                selectedKey: key
            ) { session in
                backupSlot = try session.upgradeToV2()
                return key
            }
            guard gen == sessionGeneration else { return }

            applySnapshot(snapshot)
            upgradeBannerDismissed = true
            if let backupSlot {
                statusBanner = StatusMessage(
                    tone: .success,
                    text: "Upgraded vault to Quantum-Hardened v2. Backup saved in Version \(backupSlot)."
                )
            } else {
                statusBanner = StatusMessage(
                    tone: .success,
                    text: "Vault is already using Quantum-Hardened v2."
                )
            }
        } catch {
            statusBanner = StatusMessage(tone: .danger, text: VaultErrorMapper.userMessage(for: error))
        }
    }

    // MARK: - Credential CRUD

    func addCredential(account: String, username: String, password: String) async throws {
        recordUserActivity()
        isWorking = true
        defer { isWorking = false }

        let gen = sessionGeneration
        let query = searchQuery
        let filter = activeFilter
        let newKey = CredentialKey(account: account, username: username)

        let (snapshot, _) = try await executor.mutateAndSnapshot(
            query: query,
            filter: filter,
            selectedKey: newKey
        ) { session in
            try session.addCredential(account: account, username: username, password: password)
            return newKey
        }
        guard gen == sessionGeneration else { return }

        selectedKey = newKey
        applySnapshot(snapshot)
        statusBanner = StatusMessage(tone: .success, text: "Added credential for \(account).")
    }

    func updateCredential(
        oldAccount: String,
        oldUsername: String,
        newAccount: String,
        newUsername: String,
        newPassword: String
    ) async throws {
        recordUserActivity()
        isWorking = true
        defer { isWorking = false }

        let gen = sessionGeneration
        let query = searchQuery
        let filter = activeFilter
        let newKey = CredentialKey(account: newAccount, username: newUsername)

        let (snapshot, _) = try await executor.mutateAndSnapshot(
            query: query,
            filter: filter,
            selectedKey: newKey
        ) { session in
            try session.renameOrUpdateCredential(
                oldAccount: oldAccount,
                oldUsername: oldUsername,
                newAccount: newAccount,
                newUsername: newUsername,
                newPassword: newPassword
            )
            return newKey
        }
        guard gen == sessionGeneration else { return }

        selectedKey = newKey
        applySnapshot(snapshot)
        statusBanner = StatusMessage(tone: .success, text: "Updated credential for \(newAccount).")
    }

    func deleteCredential(account: String, username: String) async {
        recordUserActivity()
        isWorking = true
        defer { isWorking = false }

        let gen = sessionGeneration
        let query = searchQuery
        let filter = activeFilter
        let deletedKey = CredentialKey(account: account, username: username)
        let remainingSelection = (selectedKey == deletedKey) ? nil : selectedKey

        do {
            let (snapshot, _) = try await executor.mutateAndSnapshot(
                query: query,
                filter: filter,
                selectedKey: remainingSelection
            ) { session in
                try session.deleteCredential(account: account, username: username)
                return remainingSelection
            }
            guard gen == sessionGeneration else { return }

            if selectedKey == deletedKey {
                selectedKey = nil
                selectedDetail = nil
            }
            applySnapshot(snapshot)
            statusBanner = StatusMessage(tone: .info, text: "Deleted credential for \(account).")
        } catch {
            statusBanner = StatusMessage(tone: .danger, text: VaultErrorMapper.userMessage(for: error))
        }
    }

    // MARK: - Password Analytics & Generator

    func analyzePassword(_ password: String, userInputs: [String] = []) async -> FfiPasswordAnalysis {
        await Task.detached(priority: .userInitiated) {
            analyzePasswordFfi(password: password, userInputs: userInputs)
        }.value
    }

    func generatePassword(length: Int, upper: Bool, lower: Bool, digits: Bool, symbols: Bool) async -> String {
        recordUserActivity()
        let opts = FfiGeneratorOptions(
            length: UInt32(max(4, min(128, length))),
            upper: upper,
            lower: lower,
            digits: digits,
            symbols: symbols
        )
        return await Task.detached(priority: .userInitiated) {
            generatePasswordFfi(options: opts)
        }.value
    }

    // MARK: - Vault Management (Import, Versions, Master Password, Export, Biometrics)

    func loadVersions() async throws -> [FfiVersionInfo] {
        recordUserActivity()
        return try await executor.withSession { session in
            try session.listVersions()
        }
    }

    func restoreVersion(number: UInt32, versionPassword: String) async throws {
        recordUserActivity()
        isWorking = true
        defer { isWorking = false }

        let gen = sessionGeneration
        let query = searchQuery
        let filter = activeFilter

        let (snapshot, _) = try await executor.mutateAndSnapshot(
            query: query,
            filter: filter,
            selectedKey: nil
        ) { session in
            try session.switchVersion(number: number, versionPassword: versionPassword)
            return nil
        }
        guard gen == sessionGeneration else { return }

        selectedKey = nil
        selectedDetail = nil
        applySnapshot(snapshot)
        statusBanner = StatusMessage(
            tone: .success,
            text: "Restored Version \(number). Previous state was backed up automatically."
        )
    }

    func importIntoVault(stagedFile: StagedImportFile, importPassword: String, mode: FfiImportMode) async throws -> FfiImportSummary {
        recordUserActivity()
        isWorking = true
        defer { isWorking = false }

        let gen = sessionGeneration
        let query = searchQuery
        let filter = activeFilter
        let path = stagedFile.localTempURL.path

        var summary: FfiImportSummary!
        let (snapshot, _) = try await executor.mutateAndSnapshot(
            query: query,
            filter: filter,
            selectedKey: selectedKey
        ) { session in
            summary = try session.importFile(importPath: path, importPassword: importPassword, mode: mode)
            return nil
        }
        cleanupStagedFile(stagedFile)
        guard gen == sessionGeneration else { return summary }

        applySnapshot(snapshot)
        let backupNote = summary.backupSlot.map { " Backup saved in Version \($0)." } ?? ""
        statusBanner = StatusMessage(
            tone: .success,
            text: "Imported \(summary.imported) credential\(summary.imported == 1 ? "" : "s") (\(summary.skippedExisting) skipped).\(backupNote)"
        )
        return summary
    }

    func changeMasterPassword(newPassword: String, confirmPassword: String) async throws {
        recordUserActivity()
        if newPassword.isEmpty {
            throw VaultStoreError.emptyMasterPassword
        }
        if newPassword != confirmPassword {
            throw VaultStoreError.passwordMismatch
        }

        isWorking = true
        defer { isWorking = false }

        let gen = sessionGeneration
        let query = searchQuery
        let filter = activeFilter

        let (snapshot, _) = try await executor.mutateAndSnapshot(
            query: query,
            filter: filter,
            selectedKey: selectedKey
        ) { session in
            try session.changeMasterPassword(newPassword: newPassword)
            return nil
        }
        guard gen == sessionGeneration else { return }

        if isBiometricEnrolled {
            try? BiometricKeychainHelper.saveMasterPassword(newPassword)
            refreshBiometricState()
        }

        applySnapshot(snapshot)
        statusBanner = StatusMessage(
            tone: .success,
            text: "Master password updated and vault re-encrypted as Quantum-Hardened v2."
        )
    }

    func enableBiometricUnlock(verifyingMasterPassword password: String) async throws {
        guard let kind = biometricKind else {
            throw VaultStoreError.biometricUnavailable
        }
        if password.isEmpty {
            throw VaultStoreError.emptyMasterPassword
        }

        // Verify password actually unlocks the on-disk vault before caching in Keychain.
        try await executor.run {
            _ = try SekretsFFI.unlockVault(masterPassword: password)
        }

        let context = LAContext()
        context.localizedFallbackTitle = ""
        let ok = try await context.evaluatePolicy(
            .deviceOwnerAuthenticationWithBiometrics,
            localizedReason: "Enable \(kind.displayName) quick unlock for Sekrets"
        )
        guard ok else {
            throw VaultStoreError.biometricCancelled
        }

        try BiometricKeychainHelper.saveMasterPassword(password)
        refreshBiometricState()
        statusBanner = StatusMessage(tone: .success, text: "\(kind.displayName) quick unlock enabled.")
    }

    func disableBiometricUnlock() {
        BiometricKeychainHelper.deleteMasterPassword()
        refreshBiometricState()
        statusBanner = StatusMessage(tone: .info, text: "Biometric quick unlock disabled.")
    }

    func prepareEncryptedBackupURL() async throws -> URL {
        recordUserActivity()
        let formatter = DateFormatter()
        formatter.dateFormat = "yyyyMMdd-HHmmss"
        let stamp = formatter.string(from: Date())
        let destURL = FileManager.default.temporaryDirectory
            .appendingPathComponent("sekrets-backup-\(stamp).enc")
        try? FileManager.default.removeItem(at: destURL)

        try await executor.withSession { session in
            try session.exportEncryptedVaultCopy(destPath: destURL.path)
        }
        trackedTempFiles.append(destURL)
        return destURL
    }

    // MARK: - Security-Scoped .enc File Staging

    func stageImportFile(from url: URL) async throws -> StagedImportFile {
        recordUserActivity()
        let tempURL = FileManager.default.temporaryDirectory
            .appendingPathComponent("sekrets-import-\(UUID().uuidString).enc")

        let detected: FfiVaultFormat? = try await Task.detached(priority: .userInitiated) {
            let needsStop = url.startAccessingSecurityScopedResource()
            defer {
                if needsStop {
                    url.stopAccessingSecurityScopedResource()
                }
            }

            var coordinatorError: NSError?
            var copyError: Error?
            let coordinator = NSFileCoordinator()
            coordinator.coordinate(readingItemAt: url, options: [], error: &coordinatorError) { accessibleURL in
                do {
                    try? FileManager.default.removeItem(at: tempURL)
                    let data = try Data(contentsOf: accessibleURL)
                    try data.write(to: tempURL, options: [.atomic, .completeFileProtection])
                } catch {
                    copyError = error
                }
            }

            if let coordinatorError {
                throw VaultStoreError.fileCopyFailed(coordinatorError.localizedDescription)
            }
            if let copyError {
                throw VaultStoreError.fileCopyFailed(copyError.localizedDescription)
            }

            return try? detectVaultFormat(path: tempURL.path)
        }.value

        trackedTempFiles.append(tempURL)
        return StagedImportFile(
            id: UUID(),
            originalName: url.lastPathComponent,
            localTempURL: tempURL,
            detectedFormat: detected
        )
    }

    func cleanupStagedFile(_ file: StagedImportFile?) {
        guard let file else { return }
        cleanupTemporaryFile(at: file.localTempURL)
    }

    func cleanupTemporaryFile(at url: URL?) {
        guard let url else { return }
        try? FileManager.default.removeItem(at: url)
        trackedTempFiles.removeAll { $0 == url }
    }

    // MARK: - 25-Second Local-Only Clipboard

    func copySecret(
        _ secret: String,
        label: String,
        credentialKey: CredentialKey? = nil,
        historyIndex: Int? = nil
    ) {
        recordUserActivity()
        let ttl = Self.clipboardExpirationSeconds
        let expiresAt = Date().addingTimeInterval(TimeInterval(ttl))

        UIPasteboard.general.setItems(
            [[UTType.plainText.identifier: secret]],
            options: [
                .expirationDate: expiresAt,
                .localOnly: true,
            ]
        )

        let feedback = UINotificationFeedbackGenerator()
        feedback.notificationOccurred(.success)

        copyCountdownTimer?.invalidate()
        copyFeedback = CopyFeedbackState(
            id: UUID(),
            label: label,
            credentialKey: credentialKey,
            historyIndex: historyIndex,
            expiresAt: expiresAt,
            remainingSeconds: ttl
        )

        copyCountdownTimer = Timer.scheduledTimer(withTimeInterval: 1.0, repeats: true) { [weak self] _ in
            Task { @MainActor [weak self] in
                guard let self, var current = self.copyFeedback else { return }
                let remaining = Int(ceil(current.expiresAt.timeIntervalSinceNow))
                if remaining <= 0 {
                    self.copyCountdownTimer?.invalidate()
                    self.copyCountdownTimer = nil
                    self.copyFeedback = nil
                } else {
                    current.remainingSeconds = remaining
                    self.copyFeedback = current
                }
            }
        }
    }

    func dismissCopyFeedback() {
        copyCountdownTimer?.invalidate()
        copyCountdownTimer = nil
        copyFeedback = nil
    }

    // MARK: - Internal Helpers

    private func applyUnlockedSnapshot(_ snapshot: VaultSnapshot, resetFilters: Bool) {
        if resetFilters {
            searchQuery = ""
            activeFilter = .all
            selectedKey = nil
            selectedDetail = nil
            upgradeBannerDismissed = false
        }
        lastActivityDate = Date()
        applySnapshot(snapshot)
        route = .unlocked
    }

    private func applySnapshot(_ snapshot: VaultSnapshot) {
        credentials = snapshot.credentials
        health = snapshot.health
        vaultFormat = snapshot.format
        needsCryptoUpgrade = snapshot.needsCryptoUpgrade
        needsMigration = snapshot.needsMigration
        selectedDetail = snapshot.selectedDetail
        if selectedKey != nil && snapshot.selectedDetail == nil {
            selectedKey = nil
        }
    }

    private func startIdleMonitor() {
        idleCheckTimer?.invalidate()
        idleCheckTimer = Timer.scheduledTimer(withTimeInterval: 15.0, repeats: true) { [weak self] _ in
            Task { @MainActor [weak self] in
                self?.checkIdleLockIfNeeded()
            }
        }
    }

    private func cleanupAllTrackedTempFiles() {
        for url in trackedTempFiles {
            try? FileManager.default.removeItem(at: url)
        }
        trackedTempFiles.removeAll()
    }
}
