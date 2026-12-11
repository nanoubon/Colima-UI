import Foundation
import Observation
import os

/// Filter options for the container table.
enum ContainerFilter: String, CaseIterable, Identifiable, Sendable {
    case all = "All"
    case running = "Running"
    case stopped = "Stopped"

    var id: String { rawValue }
}

/// Visual grouping of containers by Compose project or Standalone.
struct ContainerGroup: Identifiable, Equatable, Sendable {
    let id: String
    let title: String
    let isComposeProject: Bool
    let containers: [Container]
}

/// Holds container list, live stats, 60-sample sparkline history, log streaming, and in-flight locks.
@Observable
@MainActor
final class ContainerStore {
    static let maxStatsHistorySamples = 60
    private static let maxLogLines = 2000
    private static let pruneInFlightKey = "__prune_containers__"

    private(set) var containers: [Container] = []
    private(set) var statsByID: [String: ContainerStats] = [:]
    private(set) var statsHistory: [String: [ContainerStats]] = [:]
    private(set) var inFlightIDs: Set<String> = []
    var searchText: String = ""
    var filter: ContainerFilter = .all
    var selectedIDs: Set<String> = []
    private(set) var inspectedContainerID: String?
    private(set) var inspectInfo: ContainerInspectInfo?
    private(set) var logLines: [String] = []
    var followLogs: Bool = true
    private(set) var isStreamingLogs: Bool = false
    private(set) var isLoading: Bool = false
    private(set) var hasLoadedOnce: Bool = false
    private(set) var lastError: String?
    private(set) var lastPruneNotice: String?
    private(set) var activeProfileName: String?
    /// Bumped on every reset in `configure`, so a refresh started before a profile or engine switch drops its result.
    private var configGeneration = 0

    private var engine: (any ContainerEngine)?
    private var pollingTask: Task<Void, Never>?
    private var logStreamTask: Task<Void, Never>?
    private var activeLogStreamID: UUID?
    private let pollingInterval: Duration
    private let appleScriptRunner: @MainActor (String) throws -> Void

    init(
        pollingInterval: Duration = .seconds(3),
        appleScriptRunner: @escaping @MainActor (String) throws -> Void = { script in
            try TerminalLauncher.runAppleScript(script)
        }
    ) {
        self.pollingInterval = pollingInterval
        self.appleScriptRunner = appleScriptRunner
    }

    // MARK: - Computed

    var filteredContainers: [Container] {
        let query = searchText.trimmingCharacters(in: .whitespacesAndNewlines)

        return containers.filter { container in
            switch filter {
            case .all:
                break
            case .running:
                guard container.isRunning else { return false }
            case .stopped:
                guard !container.isRunning else { return false }
            }

            guard !query.isEmpty else { return true }

            return container.displayName.localizedCaseInsensitiveContains(query)
                || container.image.localizedCaseInsensitiveContains(query)
                || container.id.localizedCaseInsensitiveContains(query)
                || container.status.localizedCaseInsensitiveContains(query)
                || (container.composeProject?.localizedCaseInsensitiveContains(query) ?? false)
        }
    }

    var groupedContainers: [ContainerGroup] {
        var composeBuckets: [String: [Container]] = [:]
        var standalone: [Container] = []

        for container in filteredContainers {
            if let project = container.composeProject {
                composeBuckets[project, default: []].append(container)
            } else {
                standalone.append(container)
            }
        }

        let sortedProjects = composeBuckets.keys.sorted { lhs, rhs in
            let comparison = lhs.localizedCaseInsensitiveCompare(rhs)
            if comparison != .orderedSame {
                return comparison == .orderedAscending
            }
            return lhs < rhs
        }

        var groups: [ContainerGroup] = sortedProjects.compactMap { project in
            guard let items = composeBuckets[project], !items.isEmpty else { return nil }
            return ContainerGroup(
                id: "compose:\(project)",
                title: project,
                isComposeProject: true,
                containers: items
            )
        }

        if !standalone.isEmpty {
            groups.append(
                ContainerGroup(
                    id: "standalone",
                    title: "Standalone",
                    isComposeProject: false,
                    containers: standalone
                )
            )
        }

        return groups
    }

