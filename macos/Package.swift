// swift-tools-version: 5.9
import Foundation
import PackageDescription

let packageDir = URL(fileURLWithPath: #filePath).deletingLastPathComponent()
let xcframeworkRelPath = "Artifacts/LabelPlusSDKCore.xcframework"
let xcframeworkURL = packageDir.appendingPathComponent(xcframeworkRelPath)
let hasXCFramework = FileManager.default.fileExists(atPath: xcframeworkURL.path)

var targets: [Target] = []
var sdkDependencies: [Target.Dependency] = []
var sdkCxxSettings: [CXXSetting] = []
var sdkLinkerSettings: [LinkerSetting] = [
    .linkedFramework("Foundation"),
]

if hasXCFramework {
    targets.append(
        .binaryTarget(
            name: "LabelPlusSDKCore",
            path: xcframeworkRelPath
        )
    )
    sdkDependencies.append("LabelPlusSDKCore")
} else {
    let sdkRoot = packageDir.deletingLastPathComponent()
    let includeDir = sdkRoot.appendingPathComponent("include").path
    let env = ProcessInfo.processInfo.environment
    let libDir: String = {
        if let override = env["LABELPLUS_SDK_LIB_DIR"], !override.isEmpty {
            return override
        }
        let releaseDir = sdkRoot.appendingPathComponent("target/release")
        if FileManager.default.fileExists(
            atPath: releaseDir.appendingPathComponent("liblabelplus_sdk.a").path
        ) {
            return releaseDir.path
        }
        return sdkRoot.appendingPathComponent("target/debug").path
    }()

    sdkCxxSettings.append(.unsafeFlags(["-I\(includeDir)"]))
    sdkLinkerSettings.append(.unsafeFlags(["-L\(libDir)"]))
    sdkLinkerSettings.append(.linkedLibrary("labelplus_sdk"))
}

targets.append(
    .target(
        name: "LabelPlusSDK",
        dependencies: sdkDependencies,
        path: "Sources/LabelPlusSDK",
        publicHeadersPath: "include",
        cxxSettings: sdkCxxSettings,
        linkerSettings: sdkLinkerSettings
    )
)

let package = Package(
    name: "LabelPlusSDK",
    platforms: [
        .macOS(.v12),
    ],
    products: [
        .library(
            name: "LabelPlusSDK",
            targets: ["LabelPlusSDK"]
        ),
        .library(
            name: "LabelPlusSDKDynamic",
            type: .dynamic,
            targets: ["LabelPlusSDK"]
        ),
    ],
    targets: targets,
    cxxLanguageStandard: .cxx17
)
