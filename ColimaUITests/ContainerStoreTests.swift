import Foundation
import Testing
@testable import ColimaUI

private actor StubContainerEngine: ContainerEngine {
    nonisolated let capabilities: ContainerEngineCapabilities
    nonisolated let contextLabel: String

    var containersToReturn: [Container] = []
    var statsBatches: [[ContainerStats]] = []
    var inspectInfoToReturn: ContainerInspectInfo?
    var listError: Error?
    var actionError: Error?
    var pruneNoticeToReturn: String = "Total reclaimed space: 12.4MB"
    var stopDelay: Duration?
    var logLinesToStream: [String] = []
    var streamDelay: Duration?
    var listViaSleepingProcess = false
    var listDelay: Duration?

    private(set) var listCallCount = 0
    private(set) var statsCallCount = 0
    private(set) var startCalls: [String] = []
    private(set) var stopCalls: [String] = []
    private(set) var restartCalls: [String] = []
    private(set) var pauseCalls: [String] = []
    private(set) var unpauseCalls: [String] = []
    private(set) var killCalls: [String] = []
    private(set) var removeCalls: [(id: String, force: Bool)] = []
    private(set) var pruneCallCount = 0

    init(
        capabilities: ContainerEngineCapabilities = .docker,
        contextLabel: String = "colima"
    ) {
        self.capabilities = capabilities
        self.contextLabel = contextLabel
    }

    func setContainers(_ containers: [Container]) {
        containersToReturn = containers
    }

    func enqueueStatsBatch(_ batch: [ContainerStats]) {
        statsBatches.append(batch)
    }

    func setInspectInfo(_ info: ContainerInspectInfo?) {
        inspectInfoToReturn = info
    }

    func setListError(_ error: Error?) {
        listError = error
    }

    func setActionError(_ error: Error?) {
        actionError = error
    }

    func setListViaSleepingProcess(_ enabled: Bool) {
        listViaSleepingProcess = enabled
    }

    func setListDelay(_ delay: Duration?) {
        listDelay = delay
    }

    func setStopDelay(_ delay: Duration?) {
        stopDelay = delay
    }

    func setLogLines(_ lines: [String], delay: Duration? = nil) {
        logLinesToStream = lines
        streamDelay = delay
    }

    func listContainers() async throws -> [Container] {
        listCallCount += 1
        if listViaSleepingProcess {
            _ = try await ProcessRunner().run(URL(fileURLWithPath: "/bin/sleep"), arguments: ["10"])
        }
        if let listDelay {
            try await Task.sleep(for: listDelay)
        }
        if let listError { throw listError }
        return containersToReturn
    }

    func startContainer(_ id: String) async throws {
        startCalls.append(id)
        if let actionError { throw actionError }
    }

    func stopContainer(_ id: String) async throws {
        stopCalls.append(id)
        if let stopDelay {
            try await Task.sleep(for: stopDelay)
        }
        if let actionError { throw actionError }
    }

    func restartContainer(_ id: String) async throws {
        restartCalls.append(id)
        if let actionError { throw actionError }
    }

    func pauseContainer(_ id: String) async throws {
        pauseCalls.append(id)
        if let actionError { throw actionError }
    }

    func unpauseContainer(_ id: String) async throws {
        unpauseCalls.append(id)
        if let actionError { throw actionError }
    }

    func killContainer(_ id: String) async throws {
        killCalls.append(id)
        if let actionError { throw actionError }
    }

    func removeContainer(_ id: String, force: Bool) async throws {
        removeCalls.append((id, force))
        if let actionError { throw actionError }
    }

    nonisolated func streamLogs(
        containerID: String,
        tail: Int,
        timestamps: Bool
    ) -> AsyncThrowingStream<String, Error> {
        AsyncThrowingStream { continuation in
            let task = Task {
                let (lines, delay) = await self.currentLogStreamConfig()
                for line in lines {
                    if Task.isCancelled { break }
                    continuation.yield(line)
                    if let delay {
                        try? await Task.sleep(for: delay)
                    }
                }
                continuation.finish()
            }
            continuation.onTermination = { _ in
                task.cancel()
            }
        }
    }

    private func currentLogStreamConfig() -> ([String], Duration?) {
        (logLinesToStream, streamDelay)
    }

    func containerStats() async throws -> [ContainerStats] {
        statsCallCount += 1
        if !statsBatches.isEmpty {
            return statsBatches.removeFirst()
        }
        return []
    }

    func inspectContainer(_ id: String) async throws -> ContainerInspectInfo {
        if let actionError { throw actionError }
        return inspectInfoToReturn ?? ContainerInspectInfo(
            id: id,
            name: "container-\(id)",
            image: "nginx:latest",
            created: "2026-12-11T10:00:00Z",
            env: [ContainerEnvVar(key: "API_KEY", value: "secret")],
            mounts: [],
            ports: ["8080:80/tcp"],
            networks: [],
            labels: [:]
        )
    }

    func pruneContainers() async throws -> String {
        pruneCallCount += 1
        if let actionError { throw actionError }
        return pruneNoticeToReturn
    }

    nonisolated func execShellAppleScript(containerID: String) -> String {
        "tell application \"Terminal\" to do script \"docker exec -it \(containerID) sh\""
    }

    func listImages() async throws -> [DockerImage] { [] }

    nonisolated func pullImage(_ reference: String) -> AsyncThrowingStream<String, Error> {
        AsyncThrowingStream { $0.finish() }
    }

    func removeImage(_ id: String, force: Bool) async throws {}
    func tagImage(source: String, target: String) async throws {}

    func inspectImage(_ id: String) async throws -> ImageInspectInfo {
        ImageInspectInfo(
            id: id,
            architecture: "arm64",
            os: "linux",
            created: "",
            env: [],
            entrypoint: [],
            cmd: [],
            exposedPorts: []
        )
    }

    func imageHistory(_ id: String) async throws -> [ImageHistoryLayer] { [] }
    func pruneImages(allUnused: Bool) async throws -> String { "" }
    func systemDiskUsage() async throws -> [SystemDiskUsage] { [] }
    func listVolumes() async throws -> [DockerVolume] { [] }
    func removeVolume(_ name: String) async throws {}
    func pruneVolumes() async throws -> String { "" }
    func runContainer(_ config: RunContainerConfig) async throws -> String { "" }
}

