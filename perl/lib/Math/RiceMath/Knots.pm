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

Math::RiceMath::Knots - exact knot and link invariants and braid operations

=head1 VERSION

Version v0.1.1.

=head1 SYNOPSIS

    use strict;
    use warnings;
    use Math::RiceMath::Knots qw(BraidWord braid_closure knot_determinant);

    my $word = BraidWord->new( 2, [ 1, 1, 1 ] );
    my $pd = braid_closure($word);
    print 'crossings: ', $pd->crossing_count, "\n";
    print 'determinant: ', knot_determinant($pd), "\n";

This prints C<crossings: 3> and C<determinant: 3> on separate lines.

=head1 DESCRIPTION

This library calculates exact invariants of knots and links from diagrams.
It also compares braids, calculates polynomials and Fox colourings, and edits
crossings. It is pure Perl with no non-core runtime dependencies.
No compiler or shared library is needed. No knot table data is included.

=head1 INSTALLATION

Use Perl 5.20 or later. Install with:

    cpanm Math::RiceMath::Knots

=head1 EXPORTS

Nothing is exported by default. Select names from C<@EXPORT_OK>:

    use Math::RiceMath::Knots qw(PdCode writhe);

All names in L</FUNCTIONS> are in C<@EXPORT_OK>.
The five capitalized functions return class names for constructors.

=head1 FUNCTIONS

Arguments are positional. A diagram argument is a checked C<PdCode> object.
A braid argument is a checked C<BraidWord> object. A raw array is a constructor
argument only. Component and crossing indices start at 0. Edge labels start at 1.
All values have no physical unit. Treat object data as read-only.

The short examples below assume that you import each function that they call.
Unless an example defines its own input, use this setup:

    my $b = BraidWord->new( 2, [ 1, 1, 1 ] );
    my $pd = braid_closure($b);

=head2 BraidWord

Returns the class name for the braid word type. C<BraidWord()> takes no arguments.
It returns the string C<Math::RiceMath::Knots::Braid> and does not throw.
C<new(strands, letters)> takes 2 to 16 strands and at most 64 letters. Each letter has C<1 E<lt>= abs(letter) E<lt> strands>. It can be negative. An empty word is valid.
C<InvalidInput> names C<strands> or C<letters> for invalid construction.
See L<Math::RiceMath::Knots::Braid> for methods.

    my $b = BraidWord->new( 2, [ 1, 1, 1 ] );

=head2 PdCode

Returns the class name for the planar diagram type. C<PdCode()> takes no arguments.
It returns the string C<Math::RiceMath::Knots::Pd::PdCode> and does not throw.
C<new(crossings)> takes at most 64 four-label array references. Each label from 1 to twice the crossing count occurs twice. Crossings list edges counterclockwise from the incoming under edge. Labels must define a planar, oriented diagram. C<unknot> is one circle with no crossing. Links with crossing-free components cannot be represented.
C<InvalidInput> names C<crossings> for invalid construction. C<from_oriented> takes Roles objects and names C<roles> for invalid roles.
See L<Math::RiceMath::Knots::Pd> for methods.

    my $pd = PdCode->unknot;

=head2 Roles

Returns the class name for the crossing roles type. C<Roles()> takes no arguments.
It returns the string C<Math::RiceMath::Knots::Pd::Roles> and does not throw.
C<new> takes named fields C<under_in>, C<under_out>, C<over_in>, C<over_out> and C<positive>. The four labels identify edges. C<positive> is a truth value. C<PdCode-E<gt>from_oriented> checks that the roles agree.
The class-name function and the Roles constructor do not throw. Invalid diagram roles cause C<InvalidInput> named C<roles> in C<from_oriented>.
See L<Math::RiceMath::Knots::Pd> for methods.

    my $r = Roles->new( under_in => 1, under_out => 2, over_in => 2, over_out => 1, positive => 1 );

=head2 LaurentPoly

