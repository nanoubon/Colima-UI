import SwiftUI

/// Image registry studio with integrated pull bar, visual storage breakdown, quick-pull presets, and layer inspector.
struct ImagesView: View {
    let profile: ColimaProfile
    @Bindable var imageStore: ImageStore
    @Bindable var containerStore: ContainerStore
    @Bindable var profileStore: ProfileStore

    @State private var runTargetImage: DockerImage?
    @State private var tagTargetImage: DockerImage?
    @State private var inspectTargetImage: DockerImage?
    @State private var pendingAction: PendingImageDestructiveAction?
    @State private var showPruneNotice = true

    private let quickPullSuggestions = [
        ("nginx:alpine", "Web server"),
        ("postgres:16-alpine", "PostgreSQL"),
        ("redis:7-alpine", "Redis cache"),
        ("alpine:latest", "Minimal Linux"),
    ]

    private var runContextName: String? {
        let runtime = profile.runtime?.trimmingCharacters(in: .whitespacesAndNewlines).lowercased()
        return runtime == "containerd" ? nil : profile.dockerContextName
    }

    var body: some View {
        Group {
            if !profile.isRunning {
                stoppedProfileView
            } else {
                runningImagesView
            }
        }
        .sheet(item: $runTargetImage) { image in
            RunContainerSheet(
                initialImage: image.isDangling ? image.id : image.displayReference,
                contextName: runContextName,
                imageStore: imageStore,
                containerStore: containerStore
            )
        }
        .sheet(item: $tagTargetImage) { image in
            TagImageSheet(image: image, imageStore: imageStore)
        }
        .sheet(item: $inspectTargetImage) { image in
            ImageInspectHistorySheet(image: image, imageStore: imageStore)
        }
        .sheet(item: $pendingAction) { action in
            ConfirmDestructiveSheet(
                confirmation: action.confirmation,
                onConfirm: {
                    Task { await action.perform() }
                },
                onCancel: {
                    pendingAction = nil
                }
            )
        }
        .onAppear {
            updatePolling()
        }
        .onDisappear {
            imageStore.stopPolling()
        }
        .onChange(of: profile.id) { _, _ in
            updatePolling()
        }
        .onChange(of: profile.isRunning) { _, _ in
            updatePolling()
        }
        .onChange(of: containerStore.activeContainerImages) { _, activeImages in
            imageStore.syncInUse(activeContainerImages: activeImages)
        }
        .onChange(of: imageStore.lastPruneNotice) { _, newValue in
            showPruneNotice = newValue != nil
        }
    }

    // MARK: - Stopped State

    private var stoppedProfileView: some View {
        ColimaEmptyStateView(
            title: "Start profile to manage images",
            message: "Profile '\(profile.name)' is currently \(profile.status.rawValue.lowercased()).",
            systemImage: "square.stack.3d.up"
        ) {
            if profileStore.isInFlight(profile.name) {
                ProgressView("Starting \(profile.name)…")
                    .controlSize(.small)
            } else {
                Button {
                    Task { await profileStore.start(profile: profile.name) }
                } label: {
                    Label("Start VM", systemImage: "play.fill")
                }
                .buttonStyle(ColimaPrimaryButtonStyle())
            }
        }
    }

    // MARK: - Running Workspace

    private var runningImagesView: some View {
        VStack(spacing: 0) {
            workspaceHeader
            Divider()
            filterAndStorageStrip
            Divider()

            if let error = imageStore.lastError {
                ErrorBannerView(message: error) {
                    imageStore.dismissError()
                }
                .padding(.horizontal, 16)
                .padding(.top, 12)
            }

            if showPruneNotice, let notice = imageStore.lastPruneNotice {
                ColimaNoticeBanner(
                    kind: .success,
                    message: notice,
                    onDismiss: { showPruneNotice = false },
                    dismissAccessibilityLabel: "Dismiss notice"
                )
                .padding(.horizontal, 16)
                .padding(.top, 12)
            }

            if imageStore.images.isEmpty {
                if imageStore.isLoading && !imageStore.hasLoadedOnce {
                    ProgressView("Loading images…")
                        .frame(maxWidth: .infinity, maxHeight: .infinity)
                } else {
                    emptyImagesView
                }
            } else if imageStore.filteredImages.isEmpty {
                emptySearchView
            } else {
                imagesTable
            }

            if !imageStore.volumes.isEmpty {
                Divider()
                volumesSection
            }
        }
        .frame(maxWidth: .infinity, maxHeight: .infinity)
    }

