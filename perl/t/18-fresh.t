package main;
use strict;
use warnings;
use Test2::V0;
use FindBin      ();
use Math::BigInt ();
use lib "$FindBin::Bin/../lib", "$FindBin::Bin/lib";
use Fixture;
use Math::RiceMath::Knots ();

# Replay of every row of tests/sverif/generated/fresh_points.tsv (generator values) for each
# function that the package exports. A diagram input is the braid closure of the row braid,
# as in capi/tests/replay.rs.
my $Br       = Math::RiceMath::Knots::BraidWord();
my %CLASS    = map { $_ => 1 } qw(BraidWord PdCode Roles LaurentPoly Poly2);
my %EXPORTED = map { $_ => 1 } grep { !$CLASS{$_} } @Math::RiceMath::Knots::EXPORT_OK;
my %BRAID_INPUT
    = map { $_ => 1 } qw(braid_closure exponent_sum handle_reduce is_trivial_braid burau_matrix);
my %PAIR = map { $_ => 1 } qw(braids_equal sigma_compare);
my %LAURENT
    = map { $_ => 1 } qw(alexander_polynomial conway_polynomial kauffman_bracket jones_polynomial);
my $FRESH_FUNCTIONS = 31;

sub laurent { my ($p) = @_; return $p->is_zero ? [] : [ $p->low_exponent, @{ $p->coefficients } ] }

sub diagram {
    my ($pd) = @_;
    return [
        $pd->crossing_count,
        map { ( @{ $pd->crossings->[$_] }, $pd->sign($_) ) } 0 .. $pd->crossing_count - 1
    ];
}

sub polynomial {
    my ($p) = @_;
    return [] if $p->is_zero;
    my ( $vl, $vh ) = @{ $p->v_range };
    my ( $zl, $zh ) = @{ $p->z_range };
    my @coefficients;
    for my $v ( $vl .. $vh ) {
        push @coefficients, map { $p->coefficient( $v, $_ ) } $zl .. $zh;
    }
    return [ $vl, $zl, $vh - $vl + 1, $zh - $zl + 1, @coefficients ];
}

sub run_row {
    my ($r)  = @_;
    my $f    = $r->{function};
    my $call = Math::RiceMath::Knots->can($f);
    my $a    = $Br->new( Fixture::braid( $r->{braid}, 0 ) );
    if ( $PAIR{$f} ) {
        return [ 0 + $call->( $a, $Br->new( Fixture::braid( $r->{braid}, 1 ) ) ) ];
    }
    if ( $f eq 'burau_matrix' ) {
        my $n   = $a->strands;
        my @out = map { Math::RiceMath::Knots::LaurentPoly()->one } 1 .. $n * $n;
        $call->( $a, \@out );
        return [ $n, map { ( scalar @{ $_->coefficients }, @{ laurent($_) } ) } @out ];
    }
    if ( $BRAID_INPUT{$f} ) {
        my $v = $call->($a);
        return diagram($v)                       if $f eq 'braid_closure';
        return [ $v->strands, @{ $v->letters } ] if $f eq 'handle_reduce';
        return [ 0 + $v ];
    }
    my $pd   = Math::RiceMath::Knots::braid_closure($a);
    my @ints = defined $r->{ints} ? split m{;}xms, $r->{ints} : ();
    if ( $f eq 'remove_kinks' ) {
        my ( $out, $extra ) = $call->($pd);
        return [ @{ diagram($out) }, $extra ];
    }
    my $v = $call->( $pd, @ints );
    return laurent($v)    if $LAURENT{$f};
    return polynomial($v) if $f eq 'homfly_polynomial';
    return diagram($v)    if $f eq 'mirror';
    return [ $v ? "$v" : 0 ];
}

# Exact integer comparison; fox counts can pass 2**53, so each value is a Math::BigInt.
sub same {
    my ( $got, $want ) = @_;
    my @w = defined $want ? split m{;}xms, $want : ();
    return 0 if @{$got} != @w;
    return !grep { Math::BigInt->new("$got->[$_]") != Math::BigInt->new( $w[$_] ) } 0 .. $#w;
}

# Given the generated fresh points, when each exported function runs, then every row equals the generator.
subtest 'fresh points replay' => sub {
    my %counts;
    my $rows = Fixture::read_file("$FindBin::Bin/../../tests/sverif/generated/fresh_points.tsv");
    for my $r ( @{$rows} ) {
        next if !$EXPORTED{ $r->{function} };
        my $got = eval { run_row($r) };
        my $err = $@;
        ok( $got && same( $got, $r->{o} ), "$r->{function} $r->{braid}" )
            or diag( $got ? "got @{$got}" : "$err" );
        $counts{ $r->{function} }++;
    }
    is( scalar keys %counts, $FRESH_FUNCTIONS, 'functions with fresh rows' );
    ok( $counts{arf_invariant} && $counts{fox_coloring_count_mod}, 'arf and coloring mod rows' );
    my $total = 0;
    $total += $_ for values %counts;
    note("fresh rows: $total");
};

done_testing;

1;
