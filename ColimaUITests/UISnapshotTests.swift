import AppKit
import Foundation
import SwiftUI
import Testing
@testable import ColimaUI

@Suite("UI Snapshots")
@MainActor
struct UISnapshotTests {
    private static let outputDir = URL(
        fileURLWithPath: "/Users/nanodev/.gemini/antigravity/brain/3e8e8fdd-7044-4a0e-b438-677a95b114d4/scratch/ui-audit",
        isDirectory: true
    )

    @Test("Captures live SwiftUI views across Light and Dark modes when COLIMA_CAPTURE_SNAPSHOTS=1")
    func captureAllScreens() async throws {
        guard ProcessInfo.processInfo.environment["COLIMA_CAPTURE_SNAPSHOTS"] == "1" else {
            return
        }

        try FileManager.default.createDirectory(at: Self.outputDir, withIntermediateDirectories: true)

        let runner = makePopulatedRunner()
        let locator = MockBinaryLocator()
        let service = ColimaService(runner: runner, locator: locator)
        let profileStore = ProfileStore(service: service, locator: locator, runner: runner)
        let containerStore = ContainerStore()
        let imageStore = ImageStore()
        let settings = AppSettings(defaults: UserDefaults(suiteName: "colima.snapshot.suite") ?? .standard)

        await profileStore.refresh()
        await profileStore.loadStatus(for: "default")
        if let defaultProfile = profileStore.profiles.first(where: { $0.name == "default" }) {
            let engine = profileStore.engine(for: defaultProfile)
            containerStore.configure(profileName: defaultProfile.name, engine: engine)
            imageStore.configure(profileName: defaultProfile.name, engine: engine)
            await containerStore.refresh()
            await containerStore.refreshStats()
            await containerStore.refreshStats()
            await containerStore.refreshStats()
            await imageStore.refresh(activeContainerImages: containerStore.activeContainerImages)
        }

        // 1. Menu Bar Popover (Dark + Light)
        settings.appearanceMode = .dark
        try await renderAndSave(
            MenuBarRootView(store: profileStore, settings: settings),
            size: CGSize(width: 360, height: 600),
            appearance: .darkAqua,
            filename: "01-menubar-dark.png"
        )
        settings.appearanceMode = .light
        try await renderAndSave(
            MenuBarRootView(store: profileStore, settings: settings),
            size: CGSize(width: 360, height: 600),
            appearance: .aqua,
            filename: "01-menubar-light.png"
        )

        // 2. Main Window Overview (Dark + Light)
        profileStore.sidebarSelection = .overview("default")
        profileStore.selectedProfileTab = .overview
        settings.appearanceMode = .dark
        try await renderAndSave(
            MainWindowView(store: profileStore, settings: settings, containerStore: containerStore, imageStore: imageStore),
            size: CGSize(width: 1160, height: 740),
            appearance: .darkAqua,
            filename: "02-overview-dark.png"
        )
        settings.appearanceMode = .light
        try await renderAndSave(
            MainWindowView(store: profileStore, settings: settings, containerStore: containerStore, imageStore: imageStore),
            size: CGSize(width: 1160, height: 740),
            appearance: .aqua,
            filename: "02-overview-light.png"
        )

        // 3. Main Window Containers + Inspector (Dark + Light)
        profileStore.sidebarSelection = .containers("default")
        if let firstContainer = containerStore.containers.first {
            await containerStore.selectForInspection(firstContainer.id)
        }
        settings.appearanceMode = .dark
        try await renderAndSave(
            MainWindowView(store: profileStore, settings: settings, containerStore: containerStore, imageStore: imageStore),
            size: CGSize(width: 1220, height: 740),
            appearance: .darkAqua,
            filename: "03-containers-dark.png"
        )
        settings.appearanceMode = .light
        try await renderAndSave(
            MainWindowView(store: profileStore, settings: settings, containerStore: containerStore, imageStore: imageStore),
            size: CGSize(width: 1220, height: 740),
            appearance: .aqua,
            filename: "03-containers-light.png"
        )

        // 4. Main Window Images Studio (Dark + Light)
        profileStore.sidebarSelection = .images("default")
        settings.appearanceMode = .dark
        try await renderAndSave(
            MainWindowView(store: profileStore, settings: settings, containerStore: containerStore, imageStore: imageStore),
            size: CGSize(width: 1160, height: 740),
            appearance: .darkAqua,
            filename: "04-images-dark.png"
        )
        settings.appearanceMode = .light
        try await renderAndSave(
            MainWindowView(store: profileStore, settings: settings, containerStore: containerStore, imageStore: imageStore),
            size: CGSize(width: 1160, height: 740),
            appearance: .aqua,
            filename: "04-images-light.png"
        )

        // 5. New Profile Sheet (Dark)
        settings.appearanceMode = .dark
        try await renderAndSave(
            NewProfileSheet(store: profileStore),
            size: CGSize(width: 600, height: 796),
            appearance: .darkAqua,
            filename: "05-new-profile-dark.png"
        )

        // 6. Config YAML Studio Tab (Dark)
        profileStore.sidebarSelection = .overview("default")
        profileStore.selectedProfileTab = .config
        settings.appearanceMode = .dark
        try await renderAndSave(
            MainWindowView(store: profileStore, settings: settings, containerStore: containerStore, imageStore: imageStore),
            size: CGSize(width: 1160, height: 740),
            appearance: .darkAqua,
            filename: "06-config-dark.png"
        )
    }