    // MARK: - Volumes

    private var volumesSection: some View {
        VStack(alignment: .leading, spacing: 8) {
            ColimaSectionHeader("Volumes (\(imageStore.volumes.count))", systemImage: "externaldrive")

            ScrollView {
                ColimaCard(padding: 0) {
                    LazyVStack(alignment: .leading, spacing: 0) {
                        ForEach(Array(imageStore.volumes.enumerated()), id: \.element.id) { index, volume in
                            volumeRow(volume)
                            if index < imageStore.volumes.count - 1 {
                                Divider()
                            }
                        }
                    }
                    .clipShape(RoundedRectangle(cornerRadius: ColimaMetrics.cardRadius, style: .continuous))
                }
            }
            .frame(maxHeight: 200)
        }
        .padding(16)
    }

    private func volumeRow(_ volume: DockerVolume) -> some View {
        HStack(spacing: 10) {
            ColimaIconBadge(systemName: "externaldrive.fill", tint: ColimaTheme.diskTint, size: 24)

            Text(volume.name)
                .font(.system(.callout, design: .monospaced))
                .lineLimit(1)
                .truncationMode(.middle)
                .frame(maxWidth: .infinity, alignment: .leading)

            ColimaMetaChip(text: volume.driver, monospaced: true)

            if volume.inUse {
                statusPill(label: "In use", textColor: ColimaTheme.runningText, fill: ColimaTheme.runningFill, border: ColimaTheme.runningDot.opacity(0.28))
            }

            if imageStore.isInFlight(ImageStore.volumeInFlightKey(volume.name)) {
                ProgressView()
                    .controlSize(.small)
                    .frame(width: 26, height: 26)
            } else {
                ColimaIconButton(
                    systemName: "trash",
                    size: 26,
                    tint: ColimaTheme.destructive,
                    filled: false,
                    accessibilityLabel: "Remove volume \(volume.name)"
                ) {
                    confirmRemoveVolume(volume)
                }
            }
        }
        .padding(.horizontal, 14)
        .padding(.vertical, 7)
        .colimaHoverRow()
    }

    private var workspaceHeader: some View {
        let glowColor = Color(ColimaTheme.memoryTint).opacity(0.16)

        return ColimaWorkspaceHeader(
            title: "Images",
            systemImage: "square.stack.3d.up.fill",
            tint: ColimaTheme.memoryTint,
            glowColor: glowColor,
            badges: {
                HStack(spacing: 6) {
                    ColimaMetaChip(
                        text: "\(imageStore.images.count) local",
                        systemImage: "cylinder.split.1x2",
                        tint: ColimaTheme.memoryTint
                    )

                    ColimaMetaChip(
                        text: profile.name,
                        systemImage: "server.rack",
                        monospaced: true,
                        tint: ColimaTheme.accent
                    )
                }
            },
            actions: {
                HStack(spacing: 8) {
                    registryPullBar

                    Menu {
                        Button {
                            confirmPruneDangling()
                        } label: {
                            Label("Prune dangling images", systemImage: "trash")
                        }

                        Button(role: .destructive) {
                            confirmPruneAllUnused()
                        } label: {
                            Label("Prune all unused images…", systemImage: "trash.slash")
                        }

                        Divider()

                        Button(role: .destructive) {
                            confirmPruneVolumes()
                        } label: {
                            Label("Prune unused volumes…", systemImage: "externaldrive.badge.minus")
                        }
                    } label: {
                        HStack(spacing: 5) {
                            Image(systemName: "trash.slash")
                            Text("Prune")
                            Image(systemName: "chevron.down")
                                .font(.system(size: 9, weight: .semibold))
                                .foregroundStyle(.secondary)
                        }
                        .font(.caption.weight(.medium))
                        .foregroundStyle(.primary)
                        .padding(.horizontal, 10)
                        .frame(height: 28)
                        .background(
                            RoundedRectangle(cornerRadius: 8, style: .continuous)
                                .fill(ColimaTheme.surfaceElevated)
                        )
                        .overlay(
                            RoundedRectangle(cornerRadius: 8, style: .continuous)
                                .strokeBorder(ColimaTheme.border, lineWidth: 1)
                        )
                    }
                    .menuStyle(.borderlessButton)
                    .fixedSize()

                    ColimaIconButton(
                        systemName: "arrow.clockwise",
                        size: 28,
                        accessibilityLabel: "Refresh images"
                    ) {
                        Task {
                            await containerStore.refresh()
                            await imageStore.refresh(activeContainerImages: containerStore.activeContainerImages)
                        }
                    }
                }
            },
            bottomBar: {
                if imageStore.isPulling {
                    pullProgressBanner
                }
            }
        )
    }

