// swift-tools-version: 6.0
import PackageDescription

let package = Package(
    name: "RiceMathKnots",
    products: [
        .library(name: "RiceMathKnots", targets: ["RiceMathKnots"]),
        .executable(name: "RiceMathKnotsExample", targets: ["RiceMathKnotsExample"]),
    ],
    targets: [
        .systemLibrary(name: "CRiceMathKnots", path: "Sources/CRiceMathKnots"),
        .target(name: "RiceMathKnots", dependencies: ["CRiceMathKnots"]),
        .executableTarget(name: "RiceMathKnotsExample", dependencies: ["RiceMathKnots"]),
        .testTarget(
            name: "RiceMathKnotsTests",
            dependencies: ["RiceMathKnots", "CRiceMathKnots"],
            path: "tests/RiceMathKnotsTests"
        ),
    ],
    swiftLanguageModes: [.v6]
)