    var runningContainers: [Container] {
        containers.filter(\.isRunning)
    }

    var hasActiveActions: Bool {
        !inFlightIDs.isEmpty
    }

    var activeContainerImages: Set<String> {
        Set(
            containers
                .map { $0.image.trimmingCharacters(in: .whitespacesAndNewlines) }
                .filter { !$0.isEmpty }
        )
    }

    func isInFlight(_ id: String) -> Bool {
        inFlightIDs.contains(id)
    }

    func dismissError() {
        lastError = nil
    }

    // MARK: - Configuration & Refresh

    func configure(profileName: String?, engine: (any ContainerEngine)?) {
        let normalizedProfile = profileName?.trimmingCharacters(in: .whitespacesAndNewlines)
        let sameProfile = normalizedProfile == activeProfileName
        let sameEnginePresence = (engine == nil) == (self.engine == nil)
        let sameContext = engine?.contextLabel == self.engine?.contextLabel
        let sameCapabilities = engine?.capabilities == self.engine?.capabilities

        self.engine = engine

        // Preserve live containers, stats history, and inspector state across periodic profile polls
        // when the active running profile and engine context have not changed.
        if sameProfile && sameEnginePresence && sameContext && sameCapabilities {
            return
        }

        activeProfileName = normalizedProfile
        configGeneration += 1
        hasLoadedOnce = false
        stopLogStream()
        containers = []
        statsByID = [:]
        statsHistory = [:]
        selectedIDs = []
        inspectedContainerID = nil
        inspectInfo = nil
        logLines = []
        lastError = nil
        lastPruneNotice = nil
    }

    func refresh(silent: Bool = false) async {
        guard let engine else {
            if !containers.isEmpty { containers = [] }
            if !statsByID.isEmpty { statsByID = [:] }
            if !selectedIDs.isEmpty { selectedIDs = [] }
            return
        }

        let shouldShowLoading = !silent || !hasLoadedOnce
        let generationAtStart = configGeneration
        if shouldShowLoading {
            isLoading = true
        }
        defer {
            // A refresh outdated by a profile switch must not hide the new refresh's spinner.
            if shouldShowLoading, configGeneration == generationAtStart {
                isLoading = false
            }
        }

        do {
            let fetched = try await engine.listContainers()
            // Drop results that arrived after a profile switch.
            guard configGeneration == generationAtStart else { return }
            if containers != fetched {
                containers = fetched
            }
            pruneStaleState(against: fetched)
            hasLoadedOnce = true
        } catch is CancellationError {
            return
        } catch {
            guard configGeneration == generationAtStart else { return }
            hasLoadedOnce = true
            let message = error.localizedDescription
            if lastError != message {
                lastError = message
            }
        }
    }

    func refreshStats() async {
        guard let engine else { return }

        let generationAtStart = configGeneration
        do {
            let snapshots = try await engine.containerStats()
            guard configGeneration == generationAtStart else { return }
            var nextStatsByID: [String: ContainerStats] = [:]

            for snapshot in snapshots {
                let key = resolveContainerKey(for: snapshot)
                nextStatsByID[key] = snapshot

                var history = statsHistory[key] ?? []
                history.append(snapshot)
                if history.count > Self.maxStatsHistorySamples {
                    history.removeFirst(history.count - Self.maxStatsHistorySamples)
                }
                statsHistory[key] = history
            }

            if statsByID != nextStatsByID {
                statsByID = nextStatsByID
            }
        } catch is CancellationError {
            return
        } catch {
            AppLogger.colima.error("Container stats refresh failed: \(error.localizedDescription, privacy: .public)")
        }
    }

    // MARK: - Container Actions

    func start(_ id: String) async {
        await runContainerAction(id) { engine in
            try await engine.startContainer(id)
        }
    }

    func stop(_ id: String) async {
        await runContainerAction(id) { engine in
            try await engine.stopContainer(id)
        }
    }

    func restart(_ id: String) async {
        await runContainerAction(id) { engine in
            try await engine.restartContainer(id)
        }
    }

    func pause(_ id: String) async {
        await runContainerAction(id) { engine in
            try await engine.pauseContainer(id)
        }
    }

