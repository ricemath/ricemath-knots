import Foundation
import RiceMathKnots
import XCTest

/// Replay of the repository data, as the Java replay does: each result equals the stored result exactly.
final class ReplayTests: XCTestCase {
    static let replayed: Set<String> = [
        "alexander_polynomial", "conway_polynomial", "kauffman_bracket", "jones_polynomial", "knot_determinant",
        "is_tricolorable", "is_alternating", "is_plus_adequate", "is_minus_adequate", "component_count",
        "seifert_circle_count", "all_a_state_circles", "all_b_state_circles", "braid_index_lower_bound",
        "kink_count", "writhe", "arf_invariant", "linking_number", "mirror", "homfly_polynomial",
        "fox_coloring_count", "fox_coloring_count_mod", "remove_kinks", "braid_closure", "exponent_sum",
        "is_trivial_braid", "handle_reduce", "braids_equal", "sigma_compare",
    ]

    static func pd(_ text: String) -> PdCode {
        if text == "-" { return PdCode(crossings: []) }
        return PdCode(crossings: text.split(separator: ";").map { $0.split(separator: ",").map { Int($0)! } })
    }

    static func braid(_ text: String) -> Braid {
        let parts = text.components(separatedBy: ":")
        let letters = parts.count > 1 && !parts[1].isEmpty ? parts[1].split(separator: ",").map { Int($0)! } : []
        return Braid(strands: Int(parts[0])!, letters: letters)
    }

    static func laurent(_ p: Laurent) -> String {
        p.coeffs.isEmpty ? "" : "\(p.low)" + p.coeffs.map { ";\($0)" }.joined()
    }

    static func pdText(_ p: PdCode) -> String {
        "\(p.crossings.count)" + zip(p.crossings, p.signs).map { c, s in c.map { ";\($0)" }.joined() + ";\(s)" }.joined()
    }

    static func homfly(_ p: Poly2) -> String {
        var vlo = 64, vhi = -1, zlo = 32, zhi = -1
        for a in 0..<64 {
            for b in 0..<32 where p.coeffs[a][b] != 0 {
                vlo = min(vlo, a); vhi = max(vhi, a); zlo = min(zlo, b); zhi = max(zhi, b)
            }
        }
        if vhi < 0 { return "0;0;1;1;0" }
        var s = "\(vlo - 32);\(zlo - 12);\(vhi - vlo + 1);\(zhi - zlo + 1)"
        for a in vlo...vhi { for b in zlo...zhi { s += ";\(p.coeffs[a][b])" } }
        return s
    }

    static func bool(_ v: Bool) -> String { v ? "1" : "0" }