@Suite("ContainerStore")
@MainActor
struct ContainerStoreTests {
    @Test("Groups Compose projects alphabetically and places Standalone last")
    func composeGroupingAndFiltering() async {
        let engine = StubContainerEngine()
        await engine.setContainers([
            Container(id: "c1", names: "orphan", image: "alpine:3.19", state: .exited, labels: [:]),
            Container(id: "c2", names: "zeta-api", image: "node:20", state: .running, labels: ["com.docker.compose.project": "zeta"]),
            Container(id: "c3", names: "alpha-web", image: "nginx:alpine", state: .running, labels: ["com.docker.compose.project": "alpha"]),
            Container(id: "c4", names: "alpha-db", image: "postgres:16", state: .paused, labels: ["com.docker.compose.project": "alpha"]),
        ])

        let store = ContainerStore()
        store.configure(profileName: "default", engine: engine)
        await store.refresh()

        let groups = store.groupedContainers
        #expect(groups.map(\.title) == ["alpha", "zeta", "Standalone"])
        #expect(groups.map(\.isComposeProject) == [true, true, false])
        #expect(groups[0].containers.map(\.id) == ["c3", "c4"])
        #expect(store.runningContainers.map(\.id) == ["c2", "c3"])
        #expect(store.activeContainerImages == Set(["alpine:3.19", "node:20", "nginx:alpine", "postgres:16"]))

        store.filter = .running
        #expect(store.groupedContainers.map(\.title) == ["alpha", "zeta"])
        #expect(store.filteredContainers.map(\.id) == ["c2", "c3"])

        store.filter = .stopped
        #expect(store.filteredContainers.map(\.id) == ["c1", "c4"])

        store.filter = .all
        store.searchText = "postgres"
        #expect(store.filteredContainers.map(\.id) == ["c4"])
    }