    private var registryPullBar: some View {
        HStack(spacing: 6) {
            HStack(spacing: 6) {
                Text(runContextName == nil ? "pull" : "docker pull")
                    .font(.system(.caption2, design: .monospaced).weight(.semibold))
                    .foregroundStyle(ColimaTheme.accentCyan)
                    .padding(.horizontal, 6)
                    .padding(.vertical, 3)
                    .background(
                        RoundedRectangle(cornerRadius: 5, style: .continuous)
                            .fill(ColimaTheme.accentCyan.opacity(0.12))
                    )

                TextField("nginx:latest", text: $imageStore.pullReference)
                    .textFieldStyle(.plain)
                    .font(.system(.caption, design: .monospaced))
                    .autocorrectionDisabled()
                    .onSubmit {
                        imageStore.startPull()
                    }
            }
            .padding(.horizontal, 8)
            .frame(width: 205, height: 28)
            .background(
                RoundedRectangle(cornerRadius: ColimaMetrics.controlRadius, style: .continuous)
                    .fill(ColimaTheme.surfaceInset)
            )
            .overlay(
                RoundedRectangle(cornerRadius: ColimaMetrics.controlRadius, style: .continuous)
                    .strokeBorder(ColimaTheme.border, lineWidth: 1)
            )

            Button {
                imageStore.startPull()
            } label: {
                Label("Pull", systemImage: "arrow.down.circle")
                    .labelStyle(.titleAndIcon)
            }
            .buttonStyle(ColimaPrimaryButtonStyle(compact: true))
            .disabled(
                imageStore.pullReference.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty
                    || imageStore.isPulling
            )
        }
    }

    private var filterAndStorageStrip: some View {
        HStack(spacing: 12) {
            ColimaSearchField(
                placeholder: "Search repositories or tags…",
                text: $imageStore.searchText,
                clearAccessibilityLabel: "Clear image search"
            )
            .frame(minWidth: 160, maxWidth: 220)

            Spacer(minLength: 6)

            if imageStore.capabilities.supportsSystemDF, !imageStore.totalDiskSummary.isEmpty {
                storageBreakdownPill
            }
        }
        .padding(.horizontal, 16)
        .padding(.vertical, 9)
        .background(ColimaTheme.surface.opacity(0.65))
    }

