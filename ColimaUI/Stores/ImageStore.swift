import Foundation
import Observation

/// Holds container image inventory, pull progress, inspection/history metadata, disk usage, and locks.
@Observable
@MainActor
final class ImageStore {
    private static let pruneInFlightKey = "__prune_images__"
    private static let pruneVolumesInFlightKey = "__prune_volumes__"
    private static let runInFlightPrefix = "__run_image__"

    private(set) var images: [DockerImage] = []
    private(set) var diskUsage: [SystemDiskUsage] = []
    private(set) var volumes: [DockerVolume] = []
    private(set) var inFlightIDs: Set<String> = []
    var searchText: String = ""
    var pullReference: String = ""
    private(set) var pullProgress: PullProgress?
    private(set) var isPulling: Bool = false
    private(set) var inspectedImageID: String?
    private(set) var inspectInfo: ImageInspectInfo?
    private(set) var historyLayers: [ImageHistoryLayer] = []
    private(set) var isLoading: Bool = false
    private(set) var hasLoadedOnce: Bool = false
    private(set) var lastError: String?
    private(set) var lastPruneNotice: String?
    private(set) var capabilities: ContainerEngineCapabilities = .docker
    private(set) var activeProfileName: String?
    /// Bumped on every reset in `configure`, so a refresh started before a profile or engine switch drops its result.
    private var configGeneration = 0

    private var engine: (any ContainerEngine)?
    private var pullTask: Task<Void, Never>?
    private var activePullID: UUID?
    private var pollingTask: Task<Void, Never>?
    private var activeImagesProvider: (@MainActor () -> Set<String>)?
    private var lastSyncedActiveImages: Set<String> = []
    private let pollingInterval: Duration

    init(pollingInterval: Duration = .seconds(3)) {
        self.pollingInterval = pollingInterval
    }

    // MARK: - Computed

    var filteredImages: [DockerImage] {
        let query = searchText.trimmingCharacters(in: .whitespacesAndNewlines)
        guard !query.isEmpty else { return images }

        return images.filter { image in
            image.repository.localizedCaseInsensitiveContains(query)
                || image.tag.localizedCaseInsensitiveContains(query)
                || image.shortID.localizedCaseInsensitiveContains(query)
                || image.id.localizedCaseInsensitiveContains(query)
                || image.displayReference.localizedCaseInsensitiveContains(query)
        }
    }

    var hasActiveActions: Bool {
        !inFlightIDs.isEmpty || isPulling
    }

    var totalDiskSummary: String {
        guard capabilities.supportsSystemDF, !diskUsage.isEmpty else {
            return ""
        }

        let totalBytes = diskUsage.reduce(Int64(0)) { partial, row in
            partial + (ByteSizeParser.parseBytes(row.size) ?? 0)
        }

        let formatter = ByteCountFormatter()
        formatter.countStyle = .file
        let formattedTotal = totalBytes > 0 ? formatter.string(fromByteCount: totalBytes) : nil

        if let imagesRow = diskUsage.first(where: { $0.type.caseInsensitiveCompare("Images") == .orderedSame }) {
            let imagesPart: String
            if imagesRow.reclaimable.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty {
                imagesPart = "Images: \(imagesRow.size)"
            } else {
                imagesPart = "Images: \(imagesRow.size) (\(imagesRow.reclaimable) reclaimable)"
            }
            if let formattedTotal {
                return "Total: \(formattedTotal) · \(imagesPart)"
            }
            return imagesPart
        }

        if let formattedTotal {
            return "Total: \(formattedTotal)"
        }

        return diskUsage
            .map { "\($0.type): \($0.size)" }
            .joined(separator: " · ")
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
        self.capabilities = engine?.capabilities ?? .docker

        if sameProfile && sameEnginePresence && sameContext && sameCapabilities {
            return
        }

        activeProfileName = normalizedProfile
        configGeneration += 1
        hasLoadedOnce = false
        cancelPull()
        images = []
        diskUsage = []
        volumes = []
        inspectedImageID = nil
        inspectInfo = nil
        historyLayers = []
        lastError = nil
        lastPruneNotice = nil
        lastSyncedActiveImages = []
    }

