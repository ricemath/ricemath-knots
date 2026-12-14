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
use Math::RiceMath::Knots::Colorings;

use Math::RiceMath::Knots::Dehornoy;
use Math::RiceMath::Knots::Diagram;
use Math::RiceMath::Knots::Bracket;
use Math::RiceMath::Knots::Homfly;
use Math::RiceMath::Knots::Moves;

our $VERSION   = 'v0.1.1';
our @EXPORT_OK = qw(BraidWord PdCode Roles LaurentPoly Poly2
    homfly_polynomial braid_index_lower_bound mirror seifert_circle_count is_alternating kink_count remove_kinks
    alexander_polynomial conway_polynomial knot_determinant arf_invariant
    braid_closure exponent_sum
    fox_coloring_count is_tricolorable fox_coloring_count_mod is_fox_colorable
    handle_reduce is_trivial_braid braids_equal sigma_compare burau_matrix
    component_count writhe linking_number
    kauffman_bracket jones_polynomial all_a_state_circles all_b_state_circles is_plus_adequate is_minus_adequate);

sub fox_coloring_count {
    my @args = @_;
    return Math::RiceMath::Knots::Colorings::fox_coloring_count(@args);
}

sub is_tricolorable {
    my @args = @_;
    return Math::RiceMath::Knots::Colorings::is_tricolorable(@args);
}

sub fox_coloring_count_mod {
    my @args = @_;
    return Math::RiceMath::Knots::Colorings::fox_coloring_count_mod(@args);
}

sub is_fox_colorable {
    my @args = @_;
    return Math::RiceMath::Knots::Colorings::is_fox_colorable(@args);
}

sub alexander_polynomial {
    my @args = @_;
    return Math::RiceMath::Knots::Alexander::alexander_polynomial(@args);
}

sub conway_polynomial {
    my @args = @_;
    return Math::RiceMath::Knots::Alexander::conway_polynomial(@args);
}

sub knot_determinant {
    my @args = @_;
    return Math::RiceMath::Knots::Alexander::knot_determinant(@args);
}
sub arf_invariant { my @args = @_; return Math::RiceMath::Knots::Alexander::arf_invariant(@args) }
sub braid_closure { my @args = @_; return Math::RiceMath::Knots::Braids::braid_closure(@args) }
sub exponent_sum  { my @args = @_; return Math::RiceMath::Knots::Braids::exponent_sum(@args) }

use subs
    qw(handle_reduce is_trivial_braid braids_equal sigma_compare burau_matrix component_count writhe linking_number kauffman_bracket jones_polynomial all_a_state_circles all_b_state_circles is_plus_adequate is_minus_adequate);
*handle_reduce       = \&Math::RiceMath::Knots::Dehornoy::handle_reduce;
*is_trivial_braid    = \&Math::RiceMath::Knots::Dehornoy::is_trivial_braid;
*braids_equal        = \&Math::RiceMath::Knots::Dehornoy::braids_equal;
*sigma_compare       = \&Math::RiceMath::Knots::Dehornoy::sigma_compare;
*burau_matrix        = \&Math::RiceMath::Knots::Dehornoy::burau_matrix;
*component_count     = \&Math::RiceMath::Knots::Diagram::component_count;
*writhe              = \&Math::RiceMath::Knots::Diagram::writhe;
*linking_number      = \&Math::RiceMath::Knots::Diagram::linking_number;
*kauffman_bracket    = \&Math::RiceMath::Knots::Bracket::kauffman_bracket;
*jones_polynomial    = \&Math::RiceMath::Knots::Bracket::jones_polynomial;
*all_a_state_circles = \&Math::RiceMath::Knots::Bracket::all_a_state_circles;
*all_b_state_circles = \&Math::RiceMath::Knots::Bracket::all_b_state_circles;
*is_plus_adequate    = \&Math::RiceMath::Knots::Bracket::is_plus_adequate;
*is_minus_adequate   = \&Math::RiceMath::Knots::Bracket::is_minus_adequate;

use subs
    qw(homfly_polynomial braid_index_lower_bound mirror seifert_circle_count is_alternating kink_count remove_kinks);
*homfly_polynomial       = \&Math::RiceMath::Knots::Homfly::homfly_polynomial;
*braid_index_lower_bound = \&Math::RiceMath::Knots::Homfly::braid_index_lower_bound;
*mirror                  = \&Math::RiceMath::Knots::Moves::mirror;
*seifert_circle_count    = \&Math::RiceMath::Knots::Moves::seifert_circle_count;
*is_alternating          = \&Math::RiceMath::Knots::Moves::is_alternating;
*kink_count              = \&Math::RiceMath::Knots::Moves::kink_count;
*remove_kinks            = \&Math::RiceMath::Knots::Moves::remove_kinks;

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

=head2 alexander_polynomial, conway_polynomial, knot_determinant, arf_invariant

The knot invariants of a knot diagram. See L<Math::RiceMath::Knots::Alexander>.

=head2 braid_closure, exponent_sum

The closure of a braid word as a PD code, and its exponent sum.
See L<Math::RiceMath::Knots::Braids>.

=head2 fox_coloring_count, is_tricolorable, fox_coloring_count_mod, is_fox_colorable

The Fox colorings of a PD code: the count modulo a prime, tricolorability, the count
modulo any C<n> below 2^16, and whether a nonconstant coloring modulo C<n> exists.
See L<Math::RiceMath::Knots::Colorings>.

=head2 handle_reduce, is_trivial_braid, braids_equal, sigma_compare, burau_matrix

See L<Math::RiceMath::Knots::Dehornoy>.

=head2 component_count, writhe, linking_number

See L<Math::RiceMath::Knots::Diagram>.

=head2 kauffman_bracket, jones_polynomial, all_a_state_circles, all_b_state_circles, is_plus_adequate, is_minus_adequate

See L<Math::RiceMath::Knots::Bracket>.

=head2 homfly_polynomial, braid_index_lower_bound

See L<Math::RiceMath::Knots::Homfly> for exact HOMFLY-PT values and braid index bounds.

=head2 mirror, seifert_circle_count, is_alternating, kink_count, remove_kinks

See L<Math::RiceMath::Knots::Moves> for diagram operations and circle conventions.

=head1 LICENSE

MIT OR Apache-2.0

=cut
