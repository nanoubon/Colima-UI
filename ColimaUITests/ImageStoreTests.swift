import Foundation
import Testing
@testable import ColimaUI

private actor StubImageEngine: ContainerEngine {
    nonisolated let capabilities: ContainerEngineCapabilities
    nonisolated let contextLabel: String

    var imagesToReturn: [DockerImage] = []
    var diskUsageToReturn: [SystemDiskUsage] = []
    var volumesToReturn: [DockerVolume] = []
    private(set) var removeVolumeCalls: [String] = []
    var inspectInfoToReturn: ImageInspectInfo?
    var historyLayersToReturn: [ImageHistoryLayer] = []
    var pullLinesToStream: [String] = []
    var pullLineDelay: Duration?
    var listError: Error?
    var actionError: Error?
    var removeDelay: Duration?
    var pruneNoticeToReturn: String = "Total reclaimed space: 42MB"

    private(set) var listCallCount = 0
    private(set) var pullCalls: [String] = []
    private(set) var removeCalls: [(id: String, force: Bool)] = []
    private(set) var tagCalls: [(source: String, target: String)] = []
    private(set) var pruneAllUnusedCalls: [Bool] = []
    private(set) var runConfigs: [RunContainerConfig] = []

    init(
        capabilities: ContainerEngineCapabilities = .docker,
        contextLabel: String = "colima"
    ) {
        self.capabilities = capabilities
        self.contextLabel = contextLabel
    }

    func setImages(_ images: [DockerImage]) {
        imagesToReturn = images
    }

    func setVolumes(_ volumes: [DockerVolume]) {
        volumesToReturn = volumes
    }

    func setDiskUsage(_ usage: [SystemDiskUsage]) {
        diskUsageToReturn = usage
    }

    func setInspectInfo(_ info: ImageInspectInfo?) {
        inspectInfoToReturn = info
    }

    func setHistoryLayers(_ layers: [ImageHistoryLayer]) {
        historyLayersToReturn = layers
    }

    func setPullStream(lines: [String], delay: Duration? = nil) {
        pullLinesToStream = lines
        pullLineDelay = delay
    }

    func setListError(_ error: Error?) {
        listError = error
    }

    func setActionError(_ error: Error?) {
        actionError = error
    }

    func setRemoveDelay(_ delay: Duration?) {
        removeDelay = delay
    }

    func listContainers() async throws -> [Container] { [] }
    func startContainer(_ id: String) async throws {}
    func stopContainer(_ id: String) async throws {}
    func restartContainer(_ id: String) async throws {}
    func pauseContainer(_ id: String) async throws {}
    func unpauseContainer(_ id: String) async throws {}
    func killContainer(_ id: String) async throws {}
    func removeContainer(_ id: String, force: Bool) async throws {}

    nonisolated func streamLogs(
        containerID: String,
        tail: Int,
        timestamps: Bool
    ) -> AsyncThrowingStream<String, Error> {
        AsyncThrowingStream { $0.finish() }
    }

    func containerStats() async throws -> [ContainerStats] { [] }

    func inspectContainer(_ id: String) async throws -> ContainerInspectInfo {
        ContainerInspectInfo(
            id: id,
            name: id,
            image: "",
            created: "",
            env: [],
            mounts: [],
            ports: [],
            networks: [],
            labels: [:]
        )
    }

    func pruneContainers() async throws -> String { "" }
    nonisolated func execShellAppleScript(containerID: String) -> String { "" }

    func listImages() async throws -> [DockerImage] {
        listCallCount += 1
        if let listError { throw listError }
        return imagesToReturn
    }

    nonisolated func pullImage(_ reference: String) -> AsyncThrowingStream<String, Error> {
        AsyncThrowingStream { continuation in
            let task = Task {
                let (lines, delay) = await self.recordPullAndConfig(reference: reference)
                for line in lines {
                    if Task.isCancelled {
                        continuation.finish(throwing: CancellationError())
                        return
                    }
                    continuation.yield(line)
                    if let delay {
                        try? await Task.sleep(for: delay)
                    }
                }
                if Task.isCancelled {
                    continuation.finish(throwing: CancellationError())
                } else {
                    continuation.finish()
                }
            }
            continuation.onTermination = { _ in
                task.cancel()
            }
        }
    }

    private func recordPullAndConfig(reference: String) -> ([String], Duration?) {
        pullCalls.append(reference)
        return (pullLinesToStream, pullLineDelay)
    }

    func removeImage(_ id: String, force: Bool) async throws {
        removeCalls.append((id, force))
        if let removeDelay {
            try await Task.sleep(for: removeDelay)
        }
        if let actionError { throw actionError }
    }

    func tagImage(source: String, target: String) async throws {
        tagCalls.append((source, target))
        if let actionError { throw actionError }
    }

    func inspectImage(_ id: String) async throws -> ImageInspectInfo {
        if let actionError { throw actionError }
        return inspectInfoToReturn ?? ImageInspectInfo(
            id: id,
            architecture: "arm64",
            os: "linux",
            created: "2026-12-11T10:00:00Z",
            env: ["PATH=/usr/local/sbin:/usr/local/bin"],
            entrypoint: ["/docker-entrypoint.sh"],
            cmd: ["nginx", "-g", "daemon off;"],
            exposedPorts: ["80/tcp"]
        )
    }

    func imageHistory(_ id: String) async throws -> [ImageHistoryLayer] {
        if let actionError { throw actionError }
        return historyLayersToReturn
    }

    func pruneImages(allUnused: Bool) async throws -> String {
        pruneAllUnusedCalls.append(allUnused)
        if let actionError { throw actionError }
        return pruneNoticeToReturn
    }

    func systemDiskUsage() async throws -> [SystemDiskUsage] {
        diskUsageToReturn
    }

    func listVolumes() async throws -> [DockerVolume] { volumesToReturn }

    func removeVolume(_ name: String) async throws {
        removeVolumeCalls.append(name)
        if let actionError { throw actionError }
        volumesToReturn.removeAll { $0.name == name }
    }

    func pruneVolumes() async throws -> String { pruneNoticeToReturn }

    func runContainer(_ config: RunContainerConfig) async throws -> String {
        runConfigs.append(config)
        if let actionError { throw actionError }
        return "new-container-id"
    }
}

