package Math::RiceMath::Knots::Diagram;
use strict;
use warnings;
use Math::RiceMath::Knots::Error;
our $VERSION = '0.1.0';
sub component_count { my ($pd) = @_; return $pd->component_count }

sub writhe {
    my ($pd) = @_;
    my $sum = 0;
    $sum += $pd->sign($_) for 0 .. $pd->crossing_count - 1;
    return $sum;
}

sub linking_number {
    my ( $pd, $i, $j ) = @_;
    my $invalid = 'Math::RiceMath::Knots::Error::InvalidInput';
    $invalid->throw( 'i', 'must be below component count' ) if $i < 0 || $i >= $pd->component_count;
    $invalid->throw( 'j', 'must differ from i and be below component count' )
        if $j < 0 || $j >= $pd->component_count || $j == $i;
    my $sum = 0;
    for my $x ( 0 .. $pd->crossing_count - 1 ) {
        my $r = $pd->roles($x);
        my ( $u, $o ) = map { $pd->component_of( $r->{$_} ) } qw(under_in over_in);
        $sum += $r->{positive} ? 1 : -1 if ( $u == $i && $o == $j ) || ( $u == $j && $o == $i );
    }
    return $sum / 2;
}
1;
__END__
=head1 NAME

Math::RiceMath::Knots::Diagram - signed diagram invariants

=head1 FUNCTIONS

C<component_count(pd)> counts components; the empty code is one unknot.
C<writhe(pd)> sums crossing signs. C<linking_number(pd, i, j)> sums signs
between distinct zero-based components and divides by two. Invalid indices
throw C<InvalidInput:i> or C<InvalidInput:j>, checked in that order.

=cut
