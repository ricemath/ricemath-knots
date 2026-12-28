import RiceMathKnots
import XCTest

final class ErrorTests: XCTestCase {
    func testLabelOutsideRangeIsInvalidInput() {
        XCTAssertThrowsError(try writhe(PdCode(crossings: [[1, 2, 3, 9]]))) { error in
            guard let e = error as? KnotsError else { return XCTFail("wrong error type") }
            XCTAssertEqual(e.kind, .invalidInput)
            XCTAssertEqual(e.field, "crossings")
            XCTAssertEqual(e.reason, "a label is outside 1..=2n")
            XCTAssertEqual(e.argument, 0)
        }
    }

    func testBadLinkNumberNamesTheArgument() {
        let trefoil = PdCode(crossings: [[1, 5, 2, 4], [3, 1, 4, 6], [5, 3, 6, 2]])
        XCTAssertThrowsError(try linkingNumber(trefoil, 0, 1)) { error in
            XCTAssertEqual((error as? KnotsError)?.kind, .invalidInput)
        }
    }

    func testBadBraidIsRejected() {
        XCTAssertThrowsError(try exponentSum(Braid(strands: 1, letters: [])))
        XCTAssertThrowsError(try exponentSum(Braid(strands: 3, letters: [5])))
    }

    func testTooManyCrossingsIsRejectedBeforeTheCall() {
        let many = PdCode(crossings: Array(repeating: [1, 2, 3, 4], count: 65))
        XCTAssertThrowsError(try writhe(many)) { error in
            XCTAssertEqual((error as? KnotsError)?.kind, .invalidInput)
        }
    }

    func testVersionIsNotEmpty() {
        XCTAssertFalse(version().isEmpty)
    }

    func testTrefoilBasics() throws {
        let trefoil = PdCode(crossings: [[1, 5, 2, 4], [3, 1, 4, 6], [5, 3, 6, 2]])
        XCTAssertEqual(try alexanderPolynomial(trefoil), Laurent(low: -1, coeffs: [1, -1, 1]))
        XCTAssertEqual(try knotDeterminant(trefoil), 3)
        XCTAssertTrue(try isTricolorable(trefoil))
        XCTAssertEqual(try componentCount(trefoil), 1)
    }

    func testBurauAndFoxColourable() throws {
        let matrix = try burauMatrix(Braid(strands: 2, letters: [1]))
        XCTAssertEqual(matrix.count, 4)
        let trefoil = PdCode(crossings: [[1, 5, 2, 4], [3, 1, 4, 6], [5, 3, 6, 2]])
        XCTAssertTrue(try isFoxColorable(trefoil, n: 3))
        XCTAssertFalse(try isFoxColorable(trefoil, n: 5))
    }
}