    func refresh(activeContainerImages: Set<String> = [], silent: Bool = false) async {
        lastSyncedActiveImages = activeContainerImages

        guard let engine else {
            if !images.isEmpty { images = [] }
            if !diskUsage.isEmpty { diskUsage = [] }
            if !volumes.isEmpty { volumes = [] }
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
            async let loadedImages = engine.listImages()
            async let loadedVolumes = engine.listVolumes()
            let (fetchedImages, fetchedVolumes) = try await (loadedImages, loadedVolumes)
            // Drop results that arrived after a profile switch.
            guard configGeneration == generationAtStart else { return }
            if volumes != fetchedVolumes {
                volumes = fetchedVolumes
            }
            let nextImages = Self.applyingInUse(to: fetchedImages, activeContainerImages: activeContainerImages)
            if images != nextImages {
                images = nextImages
            }

            // `system df` is expensive: only on first load and non-silent refreshes, not every poll.
            if shouldShowLoading {
                var nextDiskUsage: [SystemDiskUsage] = []
                if engine.capabilities.supportsSystemDF {
                    nextDiskUsage = (try? await engine.systemDiskUsage()) ?? []
                    guard configGeneration == generationAtStart else { return }
                }
                if diskUsage != nextDiskUsage {
                    diskUsage = nextDiskUsage
                }
            }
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

    func syncInUse(activeContainerImages: Set<String>) {
        lastSyncedActiveImages = activeContainerImages
        let updated = Self.applyingInUse(to: images, activeContainerImages: activeContainerImages)
        if images != updated {
            images = updated
        }
    }

    // MARK: - Pull

    func startPull(reference: String? = nil) {
        let targetRef = (reference ?? pullReference).trimmingCharacters(in: .whitespacesAndNewlines)
        guard !targetRef.isEmpty, let engine, !isPulling else { return }

        if let reference {
            pullReference = reference
        }

        let pullID = UUID()
        activePullID = pullID
        isPulling = true
        pullProgress = PullProgress()
        lastError = nil

        pullTask = Task { [weak self] in
            var progress = PullProgress()
            do {
                for try await line in engine.pullImage(targetRef) {
                    if Task.isCancelled { break }
                    guard let self, self.activePullID == pullID else { break }
                    progress.ingest(line: line)
                    self.pullProgress = progress
                }

                guard let self, self.activePullID == pullID else { return }

                if Task.isCancelled {
                    self.isPulling = false
                    self.pullTask = nil
                    self.activePullID = nil
                    return
                }

                self.isPulling = false
                self.pullTask = nil
                self.activePullID = nil
                let activeRefs = self.activeImagesProvider?() ?? self.lastSyncedActiveImages
                await self.refresh(activeContainerImages: activeRefs)
            } catch is CancellationError {
                if let self, self.activePullID == pullID {
                    self.isPulling = false
                    self.pullTask = nil
                    self.activePullID = nil
                }
            } catch {
                if let self, self.activePullID == pullID {
                    if !Task.isCancelled {
                        self.lastError = error.localizedDescription
                    }
                    self.isPulling = false
                    self.pullTask = nil
                    self.activePullID = nil
                }
            }
        }
    }

    func cancelPull() {
        pullTask?.cancel()
        pullTask = nil
        activePullID = nil
        isPulling = false
        pullProgress = nil
    }

    // MARK: - Image Actions

    /// `reference` is `repo:tag` for tagged images (so only that tag is removed) or the ID for dangling ones.
    func remove(_ reference: String, force: Bool) async {
        await runImageAction(reference) { engine in
            try await engine.removeImage(reference, force: force)
        }
        // Inspect state is keyed by image ID; clear it only once no tag of that image remains.
        if let inspected = inspectedImageID, !images.contains(where: { $0.id == inspected }) {
            inspectedImageID = nil
            inspectInfo = nil
            historyLayers = []
        }
    }

    func tag(source: String, target: String) async {
        let trimmedTarget = target.trimmingCharacters(in: .whitespacesAndNewlines)
        guard ImageTagValidator.isValid(trimmedTarget) else {
            lastError = "Invalid image tag reference '\(target)'."
            return
        }

        await runImageAction(source) { engine in
            try await engine.tagImage(source: source, target: trimmedTarget)
        }
    }

    func loadInspectAndHistory(for id: String) async {
        inspectedImageID = id
        inspectInfo = nil
        historyLayers = []

        guard let engine else { return }

        do {
            async let loadedInspect = engine.inspectImage(id)
            async let loadedHistory = engine.imageHistory(id)

            let (inspectResult, historyResult) = try await (loadedInspect, loadedHistory)
            if inspectedImageID == id {
                inspectInfo = inspectResult
                historyLayers = historyResult
            }
        } catch is CancellationError {
            return
        } catch {
            lastError = error.localizedDescription
        }
    }

    func pruneDangling() async {
        await prune(key: Self.pruneInFlightKey, defaultNotice: "Pruned dangling images.") {
            try await $0.pruneImages(allUnused: false)
        }
    }

    func pruneUnused() async {
        await prune(key: Self.pruneInFlightKey, defaultNotice: "Pruned all unused images.") {
            try await $0.pruneImages(allUnused: true)
        }
    }

    // MARK: - Volume Actions

    func removeVolume(_ name: String) async {
        // Prefixed so a volume name can never collide with an image reference in `inFlightIDs`.
        await runImageAction(Self.volumeInFlightKey(name)) { engine in
            try await engine.removeVolume(name)
        }
    }

    func pruneVolumes() async {
        await prune(key: Self.pruneVolumesInFlightKey, defaultNotice: "Pruned unused volumes.") {
            try await $0.pruneVolumes()
        }
    }

    static func volumeInFlightKey(_ name: String) -> String {
        "volume:\(name)"
    }

    @discardableResult
    func runContainer(_ config: RunContainerConfig) async -> Bool {
        let validationErrors = config.validate()
        guard validationErrors.isEmpty else {
            lastError = validationErrors.joined(separator: "\n")
            return false
        }
        guard let engine else { return false }

        let lockKey = "\(Self.runInFlightPrefix)\(config.image)"
        guard !inFlightIDs.contains(lockKey) else { return false }

        inFlightIDs.insert(lockKey)
        defer { inFlightIDs.remove(lockKey) }

        do {
            _ = try await engine.runContainer(config)
            return true
        } catch is CancellationError {
            return false
        } catch {
            lastError = error.localizedDescription
            return false
        }
    }

    // MARK: - Polling

    func startPolling(activeImagesProvider: @escaping @MainActor () -> Set<String>) {
        self.activeImagesProvider = activeImagesProvider
        guard pollingTask == nil else { return }

        pollingTask = Task { [weak self] in
            while !Task.isCancelled {
                guard let self else { break }
                let activeRefs = self.activeImagesProvider?() ?? self.lastSyncedActiveImages
                await self.refresh(activeContainerImages: activeRefs, silent: self.hasLoadedOnce)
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

    private func runImageAction(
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

        let activeRefs = activeImagesProvider?() ?? lastSyncedActiveImages
        await refresh(activeContainerImages: activeRefs)
    }

    private func prune(
        key: String,
        defaultNotice: String,
        operation: (any ContainerEngine) async throws -> String
    ) async {
        guard let engine else { return }
        guard !inFlightIDs.contains(key) else { return }

        inFlightIDs.insert(key)
        defer { inFlightIDs.remove(key) }

        do {
            let notice = try await operation(engine)
            lastPruneNotice = notice.isEmpty ? defaultNotice : notice
        } catch is CancellationError {
            return
        } catch {
            lastError = error.localizedDescription
        }

        let activeRefs = activeImagesProvider?() ?? lastSyncedActiveImages
        await refresh(activeContainerImages: activeRefs)
    }

    private static func applyingInUse(
        to images: [DockerImage],
        activeContainerImages: Set<String>
    ) -> [DockerImage] {
        let normalizedRefs = activeContainerImages
            .map { $0.trimmingCharacters(in: .whitespacesAndNewlines) }
            .filter { !$0.isEmpty }

        return images.map { image in
            var updated = image
            updated.inUse = isImage(image, referencedBy: normalizedRefs)
            return updated
        }
    }

    private static func isImage(_ image: DockerImage, referencedBy activeRefs: [String]) -> Bool {
        guard !activeRefs.isEmpty else { return false }

        let imageFullID = stripSHA256Prefix(image.id).lowercased()
        let imageShortID = image.shortID.lowercased()
        let imageRepoTag = normalizeReference("\(image.repository):\(image.tag)")

        for rawRef in activeRefs {
            if rawRef == image.id || rawRef == image.shortID || rawRef == image.displayReference {
                return true
            }

            let strippedRef = stripSHA256Prefix(rawRef).lowercased()
            if !strippedRef.isEmpty,
               strippedRef.count >= 6,
               (imageFullID.hasPrefix(strippedRef) || strippedRef == imageShortID) {
                return true
            }

            if !image.isDangling {
                let normalizedRef = normalizeReference(rawRef)
                if normalizedRef == imageRepoTag {
                    return true
                }
            }
        }

        return false
    }

    private static func stripSHA256Prefix(_ value: String) -> String {
        if value.hasPrefix("sha256:") {
            return String(value.dropFirst("sha256:".count))
        }
        return value
    }

    private static func normalizeReference(_ reference: String) -> String {
        var ref = reference.trimmingCharacters(in: .whitespacesAndNewlines)
        if ref.hasPrefix("docker.io/library/") {
            ref = String(ref.dropFirst("docker.io/library/".count))
        } else if ref.hasPrefix("docker.io/") {
            ref = String(ref.dropFirst("docker.io/".count))
        }

        let lastSlash = ref.lastIndex(of: "/")
        let searchStart = lastSlash.map { ref.index(after: $0) } ?? ref.startIndex
        let tail = ref[searchStart...]
        if !tail.contains(":") {
            ref += ":latest"
        }
        return ref
    }
}
