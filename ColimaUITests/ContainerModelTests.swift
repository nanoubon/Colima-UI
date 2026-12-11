import Foundation
import Testing
@testable import ColimaUI

private final class BundleToken {}

@Suite("Container & Image Models")
struct ContainerModelTests {
    private func loadFixture(_ name: String) throws -> String {
        let bundle = Bundle(for: BundleToken.self)
        let components = name.split(separator: ".", maxSplits: 1).map(String.init)
        let url = try #require(
            bundle.url(forResource: components[0], withExtension: components.count > 1 ? components[1] : nil)
        )
        return try String(contentsOf: url, encoding: .utf8)
    }

    @Test("Decodes docker-ps.jsonl with comma-separated and dict labels plus published ports")
    func decodeDockerPSFixture() throws {
        let raw = try loadFixture("docker-ps.jsonl")
        let containers = JSONLinesParser.decodeLines(Container.self, from: raw)

        #expect(containers.count == 4)

        let web = containers[0]
        #expect(web.id == "a1b2c3d4e5f6")
        #expect(web.displayName == "web")
        #expect(web.state == .running)
        #expect(web.isRunning)
        #expect(!web.isPaused)
        #expect(web.composeProject == "webapp")
        #expect(web.labels["com.docker.compose.service"] == "web")
        #expect(web.publishedPorts.count == 2)
        #expect(web.publishedPorts[0].hostIP == "0.0.0.0")
        #expect(web.publishedPorts[0].hostPort == 8080)
        #expect(web.publishedPorts[0].containerPort == 80)
        #expect(web.publishedPorts[0].proto == "tcp")
        #expect(web.publishedPorts[0].browserURL == URL(string: "http://localhost:8080"))
        #expect(web.publishedPorts[0].label == "8080:80")

        let db = containers[1]
        #expect(db.displayName == "db")
        #expect(db.state == .paused)
        #expect(db.isPaused)
        #expect(db.publishedPorts.count == 1)
        #expect(db.publishedPorts[0].hostIP == "127.0.0.1")
        #expect(db.publishedPorts[0].hostPort == 5432)

        let redis = containers[2]
        #expect(redis.state == .exited)
        #expect(redis.composeProject == nil)
        #expect(redis.publishedPorts.isEmpty)

        let worker = containers[3]
        #expect(worker.state == .running)
        #expect(worker.composeProject == "jobs")
        #expect(worker.labels["env"] == "staging")
    }

    @Test("ContainerState decodes case-insensitively and handles unknown values")
    func containerStateDecoding() throws {
        let inputs = [
            (#""Running""#, ContainerState.running),
            (#""EXITED""#, ContainerState.exited),
            (#""Paused""#, ContainerState.paused),
            (#""created""#, ContainerState.created),
            (#""restarting""#, ContainerState.restarting),
            (#""removing""#, ContainerState.removing),
            (#""dead""#, ContainerState.dead),
            (#""weird-state""#, ContainerState.unknown),
        ]
        for (json, expected) in inputs {
            let decoded = try JSONDecoder().decode(ContainerState.self, from: Data(json.utf8))
            #expect(decoded == expected)
        }
    }

    @Test("Defensive NDJSON skips malformed container lines without crashing")
    func defensiveContainerDecoding() {
        let input = """
        not json at all
        {"ID":"","Names":"empty-id"}
        {"ID":"abc123","Names":"/partial"}
        """
        let containers = JSONLinesParser.decodeLines(Container.self, from: input)
        #expect(containers.count == 1)
        #expect(containers[0].id == "abc123")
        #expect(containers[0].displayName == "partial")
        #expect(containers[0].state == .unknown)
        #expect(containers[0].labels.isEmpty)
    }

    @Test("Decodes docker-stats.jsonl including ID and Container fallback keys")
    func decodeDockerStatsFixture() throws {
        let raw = try loadFixture("docker-stats.jsonl")
        let stats = JSONLinesParser.decodeLines(ContainerStats.self, from: raw)

        #expect(stats.count == 2)
        #expect(stats[0].id == "a1b2c3d4e5f6")
        #expect(stats[0].name == "web")
        #expect(stats[0].cpuPercent == 1.25)
        #expect(stats[0].memPercent == 0.62)
        #expect(stats[0].memUsageBytes == Int64((24.5 * 1024 * 1024).rounded()))
        #expect(stats[0].memLimitBytes == Int64((3.84 * 1024 * 1024 * 1024).rounded()))
        #expect(stats[0].netIO == "12.4kB / 4.2kB")
        #expect(stats[0].pids == "4")

        #expect(stats[1].id == "f6e5d4c3b2a1")
        #expect(stats[1].cpuPercent == 0.15)
    }

    @Test("Parses docker-inspect.json and flags secret env vars")
    func parseContainerInspectFixture() throws {
        let raw = try loadFixture("docker-inspect.json")
        let info = try ContainerInspectInfo.parse(fromJSON: raw)

        #expect(info.id.hasPrefix("a1b2c3d4e5f6"))
        #expect(info.name == "web")
        #expect(info.image == "nginx:1.25-alpine")
        #expect(info.labels["com.docker.compose.project"] == "webapp")

        let envByKey = Dictionary(uniqueKeysWithValues: info.env.map { ($0.key, $0) })
        #expect(envByKey["PATH"]?.isSecret == false)
        #expect(envByKey["APP_ENV"]?.isSecret == false)
        #expect(envByKey["DB_PASSWORD"]?.isSecret == true)
        #expect(envByKey["API_TOKEN"]?.isSecret == true)
        #expect(envByKey["WEBHOOK_SECRET"]?.isSecret == true)
        #expect(envByKey["SIGNING_KEY"]?.isSecret == true)

        for key in ["DB_PASS", "MYSQL_PWD", "AWS_CREDENTIALS", "BASIC_AUTH", "PGPASSFILE"] {
            #expect(ContainerEnvVar(key: key, value: "x").isSecret, "\(key)")
        }
        #expect(ContainerEnvVar(key: "PWD", value: "/app").isSecret == false)
        #expect(ContainerEnvVar(key: "DATABASE_URL", value: "postgres://app:s3cr3t@db:5432/app").isSecret)
        #expect(ContainerEnvVar(key: "HOMEPAGE", value: "https://example.com/a:b@c").isSecret == false)
        #expect(ContainerEnvVar(key: "UPSTREAM", value: "https://example.com/path").isSecret == false)

        #expect(info.mounts.count == 2)
        #expect(info.mounts[0].readOnly == true)
        #expect(info.mounts[1].readOnly == false)

        #expect(info.ports == ["443/tcp", "0.0.0.0:8080->80/tcp"])
        #expect(info.networks.count == 1)
        #expect(info.networks[0].name == "webapp_default")
        #expect(info.networks[0].ipAddress == "172.18.0.3")
    }

    @Test("ContainerInspectInfo.parse throws on empty array or invalid JSON")
    func containerInspectInvalid() {
        #expect(throws: Error.self) {
            _ = try ContainerInspectInfo.parse(fromJSON: "[]")
        }
        #expect(throws: Error.self) {
            _ = try ContainerInspectInfo.parse(fromJSON: "")
        }
    }

    @Test("RunContainerConfig validates inputs and builds docker run arguments")
    func runContainerConfigValidationAndArgs() {
        let invalid = RunContainerConfig(
            image: "   ",
            name: "bad name!",
            portMappings: [PortMappingEntry(hostPort: "99999", containerPort: "80")],
            envVars: [EnvVarEntry(key: "BAD=KEY", value: "1")],
            volumeMounts: [VolumeMountEntry(hostPath: "/tmp", containerPath: "")],
            restartPolicy: .always,
            autoRemove: true,
            detached: true
        )
        let errors = invalid.validate()
        #expect(errors.count == 6)

        let valid = RunContainerConfig(
            image: "nginx:1.25-alpine",
            name: "my-web",
            portMappings: [PortMappingEntry(hostPort: "8080", containerPort: "80")],
            envVars: [EnvVarEntry(key: "ENV", value: "prod")],
            volumeMounts: [VolumeMountEntry(hostPath: "/tmp/html", containerPath: "/usr/share/nginx/html", readOnly: true)],
            restartPolicy: .unlessStopped,
            autoRemove: false,
            detached: true
        )
        #expect(valid.validate().isEmpty)
        #expect(valid.buildRunArguments() == [
            "run", "-d",
            "--name", "my-web",
            "-p", "8080:80",
            "-e", "ENV=prod",
            "-v", "/tmp/html:/usr/share/nginx/html:ro",
            "--restart", "unless-stopped",
            "nginx:1.25-alpine",
        ])
        #expect(valid.commandPreview(context: "colima") == "docker --context colima run -d --name my-web -p 8080:80 -e ENV=prod -v /tmp/html:/usr/share/nginx/html:ro --restart unless-stopped nginx:1.25-alpine")
    }

    @Test("Decodes docker-images.jsonl, docker-history.jsonl, and docker-system-df.jsonl")
    func decodeImageFixtures() throws {
        let imagesRaw = try loadFixture("docker-images.jsonl")
        let images = JSONLinesParser.decodeLines(DockerImage.self, from: imagesRaw)
        #expect(images.count == 3)
        #expect(images[0].shortID == "aaa111222333")
        #expect(images[0].displayReference == "nginx:1.25-alpine")
        #expect(!images[0].isDangling)
        #expect(!images[0].inUse)
        #expect(images[2].isDangling)
        #expect(images[2].displayReference == "ccc111222333")

        let historyRaw = try loadFixture("docker-history.jsonl")
        let history = JSONLinesParser.decodeLines(ImageHistoryLayer.self, from: historyRaw)
        #expect(history.count == 3)
        #expect(history[1].id == "<missing>")
        #expect(history[2].size == "42.6MB")

        let dfRaw = try loadFixture("docker-system-df.jsonl")
        let dfRows = JSONLinesParser.decodeLines(SystemDiskUsage.self, from: dfRaw)
        #expect(dfRows.count == 4)
        #expect(dfRows[0].id == "Images")
        #expect(dfRows[0].size == "294.8MB")
    }

    @Test("removalReference never targets a bare repo or a multi-tag ID")
    func imageRemovalReference() {
        let tagged = DockerImage(id: "sha256:aaa", repository: "postgres", tag: "16", size: "", createdSince: "")
        let digestOnly = DockerImage(id: "sha256:bbb", repository: "foo", tag: "<none>", size: "", createdSince: "")
        let dangling = DockerImage(id: "sha256:ccc", repository: "<none>", tag: "<none>", size: "", createdSince: "")
        #expect(tagged.removalReference == "postgres:16")
        #expect(digestOnly.removalReference == "sha256:bbb")
        #expect(dangling.removalReference == "sha256:ccc")
    }

    @Test("ImageInspectInfo parses array JSON and handles null config fields")
    func parseImageInspect() throws {
        let json = """
        [
          {
            "Id": "sha256:123456",
            "Architecture": "arm64",
            "Os": "linux",
            "Created": "2026-12-01T00:00:00Z",
            "Config": {
              "Env": ["PATH=/bin"],
              "Entrypoint": null,
              "Cmd": ["nginx", "-g", "daemon off;"],
              "ExposedPorts": { "80/tcp": {}, "443/tcp": {} }
            }
          }
        ]
        """
        let info = try ImageInspectInfo.parse(fromJSON: json)
        #expect(info.id == "sha256:123456")
        #expect(info.architecture == "arm64")
        #expect(info.os == "linux")
        #expect(info.entrypoint.isEmpty)
        #expect(info.cmd == ["nginx", "-g", "daemon off;"])
        #expect(info.exposedPorts == ["443/tcp", "80/tcp"])
    }

    @Test("PullProgress parses docker-pull.txt stream accurately")
    func pullProgressParsing() throws {
        let raw = try loadFixture("docker-pull.txt")
        let lines = raw.components(separatedBy: .newlines)

        var progress = PullProgress()
        #expect(progress.overallFraction == nil)

        var sawMidFraction = false
        for line in lines {
            progress.ingest(line: line)
            if let fraction = progress.overallFraction, fraction > 0, fraction < 1 {
                sawMidFraction = true
            }
        }

        #expect(sawMidFraction)
        #expect(progress.layers.count == 3)
        #expect(progress.layers["a2abf6c4d29d"]?.isComplete == true)
        #expect(progress.layers["1c4c57921f99"]?.isComplete == true)
        #expect(progress.layers["8b9b701d9e0a"]?.isComplete == true)
        #expect(progress.overallFraction == 1.0)
        #expect(progress.lastLine == "Status: Downloaded newer image for nginx:1.25-alpine")
    }

    @Test("ImageTagValidator validates repo[:tag] references")
    func imageTagValidation() {
        #expect(ImageTagValidator.isValid("nginx"))
        #expect(ImageTagValidator.isValid("nginx:latest"))
        #expect(ImageTagValidator.isValid("library/nginx:1.25-alpine"))
        #expect(ImageTagValidator.isValid("ghcr.io/owner/app_web:v1.0.0"))
        #expect(ImageTagValidator.isValid("localhost:5000/my-image:dev"))
        #expect(ImageTagValidator.isValid("localhost:5000/my-image"))

        #expect(!ImageTagValidator.isValid(""))
        #expect(!ImageTagValidator.isValid("   "))
        #expect(!ImageTagValidator.isValid("nginx:"))
        #expect(!ImageTagValidator.isValid(":latest"))
        #expect(!ImageTagValidator.isValid("Nginx:latest"))
        #expect(!ImageTagValidator.isValid("my image:latest"))
        #expect(!ImageTagValidator.isValid("nginx:latest:extra"))
        #expect(!ImageTagValidator.isValid("nginx:.badtag"))
    }
}
