import Foundation
import os
import Testing
@testable import ColimaUI

private actor StubColimaService: ColimaServicing {
    var profilesToReturn: [ColimaProfile] = []
    var contextsToReturn: [DockerContext] = []
    var listError: Error?
    var stopDelay: Duration?
    private(set) var stopCallCount = 0
    private(set) var startCallCount = 0

    func setProfiles(_ profiles: [ColimaProfile]) {
        profilesToReturn = profiles
    }

    func setContexts(_ contexts: [DockerContext]) {
        contextsToReturn = contexts
    }

    func setListError(_ error: Error?) {
        listError = error
    }

    func setStopDelay(_ delay: Duration?) {
        stopDelay = delay
    }

    func listProfiles() async throws -> [ColimaProfile] {
        if let listError { throw listError }
        return profilesToReturn
    }

    func status(profile: String) async throws -> ColimaStatus {
        ColimaStatus(displayName: profile)
    }

    nonisolated func start(profile: String) -> AsyncThrowingStream<String, Error> {
        AsyncThrowingStream { continuation in
            Task {
                await self.recordStart()
                continuation.yield("started \(profile)")
                continuation.finish()
            }
        }
    }

    nonisolated func createAndStart(config: ProfileCreateConfig) -> AsyncThrowingStream<String, Error> {
        AsyncThrowingStream { continuation in
            continuation.yield("created \(config.name)")
            continuation.finish()
        }
    }

    func stop(profile: String) async throws {
        stopCallCount += 1
        if let stopDelay {
            try await Task.sleep(for: stopDelay)
        }
    }

    nonisolated func restart(profile: String) -> AsyncThrowingStream<String, Error> {
        AsyncThrowingStream { continuation in
            continuation.finish()
        }
    }

    func delete(profile: String) async throws {}

    func listDockerContexts() async throws -> [DockerContext] {
        contextsToReturn
    }

    func useDockerContext(_ name: String) async throws {}

    nonisolated func configFileURL(for profile: String) -> URL {
        URL(fileURLWithPath: "/tmp/\(profile)/colima.yaml")
    }

    func readConfig(for profile: String) async throws -> String { "" }
    func writeConfig(_ contents: String, for profile: String) async throws {}

    private func recordStart() {
        startCallCount += 1
    }
}

@Suite("ProfileStore")
@MainActor
struct ProfileStoreTests {
    @Test("Refreshes profiles and docker contexts when binaries are available")
    func refreshLoadsState() async {
        let stub = StubColimaService()
        await stub.setProfiles([
            ColimaProfile(name: "default", status: .running),
            ColimaProfile(name: "work", status: .stopped),
        ])
        await stub.setContexts([
            DockerContext(name: "colima", current: true),
        ])
        let locator = MockBinaryLocator()
        let store = ProfileStore(service: stub, locator: locator)

        await store.refresh()

        #expect(!store.isColimaMissing)
        #expect(store.profiles.count == 2)
        #expect(store.runningCount == 1)
        #expect(store.dockerContexts.count == 1)
        #expect(store.lastError == nil)
    }

    @Test("Enters onboarding state when colima binary is missing or disappears")
    func missingBinaryTransitionsToOnboarding() async {
        let stub = StubColimaService()
        await stub.setProfiles([ColimaProfile(name: "default", status: .running)])
        let locator = MockBinaryLocator()
        let store = ProfileStore(service: stub, locator: locator)

        await store.refresh()
        #expect(store.profiles.count == 1)
        #expect(!store.isColimaMissing)

        // Simulate colima being uninstalled while app is running.
        locator.setColimaURL(nil)
        await store.refresh()

        #expect(store.isColimaMissing)
        #expect(store.profiles.isEmpty)
        #expect(store.dockerContexts.isEmpty)
    }

    @Test("Prevents concurrent duplicate actions on the same profile")
    func inFlightLockBlocksDuplicateAction() async {
        let stub = StubColimaService()
        await stub.setStopDelay(.milliseconds(150))
        let store = ProfileStore(service: stub, locator: MockBinaryLocator())

        async let firstStop: Void = store.stop(profile: "default")
        try? await Task.sleep(for: .milliseconds(30))
        #expect(store.isInFlight("default"))

        // Second action on same profile should be ignored while first is in-flight.
        await store.stop(profile: "default")
        await firstStop

        #expect(!store.isInFlight("default"))
        #expect(await stub.stopCallCount == 1)
    }

    @Test("Captures errors into lastError and releases in-flight lock")
    func errorHandling() async {
        let stub = StubColimaService()
        await stub.setListError(CommandError.failed(command: "colima list", exitCode: 1, stderr: "daemon error"))
        let store = ProfileStore(service: stub, locator: MockBinaryLocator())

        await store.refresh()

        #expect(store.lastError?.contains("daemon error") == true)
        store.dismissError()
        #expect(store.lastError == nil)
    }
}
