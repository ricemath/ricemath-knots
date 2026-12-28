import RiceMathKnots

let trefoil = PdCode(crossings: [[1, 5, 2, 4], [3, 1, 4, 6], [5, 3, 6, 2]])
do {
    let alexander = try alexanderPolynomial(trefoil)
    print("lowest power \(alexander.low), coefficients \(alexander.coeffs)")
    print("determinant \(try knotDeterminant(trefoil))")
    print("tricolorable \(try isTricolorable(trefoil))")
    _ = try writhe(PdCode(crossings: [[1, 2, 3, 9]]))
} catch let error as KnotsError {
    print("error \(error.kind) in \(error.field): \(error.reason)")
}