    private var storageBreakdownPill: some View {
        HStack(spacing: 10) {
            HStack(spacing: 5) {
                Image(systemName: "internaldrive")
                    .font(.caption.weight(.semibold))
                    .foregroundStyle(ColimaTheme.diskTint)
                    .accessibilityHidden(true)

                Text(imageStore.totalDiskSummary)
                    .font(.caption.weight(.medium))
                    .foregroundStyle(.primary)
                    .lineLimit(1)
                    .fixedSize(horizontal: true, vertical: false)
            }

            if !imageStore.diskUsage.isEmpty {
                HStack(spacing: 2) {
                    ForEach(imageStore.diskUsage) { item in
                        RoundedRectangle(cornerRadius: 2, style: .continuous)
                            .fill(diskColor(for: item.type))
                            .frame(width: 16, height: 6)
                    }
                }
                .accessibilityHidden(true)

                HStack(spacing: 8) {
                    ForEach(imageStore.diskUsage) { item in
                        HStack(spacing: 4) {
                            Circle()
                                .fill(diskColor(for: item.type))
                                .frame(width: 6, height: 6)
                                .accessibilityHidden(true)
                            Text("\(item.type): \(item.size)")
                                .font(.caption2.monospacedDigit())
                                .foregroundStyle(.secondary)
                                .fixedSize(horizontal: true, vertical: false)
                        }
                    }
                }
            }
        }
        .padding(.horizontal, 10)
        .padding(.vertical, 5)
        .background(
            RoundedRectangle(cornerRadius: 8, style: .continuous)
                .fill(ColimaTheme.surfaceInset)
        )
        .overlay(
            RoundedRectangle(cornerRadius: 8, style: .continuous)
                .strokeBorder(ColimaTheme.border, lineWidth: 1)
        )
    }

    private var pullProgressBanner: some View {
        let progress = imageStore.pullProgress
        let lastLine = progress?.lastLine ?? "Starting pull…"

        return HStack(spacing: 12) {
            if let fraction = progress?.overallFraction {
                ProgressView(value: fraction, total: 1.0)
                    .progressViewStyle(.linear)
                    .tint(ColimaTheme.accent)
                    .frame(width: 180)
                Text("\(Int((fraction * 100).rounded()))%")
                    .font(.system(.caption, design: .monospaced).weight(.semibold).monospacedDigit())
                    .foregroundStyle(ColimaTheme.accent)
                    .frame(width: 42, alignment: .trailing)
            } else {
                ProgressView()
                    .controlSize(.small)
            }

            Text(lastLine)
                .font(.system(.caption, design: .monospaced))
                .foregroundStyle(.secondary)
                .lineLimit(1)
                .truncationMode(.middle)
                .frame(maxWidth: .infinity, alignment: .leading)

            Button {
                imageStore.cancelPull()
            } label: {
                Label("Cancel", systemImage: "xmark.circle")
            }
            .buttonStyle(ColimaDestructiveButtonStyle(compact: true))
            .accessibilityLabel("Cancel image pull")
        }
        .padding(.horizontal, 12)
        .padding(.vertical, 8)
        .background(
            RoundedRectangle(cornerRadius: 9, style: .continuous)
                .fill(ColimaTheme.surfaceInset)
        )
        .overlay(
            RoundedRectangle(cornerRadius: 9, style: .continuous)
                .strokeBorder(ColimaTheme.accent.opacity(0.28), lineWidth: 1)
        )
    }

    private var emptyImagesView: some View {
        VStack(spacing: 20) {
            ColimaCard(padding: 24, glowTint: ColimaTheme.memoryTint) {
                VStack(spacing: 18) {
                    ColimaIconBadge(systemName: "square.stack.3d.up.fill", tint: ColimaTheme.memoryTint, size: 54, glow: true)

                    VStack(spacing: 6) {
                        Text("No local images yet")
                            .font(.system(.title3, design: .rounded).weight(.bold))
                        Text("Pull an image from a registry above, or start with a curated base image below.")
                            .font(.subheadline)
                            .foregroundStyle(.secondary)
                            .multilineTextAlignment(.center)
                            .frame(maxWidth: 380)
                    }

                    VStack(alignment: .leading, spacing: 8) {
                        Text("Quick pull")
                            .font(.caption2.weight(.bold))
                            .foregroundStyle(.secondary)
                            .textCase(.uppercase)
                            .tracking(0.5)

                        HStack(spacing: 8) {
                            ForEach(quickPullSuggestions, id: \.0) { reference, subtitle in
                                ColimaPresetChip(
                                    title: reference,
                                    subtitle: subtitle,
                                    systemImage: "arrow.down.circle",
                                    fillWidth: true
                                ) {
                                    imageStore.pullReference = reference
                                    imageStore.startPull(reference: reference)
                                }
                            }
                        }
                    }
                }
            }
            .frame(maxWidth: 620)
        }
        .padding(32)
        .frame(maxWidth: .infinity, maxHeight: .infinity)
    }