Returns the class name for the one-variable polynomial type. C<LaurentPoly()> takes no arguments.
It returns the string C<Math::RiceMath::Knots::Poly::LaurentPoly> and does not throw.
C<new(low, coefficients)> takes the lowest power and an array reference. It trims end zeros. At most 128 coefficients fit. Coefficients are signed 64-bit integers. Powers are signed 32-bit integers. C<zero>, C<one> and C<monomial> are also constructors.
C<new> throws C<InvalidInput> named C<coefficients> for a range or size failure. Checked arithmetic throws C<NoValue> on overflow. Negative powers in C<evaluate(t)> require 1 or -1, else C<InvalidInput> named C<t>.
See L<Math::RiceMath::Knots::Poly> for methods.

    my $p = LaurentPoly->new( -1, [ 1, -1, 1 ] );

=head2 Poly2

Returns the class name for the two-variable polynomial type. C<Poly2()> takes no arguments.
It returns the string C<Math::RiceMath::Knots::Poly::Poly2> and does not throw.
C<new> takes no arguments and gives zero. C<add_term(coefficient, v_exp, z_exp)> changes the object. Coefficients are signed 64-bit integers. Powers of v are -32 to 31. Powers of z are -12 to 19.
C<new> does not throw. A nonzero term outside the windows or a coefficient overflow throws C<NoValue>.
See L<Math::RiceMath::Knots::Poly> for methods.

    my $p = Poly2->new; $p->add_term( 2, 3, -1 );

=head2 component_count

Tells you how many separate loops the diagram has.

Call: C<component_count($pd)>. Inputs: C<pd>: PdCode object; 0 to 64 crossings.
Returns: Integer. Count of loops. No unit. The empty diagram gives 1.

Errors: None for checked inputs.

    my $pd = braid_closure( BraidWord->new( 2, [ 1, 1 ] ) );
    print component_count($pd), "\n";

=head2 writhe

Tells you the sum of the signs of all crossings. It shows how much the diagram twists.

Call: C<writhe($pd)>. Inputs: C<pd>: PdCode object; 0 to 64 crossings.
Returns: Integer. Sum of the crossing signs. No unit. It can be negative.

Errors: None for checked inputs.

    print writhe($pd), "\n";

=head2 linking_number

Tells you how many times two loops of a link wind around each other.

Call: C<linking_number($pd, $i, $j)>. Inputs: C<pd>: PdCode object; 0 to 64 crossings. C<i>: integer; 0 to loop count minus 1. C<j>: integer; 0 to loop count minus 1; not equal to C<i>.
Returns: Integer. Half the sum of the signs of the crossings between loop C<i> and loop C<j>. No unit.

Errors: C<InvalidInput>: C<i> is not below the loop count (error name C<i>), or C<j> is not below the loop count or equals C<i> (error name C<j>).

    my $pd = braid_closure( BraidWord->new( 2, [ 1, 1 ] ) );
    print linking_number( $pd, 0, 1 ), "\n";

=head2 seifert_circle_count

Tells you how many circles you get when you smooth every crossing along the direction of the string.

Call: C<seifert_circle_count($pd)>. Inputs: C<pd>: PdCode object; 0 to 64 crossings.
Returns: Integer. Count of circles. No unit. The empty diagram gives 1.

Errors: None for checked inputs.

    print seifert_circle_count($pd), "\n";

=head2 braid_closure

Turns a braid into the diagram of its closed loop.

Call: C<braid_closure($b)>. Inputs: C<b>: BraidWord object; 2 to 16 strands, 0 to 64 letters.
Returns: PdCode object. The checked diagram of the closure.

Errors: C<InvalidInput>: A strand takes part in no letter (error name C<b>). An empty word has this fault.

    my $closed = braid_closure($b);
    print $closed->crossing_count, q{ }, $closed->component_count, "\n";

=head2 exponent_sum

Tells you the number of positive letters minus the number of negative letters of a braid word.

Call: C<exponent_sum($b)>. Inputs: C<b>: BraidWord object; 2 to 16 strands, 0 to 64 letters.
Returns: Integer. Positive letters minus negative letters. No unit. From -64 to 64.

Errors: None for checked inputs.

    my $w = BraidWord->new( 3, [ 1, -1, 2 ] );
    print exponent_sum($w), "\n";

=head2 handle_reduce

Makes a braid word shorter without a change of the braid.

Call: C<handle_reduce($b)>. Inputs: C<b>: BraidWord object; 2 to 16 strands, 0 to 64 letters.
Returns: BraidWord object. A new word for the same braid, with the same strand count. It has at most 64 letters.

