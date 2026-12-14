// swift-tools-version: 5.9
import PackageDescription

let package = Package(
    name: "SekretsFFI",
    platforms: [
        .iOS(.v16),
    ],
    products: [
        .library(
            name: "SekretsFFI",
            targets: ["SekretsFFI"]
        ),
    ],
    targets: [
        .binaryTarget(
            name: "sekrets_ffiFFI",
            path: "Frameworks/SekretsFFI.xcframework"
        ),
        .target(
            name: "SekretsFFI",
            dependencies: ["sekrets_ffiFFI"],
            path: "Packages/SekretsFFI/Sources"
        ),
    ]
)