    private var emptySearchView: some View {
        ColimaEmptyStateView(
            title: "No matching images",
            message: "No images match '\(imageStore.searchText)'.",
            systemImage: "magnifyingglass",
            tint: ColimaTheme.stoppedDot
        ) {
            Button("Clear search") {
                imageStore.searchText = ""
            }
            .buttonStyle(ColimaSecondaryButtonStyle())
        }
    }

    // MARK: - Table

    private var imagesTable: some View {
        ScrollView {
            ColimaCard(padding: 0) {
                LazyVStack(alignment: .leading, spacing: 0) {
                    HStack(spacing: 10) {
                        Text("Repository").frame(minWidth: 140, maxWidth: .infinity, alignment: .leading)
                        Text("Tag").frame(width: 106, alignment: .leading)
                        Text("Image ID").frame(width: 96, alignment: .leading)
                        Text("Size").frame(width: 74, alignment: .trailing)
                        Text("Created").frame(width: 96, alignment: .leading)
                        Text("Status").frame(width: 82, alignment: .leading)
                        Text("Actions").frame(width: 162, alignment: .trailing)
                    }
                    .font(.caption2.weight(.bold))
                    .foregroundStyle(.secondary)
                    .textCase(.uppercase)
                    .tracking(0.5)
                    .padding(.horizontal, 14)
                    .padding(.vertical, 9)
                    .background(ColimaTheme.surfaceInset.opacity(0.6))

                    Divider()

                    ForEach(Array(imageStore.filteredImages.enumerated()), id: \.element.rowKey) { index, image in
                        imageRow(image)
                        if index < imageStore.filteredImages.count - 1 {
                            Divider()
                        }
                    }
                }
                .clipShape(RoundedRectangle(cornerRadius: ColimaMetrics.cardRadius, style: .continuous))
            }
            .padding(16)
        }
    }

    private func imageRow(_ image: DockerImage) -> some View {
        let isInFlight = imageStore.isInFlight(image.id) || imageStore.isInFlight(image.displayReference)

        return HStack(spacing: 10) {
            HStack(spacing: 10) {
                ColimaIconBadge(
                    systemName: image.isDangling ? "circle.dashed" : "square.stack.3d.up.fill",
                    tint: image.isDangling ? ColimaTheme.warningDot : (image.inUse ? ColimaTheme.accent : ColimaTheme.memoryTint),
                    size: 28
                )

                Text(image.repository)
                    .font(.body.weight(image.isDangling ? .regular : .semibold))
                    .foregroundStyle(image.isDangling ? .secondary : .primary)
                    .lineLimit(1)
                    .truncationMode(.middle)
            }
            .frame(minWidth: 140, maxWidth: .infinity, alignment: .leading)

            HStack {
                ColimaMetaChip(text: image.tag, monospaced: true)
            }
            .frame(width: 106, alignment: .leading)

            Text(image.shortID)
                .font(.system(.callout, design: .monospaced))
                .foregroundStyle(.secondary)
                .lineLimit(1)
                .frame(width: 96, alignment: .leading)

            Text(image.size)
                .font(.system(.caption, design: .monospaced).weight(.medium).monospacedDigit())
                .frame(width: 74, alignment: .trailing)

            Text(image.createdSince)
                .font(.caption)
                .foregroundStyle(.secondary)
                .lineLimit(1)
                .frame(width: 96, alignment: .leading)

            Group {
                if image.isDangling {
                    statusPill(label: "Dangling", textColor: ColimaTheme.warningText, fill: ColimaTheme.warningFill, border: ColimaTheme.warningDot.opacity(0.28))
                } else if image.inUse {
                    statusPill(label: "In use", textColor: ColimaTheme.runningText, fill: ColimaTheme.runningFill, border: ColimaTheme.runningDot.opacity(0.28))
                } else {
                    statusPill(label: "Unused", textColor: ColimaTheme.stoppedText, fill: ColimaTheme.stoppedFill, border: ColimaTheme.border)
                }
            }
            .frame(width: 82, alignment: .leading)

            HStack(spacing: 4) {
                if isInFlight {
                    ProgressView()
                        .controlSize(.small)
                        .frame(width: 26, height: 26)
                } else {
                    Button {
                        runTargetImage = image
                    } label: {
                        Label("Run", systemImage: "play.fill")
                    }
                    .buttonStyle(ColimaSecondaryButtonStyle(compact: true, tint: ColimaTheme.accent))

                    ColimaIconButton(
                        systemName: "tag",
                        size: 26,
                        filled: false,
                        accessibilityLabel: "Tag \(image.displayReference)"
                    ) {
                        tagTargetImage = image
                    }

                    ColimaIconButton(
                        systemName: "info.circle",
                        size: 26,
                        filled: false,
                        accessibilityLabel: "Inspect and layer history for \(image.displayReference)"
                    ) {
                        inspectTargetImage = image
                        Task { await imageStore.loadInspectAndHistory(for: image.id) }
                    }

                    ColimaIconButton(
                        systemName: "trash",
                        size: 26,
                        tint: ColimaTheme.destructive,
                        filled: false,
                        accessibilityLabel: "Remove \(image.displayReference)"
                    ) {
                        confirmRemoveImage(image)
                    }
                }
            }
            .frame(width: 162, alignment: .trailing)
        }
        .padding(.horizontal, 14)
        .padding(.vertical, 9)
        .colimaHoverRow()
    }

