import com.ricemath.knots.Knots;
import com.ricemath.knots.KnotsException;
import com.ricemath.knots.Laurent;
import com.ricemath.knots.PdCode;
import java.util.Arrays;

public class Example {
    public static void main(String[] args) {
        PdCode trefoil = PdCode.of(new int[][] {{1, 5, 2, 4}, {3, 1, 4, 6}, {5, 3, 6, 2}});
        Laurent alexander = Knots.alexanderPolynomial(trefoil);
        System.out.println("lowest power " + alexander.low() + ", coefficients " + Arrays.toString(alexander.coeffs()));
        System.out.println("determinant " + Knots.knotDeterminant(trefoil));
        System.out.println("tricolorable " + Knots.isTricolorable(trefoil));
        try {
            Knots.writhe(PdCode.of(new int[][] {{1, 2, 3, 9}}));
        } catch (KnotsException e) {
            System.out.println("error " + e.kind() + " in " + e.field() + ": " + e.reason());
        }
    }
}