    static func run(_ fn: String, _ row: [String]) throws -> String? {
        let pdText = row[2], braidText = row[3]
        let ints = row[4] == "-" ? [] : row[4].components(separatedBy: ";")
        switch fn {
        case "alexander_polynomial": return laurent(try alexanderPolynomial(pd(pdText)))
        case "conway_polynomial": return laurent(try conwayPolynomial(pd(pdText)))
        case "kauffman_bracket": return laurent(try kauffmanBracket(pd(pdText)))
        case "jones_polynomial": return laurent(try jonesPolynomial(pd(pdText)))
        case "knot_determinant": return "\(try knotDeterminant(pd(pdText)))"
        case "is_tricolorable": return bool(try isTricolorable(pd(pdText)))
        case "is_alternating": return bool(try isAlternating(pd(pdText)))
        case "is_plus_adequate": return bool(try isPlusAdequate(pd(pdText)))
        case "is_minus_adequate": return bool(try isMinusAdequate(pd(pdText)))
        case "component_count": return "\(try componentCount(pd(pdText)))"
        case "seifert_circle_count": return "\(try seifertCircleCount(pd(pdText)))"
        case "all_a_state_circles": return "\(try allAStateCircles(pd(pdText)))"
        case "all_b_state_circles": return "\(try allBStateCircles(pd(pdText)))"
        case "braid_index_lower_bound": return "\(try braidIndexLowerBound(pd(pdText)))"
        case "kink_count": return "\(try kinkCount(pd(pdText)))"
        case "writhe": return "\(try writhe(pd(pdText)))"
        case "arf_invariant": return "\(try arfInvariant(pd(pdText)))"
        case "linking_number": return "\(try linkingNumber(pd(pdText), Int(ints[0])!, Int(ints[1])!))"
        case "mirror": return pdText(try mirror(pd(pdText)))
        case "homfly_polynomial": return homfly(try homflyPolynomial(pd(pdText)))
        case "fox_coloring_count":
            return "\(try foxColoringCount(pd(pdText), p: UInt32(ints[0])!))"
        case "fox_coloring_count_mod":
            return "\(try foxColoringCountMod(pd(pdText), n: UInt32(ints[0])!))"
        case "remove_kinks":
            let r = try removeKinks(pd(pdText))
            return pdText(r.diagram) + ";\(r.circles)"
        case "braid_closure": return pdText(try braidClosure(braid(braidText)))
        case "exponent_sum": return "\(try exponentSum(braid(braidText)))"
        case "is_trivial_braid": return bool(try isTrivialBraid(braid(braidText)))
        case "handle_reduce":
            let b = try handleReduce(braid(braidText))
            return "\(b.strands)" + b.letters.map { ";\($0)" }.joined()
        case "braids_equal":
            let two = braidText.components(separatedBy: "|")
            return bool(try braidsEqual(braid(two[0]), braid(two[1])))
        case "sigma_compare":
            let two = braidText.components(separatedBy: "|")
            return "\(try sigmaCompare(braid(two[0]), braid(two[1])))"
        default: return nil
        }
    }

    static func replayFile(_ url: URL, _ counts: inout (rows: Int, errors: Int)) throws -> [String] {
        var failures: [String] = []
        let text = try String(contentsOf: url, encoding: .utf8)
        for line in text.components(separatedBy: "\n") {
            if line.hasPrefix("#") || line.hasPrefix("function\t") || line.allSatisfy(\.isWhitespace) { continue }
            let row = line.components(separatedBy: "\t")
            let fn = row[0], error = row[5]
            let got: String
            do {
                guard let value = try run(fn, row) else { continue }
                if error != "-" {
                    failures.append("\(fn) \(row[1]): expected error \(error), got \(value)")
                    continue
                }
                got = value
            } catch let e as KnotsError {
                let want = e.kind == .noValue ? "NoValue" : "InvalidInput:\(e.field)"
                if want != error { failures.append("\(fn) \(row[1]): expected \(error), got \(want)") }
                counts.errors += 1
                counts.rows += 1
                continue
            }
            counts.rows += 1
            if got != row[6] { failures.append("\(fn) \(row[1]): expected \(row[6]), got \(got)") }
        }
        return failures
    }

    func testReplayOfTheRepositoryData() throws {
        var counts = (rows: 0, errors: 0)
        var failures = try Self.replayFile(repoRoot.appendingPathComponent("tests/fixtures/exact.tsv"), &counts)
        let dir = repoRoot.appendingPathComponent("tests/data")
        let files = try FileManager.default.contentsOfDirectory(atPath: dir.path).filter { $0.hasSuffix(".tsv") }.sorted()
        XCTAssertFalse(files.isEmpty, "no data file in tests/data")
        for file in files { failures += try Self.replayFile(dir.appendingPathComponent(file), &counts) }
        print("replay rows: \(counts.rows), error rows: \(counts.errors)")
        XCTAssertGreaterThanOrEqual(counts.rows, 1000, "too few rows replayed")
        XCTAssertGreaterThan(counts.errors, 0, "no error row replayed")
        XCTAssertTrue(failures.isEmpty, failures.prefix(20).joined(separator: "\n") + "\n\(failures.count) failures")
        let table = try readText("swift/not-in-this-package.tsv")
        let names = try CoverageTests.headerFunctions().filter { !Self.replayed.contains($0) && !table.contains($0) }
        print("no replay data for: \(names.joined(separator: ", ")); the data of the repository has no row for these functions")
    }
}