Errors: C<NoValue>: The work needs more than 4096 letters, or the result has more than 64 letters.

    my $w = BraidWord->new( 3, [ 1, -1, 2 ] );
    my $r = handle_reduce($w);
    print join( q{,}, @{ $r->letters } ), "\n";

=head2 is_trivial_braid

Tells you if a braid does nothing, so that it is the same as no crossings at all.

Call: C<is_trivial_braid($b)>. Inputs: C<b>: BraidWord object; 2 to 16 strands, 0 to 64 letters.
Returns: Boolean. True when the braid is the identity.

Errors: C<NoValue>: The work needs more than 4096 letters.

    my $w = BraidWord->new( 2, [ 1, -1 ] );
    print is_trivial_braid($w) ? "yes" : "no", "\n";

=head2 braids_equal

Tells you if two braid words give the same braid, even when they look different.

Call: C<braids_equal($a, $b)>. Inputs: C<a>: BraidWord object; 2 to 16 strands, 0 to 64 letters. C<b>: BraidWord object; same strand count as C<a>.
Returns: Boolean. True when both words give the same braid.

Errors: C<InvalidInput>: The words have different strand counts (error name C<b>). C<NoValue>: The work needs more than 4096 letters.

    my $a = BraidWord->new( 3, [ 1, 2, 1 ] );
    my $b = BraidWord->new( 3, [ 2, 1, 2 ] );
    print braids_equal( $a, $b ) ? "yes" : "no", "\n";

=head2 sigma_compare

Tells you which of two braids is smaller in the Dehornoy order.

Call: C<sigma_compare($a, $b)>. Inputs: C<a>: BraidWord object; 2 to 16 strands, 0 to 64 letters. C<b>: BraidWord object; same strand count as C<a>.
Returns: Integer. -1 when C<a> is smaller, 0 when equal, 1 when C<a> is greater. No unit.

Errors: C<InvalidInput>: The words have different strand counts (error name C<b>). C<NoValue>: The work needs more than 4096 letters.

    my $a = BraidWord->new( 3, [1] );
    my $b = BraidWord->new( 3, [2] );
    print sigma_compare( $a, $b ), "\n";

=head2 burau_matrix

Gives you the Burau matrix of a braid: a table of polynomials that describes the braid.

Call: C<burau_matrix($b, \@out)>. Inputs: C<b>: BraidWord object; 2 to 16 strands, 0 to 64 letters. C<out>: array reference; at least strands times strands entries.
Returns: Integer. The count of entries written (strands times strands). The table goes in C<out>, row by row. Extra entries of C<out> stay as they were.

Errors: C<InvalidInput>: C<out> is too short (error name C<out>). C<NoValue>: A coefficient or a polynomial is too large for its type.

    my $w   = BraidWord->new( 2, [1] );
    my @out = (undef) x 4;
    my $n   = burau_matrix( $w, \@out );
    print $n, q{ }, $out[0]->low_exponent, q{ }, join( q{,}, @{ $out[0]->coefficients } ), "\n";

=head2 alexander_polynomial

Gives you the Alexander polynomial, a formula that is the same for the same knot.

Call: C<alexander_polynomial($pd)>. Inputs: C<pd>: PdCode object; a knot (one loop), 0 to 20 crossings.
Returns: LaurentPoly object in C<t>. Symmetric. The value at C<t = 1> is 1. The unknot gives 1.

Errors: C<InvalidInput>: The diagram is a link, or it has more than 20 crossings (error name C<pd>). C<NoValue>: A number is too large for its type, or the result cannot be put in normal form.

    my $p = alexander_polynomial($pd);
    print $p->low_exponent, q{ }, join( q{,}, @{ $p->coefficients } ), "\n";

=head2 conway_polynomial

Gives you the Conway polynomial, the same knot formula in another letter.

Call: C<conway_polynomial($pd)>. Inputs: C<pd>: PdCode object; a knot (one loop), 0 to 20 crossings.
Returns: LaurentPoly object in C<z>. The unknot gives 1.

