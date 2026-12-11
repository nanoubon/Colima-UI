import Foundation
import Testing
@testable import ColimaUI

private final class BundleToken {}

@Suite("Colima Models & Validation")
struct ColimaModelTests {
    private func loadFixture(_ name: String) throws -> String {
        let bundle = Bundle(for: BundleToken.self)
        let components = name.split(separator: ".", maxSplits: 1).map(String.init)
        let url = try #require(
            bundle.url(forResource: components[0], withExtension: components.count > 1 ? components[1] : nil)
        )
        return try String(contentsOf: url, encoding: .utf8)
    }

    @Test("Decodes colima-list.jsonl fixture accurately")
    func decodeColimaListFixture() throws {
        let raw = try loadFixture("colima-list.jsonl")
        let profiles = JSONLinesParser.decodeLines(ColimaProfile.self, from: raw)

        #expect(profiles.count == 3)
        #expect(profiles[0].name == "default")
        #expect(profiles[0].status == .running)
        #expect(profiles[0].cpus == 2)
        #expect(profiles[0].memory == 2_147_483_648)
        #expect(profiles[0].disk == 107_374_182_400)
        #expect(profiles[0].runtime == "docker")
        #expect(profiles[0].dockerContextName == "colima")

        #expect(profiles[1].name == "work")
        #expect(profiles[1].status == .stopped)
        #expect(profiles[1].runtime == "containerd")
        #expect(profiles[1].address == "192.168.106.5")
        #expect(profiles[1].kubernetes == true)
        #expect(profiles[1].dockerContextName == "colima-work")

        #expect(profiles[2].name == "legacy")
        #expect(profiles[2].status == .broken)
    }

    @Test("Skips malformed lines and missing required fields without crashing")
    func defensiveNDJSONParsing() throws {
        let raw = try loadFixture("colima-list-malformed.jsonl")
        let profiles = JSONLinesParser.decodeLines(ColimaProfile.self, from: raw)

        #expect(profiles.count == 3)
        #expect(profiles[0].name == "default")
        #expect(profiles[1].name == "partial")
        #expect(profiles[1].status == .unknown)
        #expect(profiles[1].cpus == 4)
        #expect(profiles[2].name == "k8s")
        #expect(profiles[2].kubernetes == true)
    }

    @Test("Decodes colima-status.json fixture")
    func decodeColimaStatusFixture() throws {
        let raw = try loadFixture("colima-status.json")
        let status = try JSONDecoder().decode(ColimaStatus.self, from: Data(raw.utf8))

        #expect(status.displayName == "colima")
        #expect(status.driver == "macOS Virtualization.Framework")
        #expect(status.arch == "aarch64")
        #expect(status.runtime == "docker")
        #expect(status.mountType == "virtiofs")
        #expect(status.dockerSocket == "unix:///Users/nanodev/.colima/default/docker.sock")
        #expect(status.kubernetes == false)
        #expect(status.cpu == 2)
    }

    @Test("Decodes docker-context-ls.jsonl fixture")
    func decodeDockerContextsFixture() throws {
        let raw = try loadFixture("docker-context-ls.jsonl")
        let contexts = JSONLinesParser.decodeLines(DockerContext.self, from: raw)

        #expect(contexts.count == 3)
        #expect(contexts[0].name == "colima")
        #expect(contexts[0].current == true)
        #expect(contexts[1].name == "default")
        #expect(contexts[1].current == false)
        #expect(contexts[2].name == "desktop-linux")
    }

    @Test("ProfileCreateConfig validates name, bounds, and Rosetta constraints")
    func profileValidationRules() {
        let host = HostCapabilities(cpuCount: 8, memoryGB: 16, isAppleSilicon: true)
        let existing: Set<String> = ["default", "work"]

        // Valid config
        let valid = ProfileCreateConfig(
            name: "dev-01",
            runtime: .docker,
            vmType: .vz,
            arch: .aarch64,
            cpu: 4,
            memoryGB: 8,
            diskGB: 40,
            kubernetes: true,
            rosetta: true,
            networkAddress: true
        )
        #expect(valid.validate(existingNames: existing, host: host).isEmpty)

        // Invalid name, duplicate, out-of-range hardware, Rosetta on QEMU
        let invalidFormat = ProfileCreateConfig(name: "Bad_Name", cpu: 0, memoryGB: 15, diskGB: 5)
        let errors1 = invalidFormat.validate(existingNames: existing, host: host)
        #expect(errors1.contains(.invalidNameFormat))
        #expect(errors1.contains(.invalidCPU(min: 1, max: 8)))
        #expect(errors1.contains(.invalidMemory(min: 1, max: 14)))
        #expect(errors1.contains(.invalidDisk(min: 10)))

        let duplicate = ProfileCreateConfig(name: "work", vmType: .qemu, rosetta: true)
        let errors2 = duplicate.validate(existingNames: existing, host: host)
        #expect(errors2.contains(.duplicateName("work")))
        #expect(errors2.contains(.rosettaRequiresVZ))

        let intelHost = HostCapabilities(cpuCount: 8, memoryGB: 16, isAppleSilicon: false)
        let rosettaOnIntel = ProfileCreateConfig(name: "x86-test", vmType: .vz, rosetta: true)
        #expect(rosettaOnIntel.validate(existingNames: [], host: intelHost).contains(.rosettaRequiresAppleSilicon))
    }

    @Test("ProfileCreateConfig builds expected CLI arguments and preview")
    func profileBuildArguments() {
        let config = ProfileCreateConfig(
            name: "ml-dev",
            runtime: .containerd,
            vmType: .vz,
            arch: .aarch64,
            cpu: 4,
            memoryGB: 8,
            diskGB: 80,
            kubernetes: true,
            rosetta: true,
            networkAddress: false
        )

        #expect(config.buildArguments() == [
            "start", "ml-dev",
            "--runtime", "containerd",
            "--vm-type", "vz",
            "--arch", "aarch64",
            "--cpu", "4",
            "--memory", "8",
            "--disk", "80",
            "--kubernetes",
            "--vz-rosetta",
        ])
        #expect(config.commandPreview().hasPrefix("colima start ml-dev --runtime containerd"))
    }
}
