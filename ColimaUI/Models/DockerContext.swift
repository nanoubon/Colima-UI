import Foundation

/// Represents an entry returned by `docker context ls --format json`.
struct DockerContext: Identifiable, Equatable, Hashable, Sendable, Decodable {
    var id: String { name }

    let name: String
    let description: String?
    let dockerEndpoint: String?
    let current: Bool
    let error: String?

    private enum CodingKeys: String, CodingKey {
        case name = "Name"
        case description = "Description"
        case dockerEndpoint = "DockerEndpoint"
        case current = "Current"
        case error = "Error"
    }

    init(
        name: String,
        description: String? = nil,
        dockerEndpoint: String? = nil,
        current: Bool = false,
        error: String? = nil
    ) {
        self.name = name
        self.description = description
        self.dockerEndpoint = dockerEndpoint
        self.current = current
        self.error = error
    }

    init(from decoder: Decoder) throws {
        let container = try decoder.container(keyedBy: CodingKeys.self)
        let decodedName = try container.decode(String.self, forKey: .name)
        let trimmed = decodedName.trimmingCharacters(in: .whitespacesAndNewlines)
        guard !trimmed.isEmpty else {
            throw DecodingError.dataCorruptedError(
                forKey: .name,
                in: container,
                debugDescription: "DockerContext Name must not be empty."
            )
        }

        self.name = trimmed
        self.description = try container.decodeIfPresent(String.self, forKey: .description)
        self.dockerEndpoint = try container.decodeIfPresent(String.self, forKey: .dockerEndpoint)
        self.current = (try? container.decodeIfPresent(Bool.self, forKey: .current)) ?? false
        self.error = try container.decodeIfPresent(String.self, forKey: .error)
    }
}