    private func renderAndSave<V: View>(
        _ view: V,
        size: CGSize,
        appearance name: NSAppearance.Name,
        filename: String
    ) async throws {
        let appearance = NSAppearance(named: name)
        let colorScheme: ColorScheme = (name == .darkAqua) ? .dark : .light
        let hostingView = NSHostingView(
            rootView: view
                .preferredColorScheme(colorScheme)
                .frame(width: size.width, height: size.height)
        )
        hostingView.appearance = appearance
        hostingView.frame = NSRect(origin: .zero, size: size)

        let window = NSWindow(
            contentRect: NSRect(origin: .zero, size: size),
            styleMask: [.titled, .closable, .resizable],
            backing: .buffered,
            defer: false
        )
        window.appearance = appearance
        window.contentView = hostingView
        window.layoutIfNeeded()
        hostingView.layoutSubtreeIfNeeded()

        // Allow async `.task` / `onAppear` SwiftUI passes to settle.
        try await Task.sleep(for: .milliseconds(250))
        window.layoutIfNeeded()
        hostingView.layoutSubtreeIfNeeded()

        let bounds = hostingView.bounds
        guard let rep = hostingView.bitmapImageRepForCachingDisplay(in: bounds) else {
            throw CocoaError(.fileWriteUnknown)
        }
        hostingView.cacheDisplay(in: bounds, to: rep)
        guard let pngData = rep.representation(using: .png, properties: [:]) else {
            throw CocoaError(.fileWriteUnknown)
        }

        let destination = Self.outputDir.appendingPathComponent(filename)
        try pngData.write(to: destination)
        window.orderOut(nil)
    }