    private func statusPill(label: String, textColor: Color, fill: Color, border: Color) -> some View {
        Text(label)
            .font(.caption2.weight(.semibold))
            .foregroundStyle(textColor)
            .fixedSize(horizontal: true, vertical: false)
            .padding(.horizontal, 8)
            .padding(.vertical, 3)
            .background(Capsule().fill(fill))
            .overlay(Capsule().strokeBorder(border, lineWidth: 1))
    }

    private func diskColor(for type: String) -> Color {
        switch type.lowercased() {
        case "images": ColimaTheme.accent
        case "containers": ColimaTheme.runningDot
        case "local volumes": ColimaTheme.memoryTint
        default: ColimaTheme.diskTint
        }
    }

    // MARK: - Helpers & Confirmations

    private func updatePolling() {
        if profile.isRunning {
            Task {
                if containerStore.containers.isEmpty && !containerStore.hasLoadedOnce {
                    await containerStore.refresh(silent: true)
                }
                imageStore.startPolling {
                    containerStore.activeContainerImages
                }
            }
        } else {
            imageStore.stopPolling()
        }
    }

    private func confirmRemoveImage(_ image: DockerImage) {
        let title = "Remove \(image.displayReference)?"
        let message: String
        if image.inUse {
            message = "Image '\(image.displayReference)' (\(image.shortID)) is currently in use by one or more containers. Removing it will force-remove the tag '\(image.displayReference)' (rmi -f); the image is deleted only if no other tags reference it."
        } else {
            message = "Image '\(image.displayReference)' (\(image.shortID)) will be removed from local storage on profile '\(profile.name)'."
        }

        pendingAction = PendingImageDestructiveAction(
            confirmation: .standard(
                title: title,
                message: message,
                confirmLabel: "Remove"
            ),
            perform: {
                await imageStore.remove(image.removalReference, force: image.inUse)
            }
        )
    }

    private func confirmPruneDangling() {
        pendingAction = PendingImageDestructiveAction(
            confirmation: .standard(
                title: "Prune dangling images?",
                message: "Removes untagged (<none>:<none>) image layers on profile '\(profile.name)'. Tagged and in-use images will not be deleted.",
                confirmLabel: "Prune dangling"
            ),
            perform: {
                await imageStore.pruneDangling()
            }
        )
    }

    private func confirmRemoveVolume(_ volume: DockerVolume) {
        pendingAction = PendingImageDestructiveAction(
            confirmation: .standard(
                title: "Remove volume \(volume.name)?",
                message: "All data stored in volume '\(volume.name)' on profile '\(profile.name)' will be permanently deleted. A volume still used by a container cannot be removed.",
                confirmLabel: "Remove"
            ),
            perform: {
                await imageStore.removeVolume(volume.name)
            }
        )
    }

