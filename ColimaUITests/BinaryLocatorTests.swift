import Foundation
import Testing
@testable import ColimaUI

@Suite("BinaryLocator")
struct BinaryLocatorTests {
    @Test("Prefers /opt/homebrew/bin before /usr/local/bin")
    func homebrewPrecedence() {
        let executablePaths: Set<String> = [
            "/opt/homebrew/bin/colima",
            "/usr/local/bin/colima",
        ]
        let locator = BinaryLocator(
            overrideProvider: { _ in nil },
            searchDirectories: ["/opt/homebrew/bin", "/usr/local/bin"],
            isExecutable: { executablePaths.contains($0) }
        )

        #expect(locator.locate(.colima)?.path == "/opt/homebrew/bin/colima")
    }

    @Test("Falls back to /usr/local/bin when missing from Homebrew")
    func fallsBackToUsrLocal() {
        let executablePaths: Set<String> = [
            "/usr/local/bin/docker",
        ]
        let locator = BinaryLocator(
            overrideProvider: { _ in nil },
            searchDirectories: ["/opt/homebrew/bin", "/usr/local/bin"],
            isExecutable: { executablePaths.contains($0) }
        )

        #expect(locator.locate(.docker)?.path == "/usr/local/bin/docker")
        #expect(locator.locate(.colima) == nil)
    }

    @Test("Uses valid user override before default directories")
    func overrideTakesPrecedence() {
        let executablePaths: Set<String> = [
            "/custom/bin/colima",
            "/opt/homebrew/bin/colima",
        ]
        let locator = BinaryLocator(
            overrideProvider: { kind in
                kind == .colima ? "  /custom/bin/colima  " : nil
            },
            searchDirectories: ["/opt/homebrew/bin", "/usr/local/bin"],
            isExecutable: { executablePaths.contains($0) }
        )

        #expect(locator.locate(.colima)?.path == "/custom/bin/colima")
    }

    @Test("Ignores non-executable override and falls back to search directories")
    func invalidOverrideFallsBack() {
        let executablePaths: Set<String> = [
            "/opt/homebrew/bin/colima",
        ]
        let locator = BinaryLocator(
            overrideProvider: { kind in
                kind == .colima ? "/does/not/exist/colima" : nil
            },
            searchDirectories: ["/opt/homebrew/bin", "/usr/local/bin"],
            isExecutable: { executablePaths.contains($0) }
        )

        #expect(locator.locate(.colima)?.path == "/opt/homebrew/bin/colima")
    }

    @Test("locateAll reflects available and missing binaries")
    func locateAllResolution() {
        let executablePaths: Set<String> = ["/opt/homebrew/bin/colima"]
        let locator = BinaryLocator(
            overrideProvider: { _ in nil },
            searchDirectories: ["/opt/homebrew/bin", "/usr/local/bin"],
            isExecutable: { executablePaths.contains($0) }
        )

        let resolution = locator.locateAll()
        #expect(resolution.isColimaAvailable)
        #expect(!resolution.isDockerAvailable)
    }
}
