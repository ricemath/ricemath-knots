import CRiceMathKnots

/// The kind of an error that a call gives.
public enum KnotsErrorKind: Int32, Sendable, Equatable {
    /// An input is invalid.
    case invalidInput = 1
    /// There is no result that fits.
    case noValue = 2
    /// A caller pointer is null.
    case nullPointer = 3
    /// A core call panicked.
    case panic = 4
    /// A future error variant.
    case unknownError = 5
}

/// The error of a call, with the fields of the error detail of the library.
public struct KnotsError: Error, Sendable, Equatable, CustomStringConvertible {
    /// The kind of the error.
    public let kind: KnotsErrorKind
    /// The zero-based position of the argument that is wrong, or -1.
    public let argument: Int
    /// The name of the input that is wrong.
    public let field: String
    /// The reason in plain words.
    public let reason: String
    /// The expected whole number, when the library gives it.
    public let expected: UInt64?
    /// The found whole number, when the library gives it.
    public let found: UInt64?
    /// The index, when the library gives it.
    public let index: UInt64?
    /// The expected real value, when the library gives it.
    public let expectedValue: Double?
    /// The found real value, when the library gives it.
    public let foundValue: Double?

    public var description: String { "\(kind) in \(field): \(reason)" }

    init(
        kind: KnotsErrorKind, argument: Int = -1, field: String, reason: String,
        expected: UInt64? = nil, found: UInt64? = nil, index: UInt64? = nil,
        expectedValue: Double? = nil, foundValue: Double? = nil
    ) {
        self.kind = kind
        self.argument = argument
        self.field = field
        self.reason = reason
        self.expected = expected
        self.found = found
        self.index = index
        self.expectedValue = expectedValue
        self.foundValue = foundValue
    }
}

/// A diagram as a PD code. A result of the library also has `signs`, one sign for each crossing.
public struct PdCode: Sendable, Equatable {
    /// One list of four labels for each crossing.
    public let crossings: [[Int]]
    /// One sign for each crossing, or an empty list for an input.
    public let signs: [Int]

    /// Make a diagram from the crossings.
    public init(crossings: [[Int]]) {
        self.crossings = crossings
        self.signs = []
    }

    init(crossings: [[Int]], signs: [Int]) {
        self.crossings = crossings
        self.signs = signs
    }
}

/// A braid word.
public struct Braid: Sendable, Equatable {
    /// The number of strands, 2 to 16.
    public let strands: Int
    /// The letters; letter k means that strand k and strand k+1 cross, the sign gives the way.
    public let letters: [Int]

    /// Make a braid word.
    public init(strands: Int, letters: [Int] = []) {
        self.strands = strands
        self.letters = letters
    }
}

/// A Laurent polynomial: `coeffs[k]` is the coefficient of the power `low + k`.
public struct Laurent: Sendable, Equatable {
    /// The lowest power.
    public let low: Int
    /// The coefficients from the lowest power up.
    public let coeffs: [Int64]

    /// Make a polynomial.
    public init(low: Int, coeffs: [Int64]) {
        self.low = low
        self.coeffs = coeffs
    }
}

/// A polynomial in v and z.
public struct Poly2: Sendable, Equatable {
    /// 64 rows for v and 32 columns for z; row a and column b hold the coefficient of v^(a-32) z^(b-12).
    public let coeffs: [[Int64]]

    /// The coefficient of v^a z^b, or 0 outside the range.
    public func coefficient(_ a: Int, _ b: Int) -> Int64 {
        let row = a + 32
        let col = b + 12
        guard row >= 0, row < coeffs.count, col >= 0, col < (coeffs.first?.count ?? 0) else { return 0 }
        return coeffs[row][col]
    }
}

/// The result of `removeKinks`.
public struct RemovedKinks: Sendable, Equatable {
    /// The diagram with no kink.
    public let diagram: PdCode
    /// The number of circles that were dropped.
    public let circles: Int
}

/// A count of colourings that can be larger than 2^64.
public typealias ColouringCount = UInt128

// MARK: - Calls of the C library

private func text<T>(_ field: T) -> String {
    withUnsafeBytes(of: field) { raw in
        String(decoding: raw.prefix { $0 != 0 }, as: UTF8.self)
    }
}

private func makeError(_ status: Int32, _ d: rm_knots_error_detail) -> KnotsError {
    let kindNumber = status & 0xff
    let kind = KnotsErrorKind(rawValue: kindNumber) ?? .unknownError
    let position = Int(status >> 8)
    let set = d.set
    return KnotsError(
        kind: kind, argument: position - 1, field: text(d.field), reason: text(d.reason),
        expected: set & UInt32(RM_KNOTS_DETAIL_EXPECTED) != 0 ? d.expected : nil,
        found: set & UInt32(RM_KNOTS_DETAIL_FOUND) != 0 ? d.found : nil,
        index: set & UInt32(RM_KNOTS_DETAIL_INDEX) != 0 ? d.index : nil,
        expectedValue: set & UInt32(RM_KNOTS_DETAIL_EXPECTED_VALUE) != 0 ? d.expected_value : nil,
        foundValue: set & UInt32(RM_KNOTS_DETAIL_FOUND_VALUE) != 0 ? d.found_value : nil)
}