    private func confirmPruneVolumes() {
        pendingAction = PendingImageDestructiveAction(
            confirmation: .strong(
                title: "Prune unused volumes?",
                message: "Permanently deletes EVERY volume not used by an existing container on profile '\(profile.name)' (volume prune -a), including database data of stopped-and-removed containers.",
                requiredText: profile.name,
                confirmLabel: "Prune volumes"
            ),
            perform: {
                await imageStore.pruneVolumes()
            }
        )
    }

    private func confirmPruneAllUnused() {
        pendingAction = PendingImageDestructiveAction(
            confirmation: .strong(
                title: "Prune all unused images?",
                message: "Removes EVERY image not currently referenced by an existing container on profile '\(profile.name)' (docker image prune -a). Future runs will need to pull them again.",
                requiredText: profile.name,
                confirmLabel: "Prune all unused"
            ),
            perform: {
                await imageStore.pruneUnused()
            }
        )
    }
}

/// Sheet showing `docker image inspect` metadata and `docker history` layers for a selected image.
private struct ImageInspectHistorySheet: View {
    let image: DockerImage
    @Bindable var imageStore: ImageStore

    @Environment(\.dismiss) private var dismiss
    @State private var revealedEnvIndices: Set<Int> = []

    var body: some View {
        VStack(alignment: .leading, spacing: 0) {
            HStack(spacing: 12) {
                ColimaIconBadge(systemName: "square.stack.3d.up.fill", tint: ColimaTheme.memoryTint, size: 36, glow: true)

                VStack(alignment: .leading, spacing: 3) {
                    Text(image.displayReference)
                        .font(.system(.headline, design: .rounded).weight(.bold))
                    Text("ID: \(image.shortID) · \(image.size)")
                        .font(.system(.caption, design: .monospaced))
                        .foregroundStyle(.secondary)
                }

                Spacer()

                Button("Done") {
                    dismiss()
                }
                .buttonStyle(ColimaPrimaryButtonStyle())
                .keyboardShortcut(.cancelAction)
            }
            .padding(.horizontal, 20)
            .padding(.vertical, 14)
            .background(ColimaTheme.surface)

            Divider()

            ScrollView {
                VStack(alignment: .leading, spacing: 18) {
                    inspectSection
                    historySection
                }
                .padding(20)
            }
            .background(ColimaTheme.canvasBackground)
        }
        .frame(width: 640, height: 600)
    }

