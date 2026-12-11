import Foundation
import OSLog

/// Decodes newline-delimited JSON (NDJSON) defensively, skipping blank or malformed lines.
enum JSONLinesParser {
    static func decodeLines<T: Decodable>(
        _ type: T.Type,
        from output: String,
        decoder: JSONDecoder = JSONDecoder()
    ) -> [T] {
        var results: [T] = []
        let lines = output.components(separatedBy: .newlines)

        for (index, rawLine) in lines.enumerated() {
            let line = rawLine.trimmingCharacters(in: .whitespacesAndNewlines)
            guard !line.isEmpty else { continue }

            let data = Data(line.utf8)
            do {
                let decoded = try decoder.decode(T.self, from: data)
                results.append(decoded)
            } catch {
                AppLogger.parsing.warning(
                    "Skipping malformed JSON line \(index + 1) for \(String(describing: T.self), privacy: .public): \(error.localizedDescription, privacy: .public)"
                )
            }
        }

        return results
    }
}