    @Test("Caps stats history at 60 samples per container and keeps latest snapshots")
    func statsHistoryCapping() async {
        let engine = StubContainerEngine()
        await engine.setContainers([
            Container(id: "c1", names: "web", image: "nginx", state: .running),
        ])

        for sampleIndex in 1...65 {
            await engine.enqueueStatsBatch([
                ContainerStats(
                    containerID: "c1",
                    name: "web",
                    cpuPercent: Double(sampleIndex),
                    memUsageBytes: Int64(sampleIndex * 1024),
                    memLimitBytes: 1_048_576,
                    memUsageRaw: "\(sampleIndex)KiB / 1MiB",
                    memPercent: Double(sampleIndex) / 10.0,
                    netIO: "0B / 0B",
                    blockIO: "0B / 0B",
                    pids: "1"
                ),
            ])
        }

        let store = ContainerStore()
        store.configure(profileName: "default", engine: engine)
        await store.refresh()

        for _ in 1...65 {
            await store.refreshStats()
        }

        let history = store.statsHistory["c1"] ?? []
        #expect(history.count == 60)
        #expect(history.first?.cpuPercent == 6.0)
        #expect(history.last?.cpuPercent == 65.0)
        #expect(store.statsByID["c1"]?.cpuPercent == 65.0)
    }

    @Test("In-flight lock prevents concurrent duplicate actions on the same container")
    func inFlightLockBlocksDuplicateAction() async {
        let engine = StubContainerEngine()
        await engine.setContainers([
            Container(id: "c1", names: "web", image: "nginx", state: .running),
        ])
        await engine.setStopDelay(.milliseconds(150))

        let store = ContainerStore()
        store.configure(profileName: "default", engine: engine)
        await store.refresh()

        async let firstStop: Void = store.stop("c1")
        try? await Task.sleep(for: .milliseconds(30))
        #expect(store.isInFlight("c1"))
        #expect(store.hasActiveActions)

        await store.stop("c1")
        await firstStop

        #expect(!store.isInFlight("c1"))
        #expect(!store.hasActiveActions)
        #expect(await engine.stopCalls == ["c1"])
    }

    @Test("Handles group actions, bulk selection actions, and prune notices")
    func groupBulkAndPruneActions() async {
        let engine = StubContainerEngine()
        let c1 = Container(id: "c1", names: "web", image: "nginx", state: .running, labels: ["com.docker.compose.project": "app"])
        let c2 = Container(id: "c2", names: "worker", image: "busybox", state: .exited, labels: ["com.docker.compose.project": "app"])
        await engine.setContainers([c1, c2])

        let store = ContainerStore()
        store.configure(profileName: "default", engine: engine)
        await store.refresh()

        let appGroup = store.groupedContainers[0]
        await store.startGroup(appGroup)
        #expect(await engine.startCalls == ["c2"])

        await store.stopGroup(appGroup)
        #expect(await engine.stopCalls == ["c1"])

        store.selectedIDs = ["c1", "c2"]
        await store.removeSelected()
        #expect(store.selectedIDs.isEmpty)
        let removes = await engine.removeCalls
        #expect(removes.count == 2)
        #expect(removes.contains(where: { $0.id == "c1" && $0.force == true }))
        #expect(removes.contains(where: { $0.id == "c2" && $0.force == false }))

        await store.pruneContainers()
        #expect(await engine.pruneCallCount == 1)
        #expect(store.lastPruneNotice == "Total reclaimed space: 12.4MB")
    }