private func run(_ body: (UnsafeMutablePointer<rm_knots_error_detail>) -> Int32) throws {
    var detail = rm_knots_error_detail()
    let status = withUnsafeMutablePointer(to: &detail) { body($0) }
    if status != 0 {
        throw makeError(status, detail)
    }
}

private func inputError(_ field: String, _ reason: String) -> KnotsError {
    KnotsError(kind: .invalidInput, field: field, reason: reason)
}

private func cPd(_ pd: PdCode) throws -> rm_knots_pd {
    guard pd.crossings.count <= Int(RM_KNOTS_MAX_CROSSINGS) else {
        throw inputError("crossings", "more than 64 crossings")
    }
    var out = rm_knots_pd()
    out.count = UInt32(pd.crossings.count)
    for (i, crossing) in pd.crossings.enumerated() {
        guard crossing.count == 4 else { throw inputError("crossings", "a crossing needs four labels") }
        for label in crossing where label < 0 || label > 255 {
            throw inputError("crossings", "a label is outside 1..=2n")
        }
        withUnsafeMutableBytes(of: &out.crossings) { raw in
            for (j, label) in crossing.enumerated() { raw[i * 4 + j] = UInt8(label) }
        }
    }
    return out
}

private func cBraid(_ b: Braid) throws -> rm_knots_braid {
    guard b.letters.count <= Int(RM_KNOTS_MAX_LETTERS) else {
        throw inputError("letters", "more than 64 letters")
    }
    guard b.strands >= 0, b.strands <= Int(UInt32.max) else { throw inputError("strands", "strands is out of range") }
    var out = rm_knots_braid()
    out.strands = UInt32(b.strands)
    out.len = UInt32(b.letters.count)
    for letter in b.letters where letter < -127 || letter > 127 {
        throw inputError("letters", "a letter is out of range")
    }
    withUnsafeMutableBytes(of: &out.letters) { raw in
        for (k, letter) in b.letters.enumerated() {
            raw[k] = UInt8(bitPattern: Int8(letter))
        }
    }
    return out
}

private func readPd(_ c: rm_knots_pd) -> PdCode {
    let n = Int(c.count)
    var crossings: [[Int]] = []
    withUnsafeBytes(of: c.crossings) { raw in
        for i in 0..<n { crossings.append((0..<4).map { Int(raw[i * 4 + $0]) }) }
    }
    let signs = withUnsafeBytes(of: c.signs) { raw in (0..<n).map { Int(Int8(bitPattern: raw[$0])) } }
    return PdCode(crossings: crossings, signs: signs)
}

private func readBraid(_ c: rm_knots_braid) -> Braid {
    let letters = withUnsafeBytes(of: c.letters) { raw in
        (0..<Int(c.len)).map { Int(Int8(bitPattern: raw[$0])) }
    }
    return Braid(strands: Int(c.strands), letters: letters)
}

private func readLaurent(_ c: rm_knots_laurent) -> Laurent {
    let coeffs = withUnsafeBytes(of: c.coeffs) { raw in
        Array(raw.bindMemory(to: Int64.self).prefix(Int(c.len)))
    }
    return Laurent(low: Int(c.low), coeffs: coeffs)
}

private func readPoly2(_ c: rm_knots_poly2) -> Poly2 {
    let rows = withUnsafeBytes(of: c.coeffs) { raw -> [[Int64]] in
        let all = raw.bindMemory(to: Int64.self)
        return (0..<64).map { a in Array(all[(a * 32)..<(a * 32 + 32)]) }
    }
    return Poly2(coeffs: rows)
}

private func flag(_ value: Int32) -> Bool { value != 0 }

private func laurentCall(
    _ pd: PdCode, _ f: (UnsafePointer<rm_knots_pd>, UnsafeMutablePointer<rm_knots_laurent>,
                        UnsafeMutablePointer<rm_knots_error_detail>?) -> Int32
) throws -> Laurent {
    var c = try cPd(pd)
    var out = rm_knots_laurent()
    try run { f(&c, &out, $0) }
    return readLaurent(out)
}

private func boolCall(
    _ pd: PdCode, _ f: (UnsafePointer<rm_knots_pd>, UnsafeMutablePointer<Int32>,
                        UnsafeMutablePointer<rm_knots_error_detail>?) -> Int32
) throws -> Bool {
    var c = try cPd(pd)
    var out: Int32 = 0
    try run { f(&c, &out, $0) }
    return flag(out)
}