    func unpause(_ id: String) async {
        await runContainerAction(id) { engine in
            try await engine.unpauseContainer(id)
        }
    }

    func kill(_ id: String) async {
        await runContainerAction(id) { engine in
            try await engine.killContainer(id)
        }
    }

    func remove(_ id: String, force: Bool) async {
        await runContainerAction(id) { engine in
            try await engine.removeContainer(id, force: force)
            self.cleanupRemovedContainer(id)
        }
    }

    // MARK: - Group & Bulk Actions

    func startGroup(_ group: ContainerGroup) async {
        let targets = group.containers.filter { !$0.isRunning }
        await runBatchAction(for: targets.map(\.id)) { engine, id in
            if let container = targets.first(where: { $0.id == id }), container.isPaused {
                try await engine.unpauseContainer(id)
            } else {
                try await engine.startContainer(id)
            }
        }
    }

    func stopGroup(_ group: ContainerGroup) async {
        let targets = group.containers.filter { $0.isRunning || $0.isPaused }
        await runBatchAction(for: targets.map(\.id)) { engine, id in
            try await engine.stopContainer(id)
        }
    }

    func removeGroup(_ group: ContainerGroup) async {
        let targets = group.containers
        await runBatchAction(for: targets.map(\.id)) { engine, id in
            let container = targets.first(where: { $0.id == id })
            let shouldForce = (container?.isRunning ?? false) || (container?.isPaused ?? false)
            try await engine.removeContainer(id, force: shouldForce)
            self.cleanupRemovedContainer(id)
        }
    }

    func stopSelected() async {
        let targets = containers.filter { selectedIDs.contains($0.id) && ($0.isRunning || $0.isPaused) }
        await runBatchAction(for: targets.map(\.id)) { engine, id in
            try await engine.stopContainer(id)
        }
    }

    func removeSelected() async {
        let idsToRemove = Array(selectedIDs)
        let byID = Dictionary(uniqueKeysWithValues: containers.map { ($0.id, $0) })
        await runBatchAction(for: idsToRemove) { engine, id in
            let container = byID[id]
            let shouldForce = (container?.isRunning ?? false) || (container?.isPaused ?? false)
            try await engine.removeContainer(id, force: shouldForce)
            self.cleanupRemovedContainer(id)
        }
    }

    func pruneContainers() async {
        guard let engine else { return }
        guard !inFlightIDs.contains(Self.pruneInFlightKey) else { return }

        inFlightIDs.insert(Self.pruneInFlightKey)
        defer { inFlightIDs.remove(Self.pruneInFlightKey) }

        do {
            let notice = try await engine.pruneContainers()
            lastPruneNotice = notice.isEmpty ? "Pruned stopped containers." : notice
        } catch is CancellationError {
            return
        } catch {
            lastError = error.localizedDescription
        }

        await refresh()
    }

    // MARK: - Inspector, Logs & Shell

    func selectForInspection(_ id: String?) async {
        stopLogStream()
        logLines = []
        inspectInfo = nil
        inspectedContainerID = id

        guard let id else { return }
        await loadInspect(for: id)
    }

    func loadInspect(for id: String) async {
        guard let engine else { return }

        do {
            let info = try await engine.inspectContainer(id)
            if inspectedContainerID == nil || inspectedContainerID == id {
                inspectInfo = info
            }
        } catch is CancellationError {
            return
        } catch {
            lastError = error.localizedDescription
        }
    }

    func startLogStream(for id: String) {
        stopLogStream()
        guard let engine else { return }

        let streamID = UUID()
        activeLogStreamID = streamID
        isStreamingLogs = true

        logStreamTask = Task { [weak self] in
            defer {
                if let self, self.activeLogStreamID == streamID {
                    self.isStreamingLogs = false
                    self.logStreamTask = nil
                    self.activeLogStreamID = nil
                }
            }

            do {
                for try await line in engine.streamLogs(containerID: id, tail: 500, timestamps: true) {
                    if Task.isCancelled { break }
                    guard let self, self.activeLogStreamID == streamID else { break }
                    self.logLines.append(line)
                    if self.logLines.count > Self.maxLogLines {
                        self.logLines.removeFirst(self.logLines.count - Self.maxLogLines)
                    }
                }
            } catch is CancellationError {
                return
            } catch {
                if !Task.isCancelled, let self, self.activeLogStreamID == streamID {
                    self.lastError = error.localizedDescription
                }
            }
        }
    }