    @Test("Loads inspection, streams/clears logs, and executes shell AppleScript")
    func inspectionLogsAndShell() async {
        let engine = StubContainerEngine()
        await engine.setContainers([
            Container(id: "c1", names: "web", image: "nginx", state: .running),
        ])
        await engine.setLogLines(["2026-12-11T10:00:00Z line 1", "2026-12-11T10:00:01Z line 2"])

        var executedScripts: [String] = []
        let store = ContainerStore(appleScriptRunner: { script in
            executedScripts.append(script)
        })
        store.configure(profileName: "default", engine: engine)
        await store.refresh()

        await store.selectForInspection("c1")
        #expect(store.inspectedContainerID == "c1")
        #expect(store.inspectInfo?.id == "c1")

        store.startLogStream(for: "c1")
        try? await Task.sleep(for: .milliseconds(50))
        #expect(store.logLines == ["2026-12-11T10:00:00Z line 1", "2026-12-11T10:00:01Z line 2"])
        store.stopLogStream()
        #expect(!store.isStreamingLogs)
        store.clearLogs()
        #expect(store.logLines.isEmpty)

        store.openShell(for: "c1")
        #expect(executedScripts.count == 1)
        #expect(executedScripts[0].contains("c1"))
    }

    @Test("Captures engine errors into lastError, releases lock, and preserves state on identical configure")
    func errorHandlingAndConfigureStability() async {
        let engine = StubContainerEngine(contextLabel: "colima")
        await engine.setContainers([
            Container(id: "c1", names: "web", image: "nginx", state: .running),
        ])

        let store = ContainerStore(pollingInterval: .milliseconds(40))
        store.configure(profileName: "default", engine: engine)
        await store.refresh()
        #expect(store.containers.count == 1)

        // Re-configuring with the same running profile and context keeps current containers.
        let sameEngine = StubContainerEngine(contextLabel: "colima")
        store.configure(profileName: "default", engine: sameEngine)
        #expect(store.containers.count == 1)

        await sameEngine.setActionError(CommandError.failed(command: "docker stop c1", exitCode: 1, stderr: "permission denied"))
        await store.stop("c1")
        #expect(store.lastError?.contains("permission denied") == true)
        #expect(!store.isInFlight("c1"))

        store.dismissError()
        #expect(store.lastError == nil)

        // Switching to stopped (nil engine) resets state.
        store.configure(profileName: "default", engine: nil)
        #expect(store.containers.isEmpty)

        // Polling ticks and stops cleanly.
        store.configure(profileName: "default", engine: engine)
        let beforeCount = await engine.listCallCount
        store.startPolling()
        try? await Task.sleep(for: .milliseconds(100))
        store.stopPolling()
        let afterCount = await engine.listCallCount
        #expect(afterCount > beforeCount)
    }

    @Test("Cancelling a refresh mid-command does not surface an error banner")
    func cancelledRefreshDoesNotSetLastError() async {
        let engine = StubContainerEngine()
        await engine.setListViaSleepingProcess(true)

        let store = ContainerStore()
        store.configure(profileName: "default", engine: engine)
        let task = Task { await store.refresh() }
        try? await Task.sleep(for: .milliseconds(150))
        task.cancel()
        await task.value

        #expect(await engine.listCallCount == 1)
        #expect(store.lastError == nil)
    }

    @Test("A refresh outdated by a profile switch is dropped and keeps the new spinner")
    func staleRefreshAfterProfileSwitchIsDropped() async {
        let slowOld = StubContainerEngine(contextLabel: "colima-a")
        await slowOld.setContainers([Container(id: "from-a", names: "a", state: .running)])
        await slowOld.setListDelay(.milliseconds(300))
        let slowNew = StubContainerEngine(contextLabel: "colima-b")
        await slowNew.setListDelay(.milliseconds(600))

        let store = ContainerStore()
        store.configure(profileName: "a", engine: slowOld)
        let oldRefresh = Task { await store.refresh() }
        try? await Task.sleep(for: .milliseconds(50))

        store.configure(profileName: "b", engine: slowNew)
        let newRefresh = Task { await store.refresh() }
        await oldRefresh.value

        #expect(store.containers.isEmpty)
        #expect(store.isLoading)
        await newRefresh.value
        #expect(!store.isLoading)
    }
}
