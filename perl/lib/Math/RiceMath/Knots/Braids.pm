package Math::RiceMath::Knots::Braids;

use strict;
use warnings;
use Math::RiceMath::Knots::Error;
use Math::RiceMath::Knots::Pd;

our $VERSION = '0.1.0';

my $MAX_STRANDS = 16;

sub _check_touched {
    my ($b) = @_;
    my %touched;
    for my $l ( @{ $b->letters } ) {
        $touched{ abs($l) - 1 } = $touched{ abs $l } = 1;
    }
    for my $p ( 0 .. $b->strands - 1 ) {
        next if $touched{$p};
        Math::RiceMath::Knots::Error::InvalidInput->throw( 'b',
            'every strand position must take part in a letter' );
    }
    return;
}

sub _roles {
    my ( $l, $a_in, $b_in, $a_out, $b_out ) = @_;
    my $roles = 'Math::RiceMath::Knots::Pd::Roles';
    return $roles->new(
        under_in  => $b_in,
        under_out => $b_out,
        over_in   => $a_in,
        over_out  => $a_out,
        positive  => 1
    ) if $l > 0;
    return $roles->new(
        under_in  => $a_in,
        under_out => $a_out,
        over_in   => $b_in,
        over_out  => $b_out,
        positive  => 0
    );
}

sub braid_closure {
    my ($b) = @_;
    my $n = $b->strands;
    _check_touched($b);
    my @cur   = 1 .. $MAX_STRANDS;
    my @first = @cur;
    my $fresh = $n + 1;
    my @roles;
    for my $l ( @{ $b->letters } ) {
        my $i = abs($l) - 1;
        my ( $a_out, $b_out ) = ( $fresh, $fresh + 1 );
        push @roles, _roles( $l, $cur[$i], $cur[ $i + 1 ], $a_out, $b_out );
        $fresh += 2;
        ( $cur[ $i + 1 ], $cur[$i] ) = ( $a_out, $b_out );
    }
    for my $p ( 0 .. $n - 1 ) {
        for my $r (@roles) {
            for my $e (qw(under_out over_out)) {
                $r->{$e} = $first[$p] if $r->{$e} == $cur[$p];
            }
        }
    }
    return Math::RiceMath::Knots::Pd::PdCode->from_oriented( \@roles );
}

sub exponent_sum {
    my ($b) = @_;
    my $sum = 0;
    $sum += $_ > 0 ? 1 : -1 for @{ $b->letters };
    return $sum;
}

1;

__END__

=head1 NAME

Math::RiceMath::Knots::Braids - closure of a braid word and its exponent sum

=head1 SYNOPSIS

    use Math::RiceMath::Knots::Braids;
    my $pd = Math::RiceMath::Knots::Braids::braid_closure($word);

=head1 DESCRIPTION

Port of the Rust module C<braids>.

=head1 FUNCTIONS

=head2 braid_closure

The closure of a braid word as a C<PdCode>. Every strand position must take part in a
letter, else an C<InvalidInput> error named C<b> is thrown.

=head2 exponent_sum

The number of positive letters minus the number of negative letters.

=cut