Errors: C<InvalidInput>: The diagram is a link, or it has more than 20 crossings (error name C<pd>). C<NoValue>: A number is too large for its type, or the result has too many terms.

    my $p = conway_polynomial($pd);
    print $p->low_exponent, q{ }, join( q{,}, @{ $p->coefficients } ), "\n";

=head2 knot_determinant

Gives you one whole number of a knot.

Call: C<knot_determinant($pd)>. Inputs: C<pd>: PdCode object; a knot (one loop), 0 to 20 crossings.
Returns: String of decimal digits. A whole number, at least 1. The unknot gives 1. Do not convert it to a float.

Errors: C<InvalidInput>: The diagram is a link, or it has more than 20 crossings (error name C<pd>). C<NoValue>: The number is too large for its type.

    print knot_determinant($pd), "\n";

=head2 arf_invariant

Tells you the Arf invariant of a knot: 0 or 1.

Call: C<arf_invariant($pd)>. Inputs: C<pd>: PdCode object; a knot (one loop), 0 to 20 crossings.
Returns: Integer. 0 or 1.

Errors: C<InvalidInput>: The diagram is a link, or it has more than 20 crossings (error name C<pd>). C<NoValue>: A number is too large for its type.

    print arf_invariant($pd), "\n";

=head2 kauffman_bracket

Gives you the Kauffman bracket, a raw formula that you make from the diagram.

Call: C<kauffman_bracket($pd)>. Inputs: C<pd>: PdCode object; 0 to 24 crossings; a link is allowed.
Returns: LaurentPoly object in C<A>. The unknot gives 1.

Errors: C<InvalidInput>: The diagram has more than 24 crossings (error name C<pd>). C<NoValue>: A number is too large, or the result has too many terms.

    my $p = kauffman_bracket($pd);
    print $p->low_exponent, q{ }, join( q{,}, @{ $p->coefficients } ), "\n";

=head2 jones_polynomial

Gives you the Jones polynomial, a well known knot formula.

Call: C<jones_polynomial($pd)>. Inputs: C<pd>: PdCode object; 0 to 24 crossings; a link is allowed.
Returns: LaurentPoly object in C<s>, where C<s> squared is C<t>. For a knot all powers are even.

Errors: C<InvalidInput>: The diagram has more than 24 crossings (error name C<pd>). C<NoValue>: A number is too large, or the result has too many terms.

    my $p = jones_polynomial($pd);
    print $p->low_exponent, q{ }, join( q{,}, @{ $p->coefficients } ), "\n";

=head2 homfly_polynomial

Gives you the HOMFLY-PT polynomial, a formula with two letters. It holds more than the Jones and Alexander formulas.

Call: C<homfly_polynomial($pd)>. Inputs: C<pd>: PdCode object; 0 to 20 crossings; a link is allowed.
Returns: Poly2 object in C<v> and C<z>. The powers of C<v> run from -32 to 31, and the powers of C<z> from -12 to 19.

Errors: C<InvalidInput>: The diagram has more than 20 crossings (error name C<pd>). C<NoValue>: A coefficient is too large, or a power is outside the range.

    my $p = homfly_polynomial($pd);
    print join( q{ }, $p->coefficient( -2, 0 ), $p->coefficient( -4, 0 ), $p->coefficient( -2, 2 ) ), "\n";

=head2 braid_index_lower_bound

Tells you the least number of strands that a braid needs to make this knot. The true number is this number or more.

Call: C<braid_index_lower_bound($pd)>. Inputs: C<pd>: PdCode object; 0 to 20 crossings; a link is allowed.
Returns: Integer. A whole number, at least 1. The unknot gives 1. No unit (a count of strands).

Errors: C<InvalidInput>: The diagram has more than 20 crossings (error name C<pd>). C<NoValue>: The HOMFLY-PT polynomial does not fit its type, or it has no C<v> range.

    print braid_index_lower_bound($pd), "\n";

=head2 is_alternating

Tells you if the string goes over, under, over, under all along each loop.

Call: C<is_alternating($pd)>. Inputs: C<pd>: PdCode object; 0 to 64 crossings.
Returns: Boolean. The empty diagram gives true.

Errors: None for checked inputs.

    print is_alternating($pd) ? "yes" : "no", "\n";

=head2 kink_count

Tells you how many small twists a diagram has.

