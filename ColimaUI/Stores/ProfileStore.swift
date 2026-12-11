import Foundation
import Observation
import os

/// Holds Colima profile state, Docker contexts, per-profile logs/status, and polling lifecycle.
@Observable
@MainActor
final class ProfileStore {
    enum SidebarSelection: Hashable, Sendable {
        case overview(String)
        case containers(String)
        case images(String)

        var profileName: String {
            switch self {
            case .overview(let name), .containers(let name), .images(let name):
                return name
            }
        }
    }

    enum ProfileTab: String, CaseIterable, Identifiable, Sendable {
        case overview = "Overview"
        case config = "Config"
        case logs = "Logs"

        var id: String { rawValue }
    }

    private(set) var profiles: [ColimaProfile] = []
    private(set) var dockerContexts: [DockerContext] = []
    private(set) var binaryResolution: BinaryResolution
    private(set) var inFlightProfiles: Set<String> = []
    private(set) var isLoading = false
    private(set) var lastError: String?

    var sidebarSelection: SidebarSelection?
    var selectedProfileTab: ProfileTab = .overview
    var showNewProfileSheet = false
    /// Unsaved colima.yaml edits per profile, kept across Config tab switches until Save or Reload.
    var configDrafts: [String: String] = [:]

    private(set) var statusByProfile: [String: ColimaStatus] = [:]
    private(set) var logsByProfile: [String: [String]] = [:]
    private(set) var runningContainersByProfile: [String: [Container]] = [:]
    private(set) var inFlightPopoverContainers: Set<String> = []

    private let service: any ColimaServicing
    private let locator: any BinaryLocating
    private let runner: any CommandRunner
    private let maxOutputLines = 500
    private let pollingInterval: Duration = .seconds(5)

    private var activeActionTasks: [String: Task<Void, Never>] = [:]
    private var engineCache: [String: any ContainerEngine] = [:]
    private var isMenuBarVisible = false
    private var isMainWindowVisible = false
    private var pollingTask: Task<Void, Never>?

    init(
        service: any ColimaServicing = ColimaService(),
        locator: any BinaryLocating = BinaryLocator.live(),
        runner: any CommandRunner = ProcessRunner()
    ) {
        self.service = service
        self.locator = locator
        self.runner = runner
        self.binaryResolution = locator.locateAll()
    }

    var isColimaMissing: Bool {
        !binaryResolution.isColimaAvailable
    }

    var isDockerMissing: Bool {
        !binaryResolution.isDockerAvailable
    }

    var runningCount: Int {
        profiles.count(where: \.isRunning)
    }

    var hasActiveActions: Bool {
        !inFlightProfiles.isEmpty
    }

    func isInFlight(_ profileName: String) -> Bool {
        inFlightProfiles.contains(profileName)
    }

    func isPopoverContainerInFlight(_ containerID: String, in profileName: String) -> Bool {
        inFlightPopoverContainers.contains(popoverContainerKey(containerID, in: profileName))
    }

    func recheckBinaries() {
        let next = locator.locateAll()
        if binaryResolution != next {
            binaryResolution = next
        }
    }

    func dismissError() {
        lastError = nil
    }

    func refresh(silent: Bool = false) async {
        recheckBinaries()
        guard !isColimaMissing else {
            if !profiles.isEmpty { profiles = [] }
            if !dockerContexts.isEmpty { dockerContexts = [] }
            if !statusByProfile.isEmpty { statusByProfile = [:] }
            if !runningContainersByProfile.isEmpty { runningContainersByProfile = [:] }
            return
        }

        if !silent {
            isLoading = true
        }
        defer {
            if !silent {
                isLoading = false
            }
        }

        do {
            let nextProfiles = try await service.listProfiles()
            if profiles != nextProfiles {
                profiles = nextProfiles
            }
            let nextContexts: [DockerContext]
            if binaryResolution.isDockerAvailable {
                nextContexts = (try? await service.listDockerContexts()) ?? []
            } else {
                nextContexts = []
            }
            if dockerContexts != nextContexts {
                dockerContexts = nextContexts
            }

            pruneInactiveProfileState()

            if isMenuBarVisible {
                await refreshRunningContainersForPopover()
            }
        } catch let error as CommandError {
            handleCommandError(error)
        } catch {
            lastError = error.localizedDescription
        }
    }