    func stopLogStream() {
        logStreamTask?.cancel()
        logStreamTask = nil
        activeLogStreamID = nil
        isStreamingLogs = false
    }

    func clearLogs() {
        logLines = []
    }

    func openShell(for id: String) {
        guard let engine else { return }
        let script = engine.execShellAppleScript(containerID: id)
        do {
            try appleScriptRunner(script)
        } catch {
            lastError = error.localizedDescription
        }
    }

    // MARK: - Polling

    func startPolling() {
        guard pollingTask == nil else { return }

        pollingTask = Task { [weak self] in
            while !Task.isCancelled {
                guard let self else { break }
                await self.refresh(silent: self.hasLoadedOnce)
                await self.refreshStats()
                do {
                    try await Task.sleep(for: self.pollingInterval)
                } catch {
                    break
                }
            }
        }
    }

    func stopPolling() {
        pollingTask?.cancel()
        pollingTask = nil
    }

    // MARK: - Private Helpers

    private func runContainerAction(
        _ id: String,
        operation: (any ContainerEngine) async throws -> Void
    ) async {
        guard let engine, !inFlightIDs.contains(id) else { return }
        inFlightIDs.insert(id)
        defer { inFlightIDs.remove(id) }

        do {
            try await operation(engine)
        } catch is CancellationError {
            return
        } catch {
            lastError = error.localizedDescription
        }

        await refresh()
    }

    private func runBatchAction(
        for ids: [String],
        operation: @MainActor (any ContainerEngine, String) async throws -> Void
    ) async {
        guard let engine else { return }
        let eligible = ids.filter { !inFlightIDs.contains($0) }
        guard !eligible.isEmpty else { return }

        for id in eligible {
            inFlightIDs.insert(id)
        }
        defer {
            for id in eligible {
                inFlightIDs.remove(id)
            }
        }

        var errors: [String] = []
        for id in eligible {
            do {
                try await operation(engine, id)
            } catch is CancellationError {
                continue
            } catch {
                errors.append(error.localizedDescription)
            }
        }

        if !errors.isEmpty {
            lastError = errors.joined(separator: "\n")
        }

        await refresh()
    }

    private func resolveContainerKey(for snapshot: ContainerStats) -> String {
        if let exact = containers.first(where: { $0.id == snapshot.containerID }) {
            return exact.id
        }
        if let prefixMatch = containers.first(where: {
            $0.id.hasPrefix(snapshot.containerID) || snapshot.containerID.hasPrefix($0.id)
        }) {
            return prefixMatch.id
        }
        if !snapshot.name.isEmpty,
           let nameMatch = containers.first(where: { $0.displayName == snapshot.name }) {
            return nameMatch.id
        }
        return snapshot.containerID
    }

    private func pruneStaleState(against latest: [Container]) {
        let validIDs = Set(latest.map(\.id))
        selectedIDs = selectedIDs.intersection(validIDs)
        // Containers removed outside the app would otherwise keep their stats forever.
        if statsHistory.keys.contains(where: { !validIDs.contains($0) }) {
            statsHistory = statsHistory.filter { validIDs.contains($0.key) }
        }
        if statsByID.keys.contains(where: { !validIDs.contains($0) }) {
            statsByID = statsByID.filter { validIDs.contains($0.key) }
        }

        if let inspected = inspectedContainerID, !validIDs.contains(inspected) {
            stopLogStream()
            inspectedContainerID = nil
            inspectInfo = nil
            logLines = []
        }
    }

    private func cleanupRemovedContainer(_ id: String) {
        selectedIDs.remove(id)
        statsByID.removeValue(forKey: id)
        statsHistory.removeValue(forKey: id)
        if inspectedContainerID == id {
            stopLogStream()
            inspectedContainerID = nil
            inspectInfo = nil
            logLines = []
        }
    }
}