Call: C<kink_count($pd)>. Inputs: C<pd>: PdCode object; 0 to 64 crossings.
Returns: Integer. Count of kinks. No unit.

Errors: None for checked inputs.

    my $pd = PdCode->new( [ [ 1, 1, 2, 2 ] ] );
    print kink_count($pd), "\n";

=head2 remove_kinks

Removes all small twists from a diagram.

Call: C<my ($new, $extra) = remove_kinks($pd)>. Inputs: C<pd>: PdCode object; 0 to 64 crossings.
Returns: A list of two values: a PdCode object (the diagram without kinks) and an integer (the count of extra crossing-free circles that the removal leaves out of the diagram). Call it in list context.

Errors: C<InvalidInput>: A smoothing in the work does not give a valid diagram.

    my $pd = PdCode->new( [ [ 1, 1, 2, 2 ] ] );
    my ( $out, $extra ) = remove_kinks($pd);
    print $out->crossing_count, q{ }, $extra, "\n";

=head2 mirror

Gives you the mirror image of a diagram.

Call: C<mirror($pd)>. Inputs: C<pd>: PdCode object; 0 to 64 crossings.
Returns: PdCode object. A new diagram with each crossing changed. The labels stay.

Errors: None for checked inputs.

    my $m = mirror($pd);
    print join( q{,}, @{ $pd->crossings->[0] } ), "\n";
    print join( q{,}, @{ $m->crossings->[0] } ), "\n";

=head2 is_plus_adequate

Tells you if a diagram passes the plus adequacy test.

Call: C<is_plus_adequate($pd)>. Inputs: C<pd>: PdCode object; 0 to 64 crossings.
Returns: Boolean.

Errors: None for checked inputs.

    print is_plus_adequate($pd) ? "yes" : "no", "\n";

=head2 is_minus_adequate

Tells you if a diagram passes the minus adequacy test. It is the same test with the other smoothing.

Call: C<is_minus_adequate($pd)>. Inputs: C<pd>: PdCode object; 0 to 64 crossings.
Returns: Boolean.

Errors: None for checked inputs.

    print is_minus_adequate($pd) ? "yes" : "no", "\n";

=head2 all_a_state_circles

Tells you how many circles you get when you smooth every crossing the A way.

Call: C<all_a_state_circles($pd)>. Inputs: C<pd>: PdCode object; 0 to 64 crossings.
Returns: Integer. Count of circles. No unit. The empty diagram gives 1.

Errors: None for checked inputs.

    print all_a_state_circles($pd), "\n";

=head2 all_b_state_circles

Tells you how many circles you get when you smooth every crossing the B way.

Call: C<all_b_state_circles($pd)>. Inputs: C<pd>: PdCode object; 0 to 64 crossings.
Returns: Integer. Count of circles. No unit. The empty diagram gives 1.

Errors: None for checked inputs.

    print all_b_state_circles($pd), "\n";

=head2 fox_coloring_count

Tells you how many ways you can colour the edges with numbers modulo a prime so that the colour rule holds at each crossing.

Call: C<fox_coloring_count($pd, $p)>. Inputs: C<pd>: PdCode object; 0 to 64 crossings. C<p>: integer; a prime from 2 to 65535.
Returns: Integer, or a Math::BigInt object above 2^31. The count of colourings, with the one-colour ones. The unknot gives C<p>.

Errors: C<InvalidInput>: C<p> is not a prime below 65536 (error name C<p>). C<NoValue>: The count does not fit 128 bits.

    print fox_coloring_count( $pd, 3 ), "\n";

=head2 fox_coloring_count_mod

Tells you the same count for any modulus, not only a prime.

Call: C<fox_coloring_count_mod($pd, $n)>. Inputs: C<pd>: PdCode object; 0 to 64 crossings. C<n>: integer; 2 to 65535; not only a prime.
Returns: Integer, or a Math::BigInt object above 2^31. The count of colourings, with the one-colour ones. The unknot gives C<n>.

Errors: C<InvalidInput>: C<n> is outside 2 to 65535 (error name C<n>). C<NoValue>: The count does not fit 128 bits.

    print fox_coloring_count_mod( $pd, 4 ), "\n";

=head2 is_fox_colorable

Tells you if a diagram has a colouring with at least two different colours modulo C<n>.