    func loadStatus(for profileName: String) async {
        if let profile = profiles.first(where: { $0.name == profileName }), !profile.isRunning {
            statusByProfile.removeValue(forKey: profileName)
            return
        }

        do {
            let status = try await service.status(profile: profileName)
            statusByProfile[profileName] = status
        } catch let error as CommandError {
            if case .binaryNotFound(let name, _) = error, name == BinaryKind.colima.rawValue {
                handleCommandError(error)
            } else {
                AppLogger.colima.debug("Status lookup failed for \(profileName, privacy: .public): \(error.localizedDescription, privacy: .public)")
            }
        } catch {
            AppLogger.colima.debug("Status lookup failed for \(profileName, privacy: .public): \(error.localizedDescription, privacy: .public)")
        }
    }

    func start(profile: String) async {
        await runProfileAction(profile) { [service] in
            self.appendLogLine("$ colima start \(profile)", for: profile)
            try await self.drainStream(service.start(profile: profile), for: profile)
        }
    }

    func createAndStart(config: ProfileCreateConfig) async {
        await runProfileAction(config.name) { [service] in
            self.appendLogLine("$ \(config.commandPreview())", for: config.name)
            try await self.drainStream(service.createAndStart(config: config), for: config.name)
        }
    }

    func stop(profile: String) async {
        await runProfileAction(profile) { [service] in
            self.appendLogLine("$ colima stop \(profile)", for: profile)
            try await service.stop(profile: profile)
            self.appendLogLine("Stopped profile '\(profile)'.", for: profile)
        }
    }

    func restart(profile: String) async {
        await runProfileAction(profile) { [service] in
            self.appendLogLine("$ colima restart \(profile)", for: profile)
            try await self.drainStream(service.restart(profile: profile), for: profile)
        }
    }

    func delete(profile: String) async {
        await runProfileAction(profile) { [service] in
            try await service.delete(profile: profile)
            self.statusByProfile.removeValue(forKey: profile)
            self.logsByProfile.removeValue(forKey: profile)
            self.runningContainersByProfile.removeValue(forKey: profile)
            self.configDrafts.removeValue(forKey: profile)
        }
    }

    func cancelAction(for profileName: String) {
        guard let task = activeActionTasks[profileName] else { return }
        appendLogLine("Cancelling operation for '\(profileName)'…", for: profileName)
        task.cancel()
    }

    func clearLogs(for profileName: String) {
        logsByProfile[profileName] = []
    }

    func configFileURL(for profileName: String) -> URL {
        service.configFileURL(for: profileName)
    }

    func readConfig(for profileName: String) async throws -> String {
        try await service.readConfig(for: profileName)
    }

    func writeConfig(_ contents: String, for profileName: String) async throws {
        try await service.writeConfig(contents, for: profileName)
    }

    func openShell(for profileName: String) {
        let script = ColimaService.shellAppleScript(
            for: profileName,
            colimaPath: locator.locate(.colima)?.path ?? "colima"
        )
        do {
            try TerminalLauncher.runAppleScript(script)
        } catch {
            lastError = error.localizedDescription
        }
    }

    func engine(for profile: ColimaProfile) -> any ContainerEngine {
        let runtime = (statusByProfile[profile.name]?.runtime ?? profile.runtime ?? "docker")
            .trimmingCharacters(in: .whitespacesAndNewlines)
            .lowercased()
        let cacheKey = "\(profile.name)::\(runtime)"
        if let cached = engineCache[cacheKey] {
            return cached
        }

        let created: any ContainerEngine
        if runtime == "containerd" {
            created = CLIContainerEngine.nerdctl(profileName: profile.name, runner: runner, locator: locator)
        } else {
            created = CLIContainerEngine.docker(contextName: profile.dockerContextName, runner: runner, locator: locator)
        }
        engineCache[cacheKey] = created
        return created
    }

    func engine(for profileName: String) -> any ContainerEngine {
        if let profile = profiles.first(where: { $0.name == profileName }) {
            return engine(for: profile)
        }
        let contextName = ColimaService.dockerContextName(for: profileName)
        return CLIContainerEngine.docker(contextName: contextName, runner: runner, locator: locator)
    }

    func selectDockerContext(_ name: String) async {
        do {
            try await service.useDockerContext(name)
            dockerContexts = try await service.listDockerContexts()
        } catch let error as CommandError {
            handleCommandError(error)
        } catch {
            lastError = error.localizedDescription
        }
    }

    func setMenuBarVisible(_ visible: Bool) {
        guard isMenuBarVisible != visible else { return }
        isMenuBarVisible = visible
        updatePollingState()
        if visible {
            Task { await refresh() }
        }
    }

