import OSLog

/// Centralized loggers for Colima UI subsystems.
enum AppLogger {
    private static let subsystem = "com.colimaui.app"

    static let process = Logger(subsystem: subsystem, category: "process")
    static let colima = Logger(subsystem: subsystem, category: "colima")
    static let parsing = Logger(subsystem: subsystem, category: "parsing")
    static let ui = Logger(subsystem: subsystem, category: "ui")
}
