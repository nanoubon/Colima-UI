import Foundation
import os
@testable import ColimaUI

final class MockRunner: CommandRunner, @unchecked Sendable {
    struct Invocation: Equatable, Sendable {
        let executable: URL
        let arguments: [String]
        let timeout: TimeInterval?
    }

    typealias RunHandler = @Sendable (Invocation) async throws -> String
    typealias StreamHandler = @Sendable (URL, [String]) -> AsyncThrowingStream<String, Error>

    private struct Storage {
        var invocations: [Invocation] = []
        var runHandler: RunHandler = { _ in "" }
        var streamHandler: StreamHandler = { _, _ in
            AsyncThrowingStream { $0.finish() }
        }
    }

    private let lock = OSAllocatedUnfairLock(initialState: Storage())

    var invocations: [Invocation] {
        lock.withLock { $0.invocations }
    }

    func setRunHandler(_ handler: @escaping RunHandler) {
        lock.withLock { $0.runHandler = handler }
    }

    func setStreamHandler(_ handler: @escaping StreamHandler) {
        lock.withLock { $0.streamHandler = handler }
    }

    func run(_ executable: URL, arguments: [String], timeout: TimeInterval?) async throws -> String {
        let invocation = Invocation(executable: executable, arguments: arguments, timeout: timeout)
        let handler = lock.withLock { storage -> RunHandler in
            storage.invocations.append(invocation)
            return storage.runHandler
        }
        return try await handler(invocation)
    }

    func stream(_ executable: URL, arguments: [String]) -> AsyncThrowingStream<String, Error> {
        let invocation = Invocation(executable: executable, arguments: arguments, timeout: nil)
        let handler = lock.withLock { storage -> StreamHandler in
            storage.invocations.append(invocation)
            return storage.streamHandler
        }
        return handler(executable, arguments)
    }
}
