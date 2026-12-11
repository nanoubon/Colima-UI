import Foundation
import os
@testable import ColimaUI

final class MockBinaryLocator: BinaryLocating, @unchecked Sendable {
    private struct Storage {
        var colimaURL: URL?
        var dockerURL: URL?
    }

    private let lock = OSAllocatedUnfairLock(initialState: Storage())

    init(
        colimaURL: URL? = URL(fileURLWithPath: "/opt/homebrew/bin/colima"),
        dockerURL: URL? = URL(fileURLWithPath: "/opt/homebrew/bin/docker")
    ) {
        lock.withLock { storage in
            storage.colimaURL = colimaURL
            storage.dockerURL = dockerURL
        }
    }

    func setColimaURL(_ url: URL?) {
        lock.withLock { $0.colimaURL = url }
    }

    func setDockerURL(_ url: URL?) {
        lock.withLock { $0.dockerURL = url }
    }

    func locate(_ binary: BinaryKind) -> URL? {
        lock.withLock { storage in
            switch binary {
            case .colima: storage.colimaURL
            case .docker: storage.dockerURL
            }
        }
    }

    func locateAll() -> BinaryResolution {
        lock.withLock { storage in
            BinaryResolution(colima: storage.colimaURL, docker: storage.dockerURL)
        }
    }
}
