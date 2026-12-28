import RiceMathKnots
import XCTest

final class ThreadTests: XCTestCase {
    func testFourThreadsGiveTheSameResults() async throws {
        let trefoil = PdCode(crossings: [[1, 5, 2, 4], [3, 1, 4, 6], [5, 3, 6, 2]])
        let results = try await withThrowingTaskGroup(of: [Int64].self) { group in
            for _ in 0..<4 {
                group.addTask {
                    var last: [Int64] = []
                    for _ in 0..<200 {
                        last = try homflyPolynomial(trefoil).coeffs.flatMap { $0 }.filter { $0 != 0 }
                        _ = try jonesPolynomial(trefoil)
                    }
                    return last
                }
            }
            var all: [[Int64]] = []
            for try await r in group { all.append(r) }
            return all
        }
        XCTAssertEqual(results.count, 4)
        XCTAssertFalse(results[0].isEmpty)
        for r in results { XCTAssertEqual(r, results[0]) }
    }
}