    private func makePopulatedRunner() -> MockRunner {
        let runner = MockRunner()
        runner.setRunHandler { invocation in
            let args = invocation.arguments
            if args == ["list", "--json"] {
                return """
                {"name":"default","status":"Running","arch":"aarch64","cpus":4,"memory":4294967296,"disk":107374182400,"runtime":"docker"}
                {"name":"work","status":"Stopped","arch":"x86_64","cpus":4,"memory":8589934592,"disk":64424509440,"runtime":"containerd","address":"192.168.106.5","kubernetes":true}
                """
            }
            if args == ["status", "-p", "default", "--json"] {
                return """
                {"display_name":"default","driver":"macOS Virtualization.Framework","arch":"aarch64","runtime":"docker","mount_type":"virtiofs","docker_socket":"unix:///Users/nanodev/.colima/default/docker.sock","containerd_socket":"unix:///Users/nanodev/.colima/default/containerd.sock","kubernetes":false,"cpu":4,"memory":4294967296,"disk":107374182400}
                """
            }
            if args == ["context", "ls", "--format", "json"] {
                return """
                {"Current":true,"Description":"colima","DockerEndpoint":"unix:///Users/nanodev/.colima/default/docker.sock","Error":"","Name":"colima"}
                {"Current":false,"Description":"default","DockerEndpoint":"unix:///var/run/docker.sock","Error":"","Name":"default"}
                """
            }
            if args.contains("ps") {
                return """
                {"ID":"a1b2c3d4e5f6","Names":"web","Image":"nginx:1.25-alpine","State":"running","Status":"Up 2 hours","Ports":"0.0.0.0:8080->80/tcp, 443/tcp","Labels":"com.docker.compose.project=webapp,com.docker.compose.service=web","CreatedAt":"2026-12-11 10:00:00 +0000 UTC"}
                {"ID":"b2c3d4e5f6a1","Names":"/db","Image":"postgres:16-alpine","State":"paused","Status":"Up 2 hours (Paused)","Ports":"127.0.0.1:5432->5432/tcp","Labels":"com.docker.compose.project=webapp,com.docker.compose.service=db","CreatedAt":"2026-12-11 09:58:00 +0000 UTC"}
                {"ID":"c3d4e5f6a1b2","Names":"redis-cache","Image":"redis:7-alpine","State":"exited","Status":"Exited (0) 35 minutes ago","Ports":"","Labels":"","CreatedAt":"2026-12-10 18:15:00 +0000 UTC"}
                {"ID":"f6e5d4c3b2a1","Names":"worker","Image":"busybox:latest","State":"running","Status":"Up 10 minutes","Ports":"","Labels":{"com.docker.compose.project":"jobs","env":"staging"},"CreatedAt":"2026-12-11 11:50:00 +0000 UTC"}
                """
            }
            if args.contains("stats") {
                return """
                {"ID":"a1b2c3d4e5f6","Name":"web","CPUPerc":"1.45%","MemUsage":"28.5MiB / 3.84GiB","MemPerc":"0.72%","NetIO":"12.4kB / 4.2kB","BlockIO":"0B / 0B","PIDs":"4"}
                {"ID":"f6e5d4c3b2a1","Name":"worker","CPUPerc":"0.35%","MemUsage":"8.0MiB / 3.84GiB","MemPerc":"0.20%","NetIO":"640B / 0B","BlockIO":"1.2MB / 0B","PIDs":"1"}
                """
            }
            if args.contains("images") {
                return """
                {"ID":"sha256:aaa1112223334445556667778889990001112223334445556667778889990001","Repository":"nginx","Tag":"1.25-alpine","Size":"42.6MB","CreatedSince":"2 weeks ago"}
                {"ID":"sha256:bbb1112223334445556667778889990001112223334445556667778889990002","Repository":"postgres","Tag":"16-alpine","Size":"238MB","CreatedSince":"3 weeks ago"}
                {"ID":"sha256:ccc1112223334445556667778889990001112223334445556667778889990003","Repository":"<none>","Tag":"<none>","Size":"14.2MB","CreatedSince":"5 days ago"}
                """
            }
            if args.contains("df") {
                return """
                {"Type":"Images","TotalCount":"3","Active":"2","Size":"294.8MB","Reclaimable":"14.2MB (4%)"}
                {"Type":"Containers","TotalCount":"4","Active":"2","Size":"12.4MB","Reclaimable":"0B (0%)"}
                """
            }
            if args.contains("inspect") {
                return """
                [{"Id":"a1b2c3d4e5f6","Name":"/web","Created":"2026-12-11T10:00:00Z","Config":{"Image":"nginx:1.25-alpine","Env":["PORT=8080","API_SECRET=supersecret123"]},"Mounts":[{"Type":"bind","Source":"/Users/nanodev/site","Destination":"/usr/share/nginx/html","RW":true}],"NetworkSettings":{"Ports":{"80/tcp":[{"HostIp":"0.0.0.0","HostPort":"8080"}]},"Networks":{"webapp_default":{"IPAddress":"172.18.0.2","Gateway":"172.18.0.1"}}}}]
                """
            }
            return ""
        }
        runner.setStreamHandler { _, _ in
            AsyncThrowingStream { continuation in
                continuation.yield("2026-12-11T12:00:01Z INFO  Starting nginx worker process")
                continuation.yield("2026-12-11T12:00:02Z WARN  TLS certificate expires in 14 days")
                continuation.yield("2026-12-11T12:00:03Z ERROR Upstream healthcheck timed out on 127.0.0.1:9000")
                continuation.finish()
            }
        }
        return runner
    }
}
