package Math::RiceMath::Knots;

use strict;
use warnings;

use Exporter 'import';

use Math::RiceMath::Knots::Error;
use Math::RiceMath::Knots::Braid;
use Math::RiceMath::Knots::Pd;
use Math::RiceMath::Knots::Poly;
use Math::RiceMath::Knots::Alexander;
use Math::RiceMath::Knots::Braids;

our $VERSION   = '0.1.0';
our @EXPORT_OK = qw(BraidWord PdCode Roles LaurentPoly Poly2
    alexander_polynomial conway_polynomial knot_determinant arf_invariant
    braid_closure exponent_sum);

sub alexander_polynomial { return Math::RiceMath::Knots::Alexander::alexander_polynomial(@_) }
sub conway_polynomial    { return Math::RiceMath::Knots::Alexander::conway_polynomial(@_) }
sub knot_determinant     { return Math::RiceMath::Knots::Alexander::knot_determinant(@_) }
sub arf_invariant        { return Math::RiceMath::Knots::Alexander::arf_invariant(@_) }
sub braid_closure        { return Math::RiceMath::Knots::Braids::braid_closure(@_) }
sub exponent_sum         { return Math::RiceMath::Knots::Braids::exponent_sum(@_) }

sub BraidWord   { return 'Math::RiceMath::Knots::Braid' }
sub PdCode      { return 'Math::RiceMath::Knots::Pd::PdCode' }
sub Roles       { return 'Math::RiceMath::Knots::Pd::Roles' }
sub LaurentPoly { return 'Math::RiceMath::Knots::Poly::LaurentPoly' }
sub Poly2       { return 'Math::RiceMath::Knots::Poly::Poly2' }

1;

__END__

=head1 NAME

Math::RiceMath::Knots - pure-Perl port of the knots crate

=head1 SYNOPSIS

    use Math::RiceMath::Knots ();
    print $Math::RiceMath::Knots::VERSION, "\n";

=head1 DESCRIPTION

A pure-Perl port with no runtime dependency outside the Perl core.
Later releases add the functions to C<@EXPORT_OK>.

=head1 FUNCTIONS

=head2 BraidWord

The class name of the braid word type.

=head2 PdCode

The class name of the PD code type.

=head2 Roles

The class name of the crossing roles type.

=head2 LaurentPoly

The class name of the exact one-variable polynomial type. See
L<Math::RiceMath::Knots::Poly> for construction and checked arithmetic.

=head2 Poly2

The class name of the exact two-variable polynomial type. See
L<Math::RiceMath::Knots::Poly> for its exponent windows and methods.

=head2 alexander_polynomial

The normalized Alexander polynomial of a knot diagram. See
L<Math::RiceMath::Knots::Alexander>.

=head2 conway_polynomial

The Conway polynomial of a knot diagram.

=head2 knot_determinant

The knot determinant as a digit string.

=head2 arf_invariant

The Arf invariant, 0 or 1.

=head2 braid_closure

The closure of a braid word as a PD code. See L<Math::RiceMath::Knots::Braids>.

=head2 exponent_sum

The exponent sum of a braid word.

=head1 LICENSE

MIT OR Apache-2.0

=cut