    @ViewBuilder
    private var inspectSection: some View {
        VStack(alignment: .leading, spacing: 10) {
            ColimaSectionHeader("Inspect Metadata", systemImage: "info.circle")

            if let info = imageStore.inspectInfo,
               imageStore.inspectedImageID == image.id {
                ColimaCard(padding: 0) {
                    VStack(spacing: 0) {
                        metadataRow("OS / Arch", "\(info.os) / \(info.architecture)")
                        Divider()
                        metadataRow("Created", info.created.isEmpty ? "—" : info.created)
                        Divider()
                        metadataRow("Entrypoint", info.entrypoint.isEmpty ? "—" : info.entrypoint.joined(separator: " "))
                        Divider()
                        metadataRow("Cmd", info.cmd.isEmpty ? "—" : info.cmd.joined(separator: " "))
                        Divider()
                        metadataRow("Exposed Ports", info.exposedPorts.isEmpty ? "—" : info.exposedPorts.joined(separator: ", "))
                    }
                }

                if !info.env.isEmpty {
                    Text("Environment")
                        .font(.caption.weight(.semibold))
                        .foregroundStyle(.secondary)
                        .textCase(.uppercase)
                        .tracking(0.3)

                    ColimaCard(padding: 0) {
                        VStack(spacing: 0) {
                            ForEach(Array(info.env.enumerated()), id: \.offset) { index, entry in
                                let parts = entry.split(separator: "=", maxSplits: 1)
                                let key = String(parts.first ?? "")
                                let value = parts.count > 1 ? String(parts[1]) : ""
                                let envVar = ContainerEnvVar(id: "\(index):\(key)", key: key, value: value)
                                let isRevealed = !envVar.isSecret || revealedEnvIndices.contains(index)

                                HStack(spacing: 8) {
                                    HStack(spacing: 4) {
                                        if envVar.isSecret {
                                            Image(systemName: "lock.fill")
                                                .font(.caption2)
                                                .foregroundStyle(ColimaTheme.warningText)
                                                .accessibilityHidden(true)
                                        }
                                        Text(envVar.key)
                                            .font(.system(.caption, design: .monospaced).weight(.medium))
                                    }
                                    .frame(minWidth: 130, alignment: .leading)

                                    Text(isRevealed ? envVar.value : "••••••••")
                                        .font(.system(.caption, design: .monospaced))
                                        .foregroundStyle(isRevealed ? .primary : .secondary)
                                        .frame(maxWidth: .infinity, alignment: .leading)

                                    if envVar.isSecret {
                                        ColimaIconButton(
                                            systemName: isRevealed ? "eye.slash" : "eye",
                                            size: 26,
                                            tint: .secondary,
                                            filled: false,
                                            accessibilityLabel: isRevealed ? "Hide \(envVar.key)" : "Reveal \(envVar.key)"
                                        ) {
                                            if revealedEnvIndices.contains(index) {
                                                revealedEnvIndices.remove(index)
                                            } else {
                                                revealedEnvIndices.insert(index)
                                            }
                                        }
                                    }
                                }
                                .padding(.horizontal, 12)
                                .padding(.vertical, 7)

                                if index < info.env.count - 1 {
                                    Divider()
                                }
                            }
                        }
                    }
                }
            } else {
                ProgressView("Loading inspect metadata…")
                    .controlSize(.small)
            }
        }
    }

    private var historySection: some View {
        VStack(alignment: .leading, spacing: 10) {
            ColimaSectionHeader("Layer History (\(imageStore.historyLayers.count))", systemImage: "square.3.layers.3d")

            if imageStore.historyLayers.isEmpty {
                ColimaCard(padding: 12) {
                    Text("No layer history available.")
                        .font(.caption)
                        .foregroundStyle(.secondary)
                        .frame(maxWidth: .infinity, alignment: .leading)
                }
            } else {
                VStack(spacing: 8) {
                    ForEach(Array(imageStore.historyLayers.enumerated()), id: \.offset) { _, layer in
                        ColimaCard(padding: 12) {
                            VStack(alignment: .leading, spacing: 6) {
                                HStack {
                                    Text(layer.id.isEmpty ? "<missing>" : layer.id)
                                        .font(.system(.caption, design: .monospaced).weight(.semibold))
                                    Spacer()
                                    ColimaMetaChip(text: layer.size, monospaced: true)
                                    Text(layer.createdSince)
                                        .font(.caption)
                                        .foregroundStyle(.secondary)
                                }

                                if !layer.createdBy.isEmpty {
                                    Text(layer.createdBy)
                                        .font(.system(.caption2, design: .monospaced))
                                        .foregroundStyle(.secondary)
                                        .textSelection(.enabled)
                                }
                            }
                            .frame(maxWidth: .infinity, alignment: .leading)
                        }
                    }
                }
            }
        }
    }

    private func metadataRow(_ label: String, _ value: String) -> some View {
        HStack(alignment: .top, spacing: 12) {
            Text(label)
                .font(.caption.weight(.semibold))
                .foregroundStyle(.secondary)
                .frame(width: 110, alignment: .leading)
            Text(value)
                .font(.system(.caption, design: .monospaced))
                .textSelection(.enabled)
                .frame(maxWidth: .infinity, alignment: .leading)
        }
        .padding(.horizontal, 14)
        .padding(.vertical, 9)
    }
}

private struct PendingImageDestructiveAction: Identifiable {
    let confirmation: DestructiveConfirmation
    let perform: @MainActor () async -> Void

    var id: UUID { confirmation.id }
}