@Suite("ImageStore")
@MainActor
struct ImageStoreTests {
    @Test("Marks inUse images across exact tags, implicit :latest, and image IDs")
    func inUseMarkingAndFiltering() async {
        let engine = StubImageEngine()
        await engine.setImages([
            DockerImage(id: "sha256:aaa111222333", repository: "nginx", tag: "latest", size: "42MB", createdSince: "2 days ago"),
            DockerImage(id: "sha256:bbb111222333", repository: "postgres", tag: "16-alpine", size: "238MB", createdSince: "3 weeks ago"),
            DockerImage(id: "sha256:ccc111222333", repository: "redis", tag: "7-alpine", size: "35MB", createdSince: "1 week ago"),
            DockerImage(id: "sha256:ddd111222333", repository: "<none>", tag: "<none>", size: "12MB", createdSince: "5 days ago"),
        ])
        await engine.setDiskUsage([
            SystemDiskUsage(type: "Images", totalCount: "4", active: "2", size: "327MB", reclaimable: "47MB (14%)"),
            SystemDiskUsage(type: "Containers", totalCount: "2", active: "2", size: "20MB", reclaimable: "0B"),
        ])

        let store = ImageStore()
        store.configure(profileName: "default", engine: engine)
        await store.refresh(activeContainerImages: ["nginx", "postgres:16-alpine"])

        #expect(store.images.first(where: { $0.repository == "nginx" })?.inUse == true)
        #expect(store.images.first(where: { $0.repository == "postgres" })?.inUse == true)
        #expect(store.images.first(where: { $0.repository == "redis" })?.inUse == false)
        #expect(store.images.first(where: { $0.isDangling })?.inUse == false)
        #expect(store.totalDiskSummary.contains("Images: 327MB (47MB (14%) reclaimable)"))

        // Dynamic syncInUse updates flags without re-querying engine.
        store.syncInUse(activeContainerImages: ["bbb111222333"])
        #expect(store.images.first(where: { $0.repository == "nginx" })?.inUse == false)
        #expect(store.images.first(where: { $0.repository == "postgres" })?.inUse == true)

        store.searchText = "redis"
        #expect(store.filteredImages.map(\.repository) == ["redis"])
    }

    @Test("Streams pull progress and refreshes images on completion")
    func pullProgressAndCompletion() async {
        let engine = StubImageEngine()
        await engine.setPullStream(
            lines: [
                "latest: Pulling from library/nginx",
                "a1b2c3d4e5f6: Downloading [==>   ] 10MB/20MB",
                "a1b2c3d4e5f6: Pull complete",
                "Status: Downloaded newer image for nginx:latest",
            ],
            delay: .milliseconds(15)
        )
        await engine.setImages([
            DockerImage(id: "sha256:111222333444", repository: "nginx", tag: "latest", size: "42MB", createdSince: "1 second ago"),
        ])

        let store = ImageStore()
        store.configure(profileName: "default", engine: engine)
        store.pullReference = "nginx:latest"
        store.startPull()

        #expect(store.isPulling)
        #expect(store.hasActiveActions)

        try? await Task.sleep(for: .milliseconds(150))

        #expect(!store.isPulling)
        #expect(!store.hasActiveActions)
        #expect(store.pullProgress?.overallFraction == 1.0)
        #expect(store.pullProgress?.lastLine == "Status: Downloaded newer image for nginx:latest")
        #expect(store.images.count == 1)
        #expect(await engine.pullCalls == ["nginx:latest"])
    }

