import Foundation
import XCTest

final class CoverageTests: XCTestCase {
    /// Names of the C functions in the header, read when the test runs.
    static func headerFunctions() throws -> [String] {
        let header = try readText("capi/include/ricemath_knots.h")
        let regex = try NSRegularExpression(pattern: #"^[A-Za-z0-9_ \*]*?\brm_knots_([a-z0-9_]+)\("#, options: [.anchorsMatchLines])
        let range = NSRange(header.startIndex..., in: header)
        return regex.matches(in: header, range: range).compactMap { match in
            Range(match.range(at: 1), in: header).map { String(header[$0]) }
        }
    }

    func testEveryHeaderFunctionHasACallOrALine() throws {
        let names = try Self.headerFunctions()
        XCTAssertFalse(names.isEmpty, "no function name was found in the C headers")
        let wrapper = try readText("swift/Sources/RiceMathKnots/Knots.swift")
        let table = try readText("swift/not-in-this-package.tsv")
        var left: [String: String] = [:]
        for line in table.split(separator: "\n") where !line.hasPrefix("#") {
            let cells = line.split(separator: "\t", omittingEmptySubsequences: false)
            XCTAssertEqual(cells.count, 2, "bad line in not-in-this-package.tsv: \(line)")
            XCTAssertFalse(cells.count == 2 && cells[1].isEmpty, "no reason for \(cells[0])")
            left[String(cells[0])] = cells.count > 1 ? String(cells[1]) : ""
        }
        var missing: [String] = []
        for name in names where !wrapper.contains("rm_knots_\(name)(") && left[name] == nil {
            missing.append(name)
        }
        XCTAssertTrue(missing.isEmpty, "functions with no Swift call and no line in not-in-this-package.tsv: \(missing)")
        for name in left.keys where !names.contains(name) {
            XCTFail("not-in-this-package.tsv names \(name), which is not in the C headers")
        }
    }

    func testPageNamesEveryFunction() throws {
        let names = try Self.headerFunctions()
        let page = try readText("swift/README.md")
        let table = try readText("swift/not-in-this-package.tsv")
        var missing: [String] = []
        for name in names where !page.contains("### \(name)") && !page.contains("### error_kind and error_kind_name")
            || (!page.contains("### \(name)") && !table.contains(name)) {
            missing.append(name)
        }
        XCTAssertTrue(missing.isEmpty, "functions with no section on the page: \(missing)")
    }
}