Call: C<is_fox_colorable($pd, $n)>. Inputs: C<pd>: PdCode object; 0 to 64 crossings. C<n>: integer; 2 to 65535.
Returns: Boolean. True when a colouring with two or more colours exists.

Errors: C<InvalidInput>: C<n> is outside 2 to 65535 (error name C<n>).

    print is_fox_colorable( $pd, 5 ) ? "yes" : "no", "\n";

=head2 is_tricolorable

Tells you if a diagram can be coloured with three colours and at least two different colours.

Call: C<is_tricolorable($pd)>. Inputs: C<pd>: PdCode object; 0 to 64 crossings.
Returns: Boolean.

Errors: None for checked inputs.

    print is_tricolorable($pd) ? "yes" : "no", "\n";

=head1 ERRORS

A failed call throws an object derived from C<Math::RiceMath::Knots::Error>.
Capture C<$@> at once after C<eval>. Check C<ref> and C<isa> before reading methods.

C<Math::RiceMath::Knots::Error::InvalidInput> means that an argument breaks a rule.
Examples include invalid constructors, component indices, moduli, strand counts,
and crossing limits. Methods C<kind>, C<name>, C<reason> and C<message> read fields
with those names. C<kind> is C<InvalidInput>. C<name> identifies the argument.
Correct the argument.

C<Math::RiceMath::Knots::Error::NoValue> means that arithmetic, polynomial size,
or braid work exceeds a limit. C<kind> is C<NoValue>. Methods C<reason> and
C<message> explain the failure. C<name> is undefined. Use a smaller input.
An intermediate overflow can fail even when the final value would fit.

Both classes inherit C<new> to build an object from named fields.
C<InvalidInput-E<gt>throw(name, reason)> and C<NoValue-E<gt>throw(reason)> throw
an object. C<stringify> and string conversion return C<message>.
A wrong Perl argument type can cause a Perl fault instead of one of these objects.

=head1 NUMBER TYPES AND ACCURACY

Every result is exact. The largest numerical error is 0. There are no floating-point
calculations. Do not convert exact results to floating-point numbers.
Counts, writhe, linking number and exponent sum are Perl integers.
A knot determinant is a string of decimal digits.
Fox counts above 2^31 are L<Math::BigInt> objects; smaller counts are integers.
Boolean results are Perl truth values. Test them for truth.

C<LaurentPoly> holds at most 128 signed 64-bit coefficients, with signed 32-bit powers.
C<Poly2> uses signed 64-bit coefficients. Its v powers are -32 to 31.
Its z powers are -12 to 19. Overflow fails instead of rounding or wrapping.

The tests compare exact results and errors with independently generated references.
The Kauffman bracket and HOMFLY-PT costs grow fast with the crossing count.
Crossing limits do not bound run time. Handle reduction is not a canonical normal form.

=head1 SEE ALSO

L<Math::RiceMath>, L<Math::RiceMath::Knots::Braid>, L<Math::RiceMath::Knots::Pd>,
L<Math::RiceMath::Knots::Poly>, L<Math::RiceMath::Knots::Diagram>,
L<Math::RiceMath::Knots::Braids>, L<Math::RiceMath::Knots::Bracket>,
L<Math::RiceMath::Knots::Alexander>, L<Math::RiceMath::Knots::Homfly>,
L<Math::RiceMath::Knots::Colorings>, L<Math::RiceMath::Knots::Dehornoy>,
L<Math::RiceMath::Knots::Moves>, L<Math::RiceMath::Knots::Error>.

L<Perl guide|https://github.com/ricemath/ricemath-knots/blob/HEAD/docs/perl.md>,
L<RiceMath|https://ricemath.com/>.

=head1 SUPPORT

Report faults at L<https://github.com/ricemath/ricemath-knots/issues>.
Read the module page at L<https://metacpan.org/pod/Math::RiceMath::Knots>.

=head1 AUTHOR

Kevin J. Rice E<lt>info@ricemath.comE<gt>

=head1 COPYRIGHT AND LICENSE

Copyright (c) 2026 Kevin J. Rice.
Licensed under MIT OR Apache-2.0, at your option. See the distribution LICENSE file.
L<https://justanyone.com> is the author's home page.

=cut