    @Test("Cancelling an active pull clears progress and does not add incomplete image")
    func pullCancellation() async {
        let engine = StubImageEngine()
        await engine.setPullStream(
            lines: [
                "a1b2c3d4e5f6: Downloading [==>   ] 5MB/50MB",
                "a1b2c3d4e5f6: Downloading [====> ] 15MB/50MB",
                "a1b2c3d4e5f6: Pull complete",
            ],
            delay: .milliseconds(80)
        )

        let store = ImageStore()
        store.configure(profileName: "default", engine: engine)
        store.startPull(reference: "ubuntu:24.04")

        try? await Task.sleep(for: .milliseconds(30))
        #expect(store.isPulling)

        store.cancelPull()
        #expect(!store.isPulling)
        #expect(store.pullProgress == nil)

        try? await Task.sleep(for: .milliseconds(120))
        #expect(await engine.listCallCount == 0)
        #expect(store.images.isEmpty)
        #expect(store.lastError == nil)
    }

    @Test("Lists volumes on refresh and drops a removed volume")
    func volumeListAndRemove() async {
        let engine = StubImageEngine()
        await engine.setVolumes([
            DockerVolume(name: "pgdata", driver: "local"),
            DockerVolume(name: "cache", driver: "local"),
        ])

        let store = ImageStore()
        store.configure(profileName: "default", engine: engine)
        await store.refresh()
        #expect(store.volumes.map(\.name) == ["pgdata", "cache"])

        await store.removeVolume("pgdata")
        #expect(await engine.removeVolumeCalls == ["pgdata"])
        #expect(store.volumes.map(\.name) == ["cache"])
        #expect(!store.isInFlight(ImageStore.volumeInFlightKey("pgdata")))
    }

    @Test("Enforces in-flight lock on image removal and validates tag references")
    func inFlightLockAndTagValidation() async {
        let engine = StubImageEngine()
        await engine.setImages([
            DockerImage(id: "sha256:aaa111", repository: "nginx", tag: "latest", size: "42MB", createdSince: "1 day ago"),
        ])
        await engine.setRemoveDelay(.milliseconds(150))

        let store = ImageStore()
        store.configure(profileName: "default", engine: engine)
        await store.refresh()

        async let firstRemove: Void = store.remove("sha256:aaa111", force: false)
        try? await Task.sleep(for: .milliseconds(30))
        #expect(store.isInFlight("sha256:aaa111"))

        await store.remove("sha256:aaa111", force: false)
        await firstRemove

        #expect(!store.isInFlight("sha256:aaa111"))
        #expect(await engine.removeCalls.count == 1)

        // Invalid tag is rejected client-side without invoking engine.
        await store.tag(source: "nginx:latest", target: "invalid tag with spaces")
        #expect(store.lastError != nil)
        #expect(await engine.tagCalls.isEmpty)
        store.dismissError()

        await store.tag(source: "nginx:latest", target: "myrepo/nginx:v1")
        #expect(store.lastError == nil)
        let tags = await engine.tagCalls
        #expect(tags.count == 1)
        #expect(tags[0].target == "myrepo/nginx:v1")
    }

    @Test("Loads inspect & history, prunes images, runs container, and hides DF on Nerdctl")
    func inspectHistoryPruneRunAndErrors() async {
        let engine = StubImageEngine(capabilities: .nerdctl)
        await engine.setHistoryLayers([
            ImageHistoryLayer(id: "sha256:layer1", createdBy: "CMD [\"nginx\"]", createdSince: "2 weeks ago", size: "0B"),
        ])

        let store = ImageStore()
        store.configure(profileName: "containerd-profile", engine: engine)
        await store.refresh()
        #expect(store.totalDiskSummary.isEmpty)

        await store.loadInspectAndHistory(for: "sha256:img1")
        #expect(store.inspectedImageID == "sha256:img1")
        #expect(store.inspectInfo?.architecture == "arm64")
        #expect(store.historyLayers.count == 1)

        await store.pruneDangling()
        await store.pruneUnused()
        #expect(await engine.pruneAllUnusedCalls == [false, true])
        #expect(store.lastPruneNotice == "Total reclaimed space: 42MB")

        let invalidRun = RunContainerConfig(image: "")
        let invalidResult = await store.runContainer(invalidRun)
        #expect(!invalidResult)
        #expect(store.lastError != nil)
        store.dismissError()

        let validRun = RunContainerConfig(image: "nginx:latest", name: "web")
        let validResult = await store.runContainer(validRun)
        #expect(validResult)
        #expect(await engine.runConfigs.count == 1)

        // Error during refresh populates lastError cleanly.
        await engine.setListError(CommandError.failed(command: "colima nerdctl images", exitCode: 1, stderr: "socket closed"))
        await store.refresh()
        #expect(store.lastError?.contains("socket closed") == true)
    }
}