    func setMainWindowVisible(_ visible: Bool) {
        guard isMainWindowVisible != visible else { return }
        isMainWindowVisible = visible
        updatePollingState()
        if visible {
            Task { await refresh() }
        }
    }

    func stopPopoverContainer(_ containerID: String, in profileName: String) async {
        let key = popoverContainerKey(containerID, in: profileName)
        guard !inFlightPopoverContainers.contains(key) else { return }
        inFlightPopoverContainers.insert(key)
        defer { inFlightPopoverContainers.remove(key) }

        do {
            try await engine(for: profileName).stopContainer(containerID)
            await refreshRunningContainers(for: profileName)
        } catch let error as CommandError {
            handleCommandError(error)
        } catch {
            lastError = error.localizedDescription
        }
    }

    // MARK: - Helpers

    private func runProfileAction(
        _ profile: String,
        operation: @escaping @MainActor () async throws -> Void
    ) async {
        guard !inFlightProfiles.contains(profile) else { return }
        inFlightProfiles.insert(profile)
        defer {
            inFlightProfiles.remove(profile)
            activeActionTasks.removeValue(forKey: profile)
        }

        let task = Task { @MainActor in
            do {
                try await operation()
            } catch is CancellationError {
                self.appendLogLine("Operation cancelled.", for: profile)
            } catch let error as CommandError {
                if case .cancelled = error {
                    self.appendLogLine("Operation cancelled.", for: profile)
                } else {
                    self.appendLogLine("Error: \(error.localizedDescription)", for: profile)
                    self.handleCommandError(error)
                }
            } catch {
                self.appendLogLine("Error: \(error.localizedDescription)", for: profile)
                self.lastError = error.localizedDescription
            }
        }
        activeActionTasks[profile] = task
        await task.value

        await refresh()
        if profiles.first(where: { $0.name == profile })?.isRunning == true {
            await loadStatus(for: profile)
        }
    }

    private func drainStream(_ stream: AsyncThrowingStream<String, Error>, for profile: String) async throws {
        for try await line in stream {
            appendLogLine(line, for: profile)
        }
    }

    private func appendLogLine(_ line: String, for profile: String) {
        var profileLines = logsByProfile[profile, default: []]
        profileLines.append(line)
        if profileLines.count > maxOutputLines {
            profileLines.removeFirst(profileLines.count - maxOutputLines)
        }
        logsByProfile[profile] = profileLines
    }

    private func handleCommandError(_ error: CommandError) {
        if case .binaryNotFound(let name, _) = error, name == BinaryKind.colima.rawValue {
            recheckBinaries()
            profiles = []
            dockerContexts = []
            statusByProfile = [:]
            runningContainersByProfile = [:]
        }
        lastError = error.localizedDescription
    }

    private func updatePollingState() {
        let shouldPoll = isMenuBarVisible || isMainWindowVisible
        if shouldPoll {
            guard pollingTask == nil else { return }
            pollingTask = Task { @MainActor [weak self] in
                while let self, !Task.isCancelled {
                    try? await Task.sleep(for: self.pollingInterval)
                    guard !Task.isCancelled, (self.isMenuBarVisible || self.isMainWindowVisible) else {
                        break
                    }
                    await self.refresh(silent: true)
                }
            }
        } else {
            pollingTask?.cancel()
            pollingTask = nil
        }
    }

    private func pruneInactiveProfileState() {
        let runningNames = Set(profiles.filter(\.isRunning).map(\.name))
        for key in statusByProfile.keys where !runningNames.contains(key) {
            statusByProfile.removeValue(forKey: key)
        }
        for key in runningContainersByProfile.keys where !runningNames.contains(key) {
            runningContainersByProfile.removeValue(forKey: key)
        }
    }

    private func refreshRunningContainersForPopover() async {
        let runningProfiles = profiles.filter(\.isRunning)
        for profile in runningProfiles {
            await refreshRunningContainers(for: profile.name)
        }
    }

    private func refreshRunningContainers(for profileName: String) async {
        do {
            let containers = try await engine(for: profileName).listContainers()
            runningContainersByProfile[profileName] = containers.filter(\.isRunning)
        } catch {
            AppLogger.colima.debug(
                "Popover container refresh failed for \(profileName, privacy: .public): \(error.localizedDescription, privacy: .public)"
            )
        }
    }

    private func popoverContainerKey(_ containerID: String, in profileName: String) -> String {
        "\(profileName)::\(containerID)"
    }
}
