<?php

declare(strict_types=1);

require __DIR__ . '/../src/autoload.php';

use RiceMath\Knots\Knots;
use RiceMath\Knots\KnotsException;
use RiceMath\Knots\PdCode;

$trefoil = PdCode::of([[1, 5, 2, 4], [3, 1, 4, 6], [5, 3, 6, 2]]);
$alexander = Knots::alexanderPolynomial($trefoil);
echo 'lowest power ', $alexander->low, ', coefficients [', implode(', ', $alexander->coeffs), "]\n";
echo 'determinant ', Knots::knotDeterminant($trefoil), "\n";
echo 'tricolorable ', Knots::isTricolorable($trefoil) ? 'true' : 'false', "\n";
try {
    Knots::writhe(PdCode::of([[1, 2, 3, 9]]));
} catch (KnotsException $e) {
    echo 'error ', $e->kind->name, ' in ', $e->field, ': ', $e->reason, "\n";
}
