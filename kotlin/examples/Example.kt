import com.ricemath.knots.KnotsException
import com.ricemath.knots.kotlin.alexanderPolynomial
import com.ricemath.knots.kotlin.isTricolorable
import com.ricemath.knots.kotlin.knotDeterminant
import com.ricemath.knots.kotlin.pdCodeOf
import com.ricemath.knots.kotlin.writhe

fun main() {
    val trefoil = pdCodeOf(listOf(listOf(1, 5, 2, 4), listOf(3, 1, 4, 6), listOf(5, 3, 6, 2)))
    val alexander = alexanderPolynomial(trefoil)
    println("lowest power ${alexander.low()}, coefficients ${alexander.coeffs().toList()}")
    println("determinant ${knotDeterminant(trefoil)}")
    println("tricolorable ${isTricolorable(trefoil)}")
    try {
        writhe(pdCodeOf(listOf(listOf(1, 2, 3, 9))))
    } catch (e: KnotsException) {
        println("error ${e.kind()} in ${e.field()}: ${e.reason()}")
    }
}