private func intCall(
    _ pd: PdCode, _ f: (UnsafePointer<rm_knots_pd>, UnsafeMutablePointer<Int32>,
                        UnsafeMutablePointer<rm_knots_error_detail>?) -> Int32
) throws -> Int {
    var c = try cPd(pd)
    var out: Int32 = 0
    try run { f(&c, &out, $0) }
    return Int(out)
}

private func countCall(
    _ pd: PdCode, _ f: (UnsafePointer<rm_knots_pd>, UnsafeMutablePointer<Int>,
                        UnsafeMutablePointer<rm_knots_error_detail>?) -> Int32
) throws -> Int {
    var c = try cPd(pd)
    var out = 0
    try run { f(&c, &out, $0) }
    return out
}

private func foxCall(
    _ pd: PdCode, _ f: (UnsafePointer<rm_knots_pd>, UnsafeMutablePointer<UInt64>, UnsafeMutablePointer<UInt64>,
                        UnsafeMutablePointer<rm_knots_error_detail>?) -> Int32
) throws -> ColouringCount {
    var c = try cPd(pd)
    var lo: UInt64 = 0
    var hi: UInt64 = 0
    try run { f(&c, &lo, &hi, $0) }
    return (ColouringCount(hi) << 64) | ColouringCount(lo)
}

// MARK: - Public functions

/// The version text of the core library.
public func version() -> String {
    String(cString: rm_knots_version())
}

/// Alexander polynomial in t.
public func alexanderPolynomial(_ pd: PdCode) throws -> Laurent {
    try laurentCall(pd) { rm_knots_alexander_polynomial($0, $1, $2) }
}

/// Conway polynomial in z.
public func conwayPolynomial(_ pd: PdCode) throws -> Laurent {
    try laurentCall(pd) { rm_knots_conway_polynomial($0, $1, $2) }
}

/// Determinant of a knot or link.
public func knotDeterminant(_ pd: PdCode) throws -> UInt64 {
    var c = try cPd(pd)
    var out: UInt64 = 0
    try run { rm_knots_knot_determinant(&c, &out, $0) }
    return out
}

/// Kauffman bracket in A.
public func kauffmanBracket(_ pd: PdCode) throws -> Laurent {
    try laurentCall(pd) { rm_knots_kauffman_bracket($0, $1, $2) }
}

/// Jones polynomial in t^(1/2).
public func jonesPolynomial(_ pd: PdCode) throws -> Laurent {
    try laurentCall(pd) { rm_knots_jones_polynomial($0, $1, $2) }
}

/// Test if a diagram has a non-constant Fox colouring modulo 3.
public func isTricolorable(_ pd: PdCode) throws -> Bool {
    try boolCall(pd) { rm_knots_is_tricolorable($0, $1, $2) }
}

/// Reduce a braid by handle reduction.
public func handleReduce(_ b: Braid) throws -> Braid {
    var c = try cBraid(b)
    var out = rm_knots_braid()
    try run { rm_knots_handle_reduce(&c, &out, $0) }
    return readBraid(out)
}

/// Test if a braid is the trivial braid.
public func isTrivialBraid(_ b: Braid) throws -> Bool {
    var c = try cBraid(b)
    var out: Int32 = 0
    try run { rm_knots_is_trivial_braid(&c, &out, $0) }
    return flag(out)
}

/// Test if two braid words give the same braid.
public func braidsEqual(_ a: Braid, _ b: Braid) throws -> Bool {
    var ca = try cBraid(a)
    var cb = try cBraid(b)
    var out: Int32 = 0
    try run { rm_knots_braids_equal(&ca, &cb, &out, $0) }
    return flag(out)
}

/// Compare two braids in the Dehornoy order: -1, 0 or 1.
public func sigmaCompare(_ a: Braid, _ b: Braid) throws -> Int {
    var ca = try cBraid(a)
    var cb = try cBraid(b)
    var out: Int32 = 0
    try run { rm_knots_sigma_compare(&ca, &cb, &out, $0) }
    return Int(out)
}

/// Count the Fox colourings of a diagram modulo a prime below 2^16.
public func foxColoringCount(_ pd: PdCode, p: UInt32 = 3) throws -> ColouringCount {
    try foxCall(pd) { rm_knots_fox_coloring_count($0, p, $1, $2, $3) }
}

/// HOMFLY-PT polynomial in v and z.
public func homflyPolynomial(_ pd: PdCode) throws -> Poly2 {
    var c = try cPd(pd)
    var out = rm_knots_poly2()
    try run { rm_knots_homfly_polynomial(&c, &out, $0) }
    return readPoly2(out)
}

/// Count the loops of a diagram.
public func componentCount(_ pd: PdCode) throws -> Int {
    try countCall(pd) { rm_knots_component_count($0, $1, $2) }
}

/// The writhe: the sum of the crossing signs.
public func writhe(_ pd: PdCode) throws -> Int {
    try intCall(pd) { rm_knots_writhe($0, $1, $2) }
}

/// The linking number of two loops, counted from 0.
public func linkingNumber(_ pd: PdCode, _ i: Int, _ j: Int) throws -> Int {
    guard i >= 0, j >= 0 else { throw inputError("i", "a loop number is negative") }
    return try intCall(pd) { rm_knots_linking_number($0, i, j, $1, $2) }
}

/// Mirror the diagram.
public func mirror(_ pd: PdCode) throws -> PdCode {
    var c = try cPd(pd)
    var out = rm_knots_pd()
    try run { rm_knots_mirror(&c, &out, $0) }
    return readPd(out)
}

/// Count the Seifert circles.
public func seifertCircleCount(_ pd: PdCode) throws -> Int {
    try countCall(pd) { rm_knots_seifert_circle_count($0, $1, $2) }
}

/// Test whether the diagram is alternating.
public func isAlternating(_ pd: PdCode) throws -> Bool {
    try boolCall(pd) { rm_knots_is_alternating($0, $1, $2) }
}

/// Close the braid into a diagram.
public func braidClosure(_ b: Braid) throws -> PdCode {
    var c = try cBraid(b)
    var out = rm_knots_pd()
    try run { rm_knots_braid_closure(&c, &out, $0) }
    return readPd(out)
}

/// Sum the braid exponents.
public func exponentSum(_ b: Braid) throws -> Int {
    var c = try cBraid(b)
    var out: Int32 = 0
    try run { rm_knots_exponent_sum(&c, &out, $0) }
    return Int(out)
}

/// Arf invariant of a knot.
public func arfInvariant(_ pd: PdCode) throws -> Int {
    try intCall(pd) { rm_knots_arf_invariant($0, $1, $2) }
}

/// Count the Fox colourings of a diagram modulo n.
public func foxColoringCountMod(_ pd: PdCode, n: UInt32) throws -> ColouringCount {
    try foxCall(pd) { rm_knots_fox_coloring_count_mod($0, n, $1, $2, $3) }
}

/// Test whether the diagram has a non-constant Fox colouring modulo n.
public func isFoxColorable(_ pd: PdCode, n: UInt32) throws -> Bool {
    try boolCall(pd) { rm_knots_is_fox_colorable($0, n, $1, $2) }
}

/// Burau matrix of a braid: strands times strands entries, row by row.
public func burauMatrix(_ b: Braid) throws -> [Laurent] {
    var c = try cBraid(b)
    let count = max(b.strands * b.strands, 1)
    var workspace = [UInt64](repeating: 0, count: 33280)
    var out = [rm_knots_laurent](repeating: rm_knots_laurent(), count: count)
    var written = 0
    try workspace.withUnsafeMutableBufferPointer { w in
        try out.withUnsafeMutableBufferPointer { o in
            try run { rm_knots_burau_matrix(&c, w.baseAddress, w.count, o.baseAddress, &written, $0) }
        }
    }
    return out.prefix(written).map(readLaurent)
}

/// Circles of the all-A state.
public func allAStateCircles(_ pd: PdCode) throws -> Int {
    try countCall(pd) { rm_knots_all_a_state_circles($0, $1, $2) }
}

/// Circles of the all-B state.
public func allBStateCircles(_ pd: PdCode) throws -> Int {
    try countCall(pd) { rm_knots_all_b_state_circles($0, $1, $2) }
}

/// Test plus-adequacy of the diagram.
public func isPlusAdequate(_ pd: PdCode) throws -> Bool {
    try boolCall(pd) { rm_knots_is_plus_adequate($0, $1, $2) }
}

/// Test minus-adequacy of the diagram.
public func isMinusAdequate(_ pd: PdCode) throws -> Bool {
    try boolCall(pd) { rm_knots_is_minus_adequate($0, $1, $2) }
}

/// Lower bound of the braid index.
public func braidIndexLowerBound(_ pd: PdCode) throws -> Int {
    try countCall(pd) { rm_knots_braid_index_lower_bound($0, $1, $2) }
}

/// Count the Reidemeister I kinks.
public func kinkCount(_ pd: PdCode) throws -> Int {
    try countCall(pd) { rm_knots_kink_count($0, $1, $2) }
}

/// Remove every kink.
public func removeKinks(_ pd: PdCode) throws -> RemovedKinks {
    var c = try cPd(pd)
    var out = rm_knots_pd()
    var circles = 0
    try run { rm_knots_remove_kinks(&c, &out, &circles, $0) }
    return RemovedKinks(diagram: readPd(out), circles: circles)
}
