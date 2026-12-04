package main;
use strict;
use warnings;
use Test2::V0;
use FindBin ();
use lib "$FindBin::Bin/../lib", "$FindBin::Bin/lib";
use Fixture;
use Math::RiceMath::Knots ();
my $Pd    = Math::RiceMath::Knots::PdCode();
my %COUNT = (
    homfly_polynomial       => 72,
    braid_index_lower_bound => 65,
    mirror                  => 72,
    seifert_circle_count    => 72,
    is_alternating          => 72,
    kink_count              => 23,
    remove_kinks            => 23
);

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
    my $pd   = $Pd->new( Fixture::crossings( $r->{pd} ) );
    my $call = Math::RiceMath::Knots->can($f);
    if ( $f eq 'remove_kinks' ) {
        my ( $out, $extra ) = $call->($pd);
        return [ @{ diagram($out) }, $extra ];
    }
    my $v = $call->($pd);
    return polynomial($v) if $f eq 'homfly_polynomial';
    return diagram($v)    if $f eq 'mirror';
    return [ 0 + $v ];
}

# Given generated rows, when each API runs, then both independent routes match exactly.
subtest 'fixture replay' => sub {
    my %counts;
    for my $file ( 'tests/fixtures/exact.tsv',
        map {"tests/data/$_.tsv"} qw(adequacy arf braid_index burau coloring_mod kinks) )
    {
        for my $r ( @{ Fixture::read_file("$FindBin::Bin/../../$file") } ) {
            next if !exists $COUNT{ $r->{function} };
            my $got   = eval { run_row($r) };
            my $err   = $@;
            my $label = "$r->{function} $r->{case}";
            if ( defined $r->{error} ) {
                ok( Fixture::error_ok( $r->{error}, $err ), $label ) or diag("$err");
            }
            else {
                for my $route ( grep { defined $r->{$_} } qw(o x) ) {
                    ok( $got && Fixture::exact_ok( $got, $r->{$route} ), "$label $route" )
                        or diag("$err");
                }
            }
            $counts{ $r->{function} }++;
        }
    }
    is( \%counts, \%COUNT, 'all 399 fixture rows replayed' );
};

# Given boundary diagrams from the Rust tests, when called, then each API keeps its convention.
subtest 'edge inputs' => sub {
    my $u = $Pd->unknot;
    is( polynomial( Math::RiceMath::Knots::homfly_polynomial($u) ),
        [ 0, 0, 1, 1, 1 ],
        'unknot polynomial'
    );
    is( Math::RiceMath::Knots::braid_index_lower_bound($u), 1,   'unknot bound' );
    is( diagram( Math::RiceMath::Knots::mirror($u) ),       [0], 'empty mirror' );
    is( Math::RiceMath::Knots::seifert_circle_count($u),    1,   'empty Seifert count' );
    ok( Math::RiceMath::Knots::is_alternating($u), 'empty alternating' );
    is( Math::RiceMath::Knots::kink_count($u), 0, 'empty kink count' );
    my ( $out, $extra ) = Math::RiceMath::Knots::remove_kinks($u);
    is( [ @{ diagram($out) }, $extra ], [ 0, 0 ], 'empty removal' );
    my $k = $Pd->new( [ [ 1, 1, 2, 2 ] ] );
    is( polynomial( Math::RiceMath::Knots::homfly_polynomial($k) ),
        [ 0, 0, 1, 1, 1 ],
        'kink polynomial'
    );
    is( Math::RiceMath::Knots::kink_count($k), 1, 'one kink' );
    ( $out, $extra ) = Math::RiceMath::Knots::remove_kinks($k);
    is( [ @{ diagram($out) }, $extra ], [ 0, 0 ], 'kink removed' );
};

# Given a 21-crossing diagram, when either invariant runs, then its pd limit is enforced.
subtest 'crossing limit and identities' => sub {
    my $b     = Math::RiceMath::Knots::BraidWord()->new( 2, [ (1) x 21 ] );
    my $large = Math::RiceMath::Knots::braid_closure($b);
    for my $f (qw(homfly_polynomial braid_index_lower_bound)) {
        my $ok  = eval { Math::RiceMath::Knots->can($f)->($large); 1 };
        my $err = $@;
        ok( !$ok && Fixture::error_ok( 'InvalidInput:pd', $err ), "$f limit" );
    }
    for my $letters ( [1], [ 1, 1 ], [ 1, 1, 1 ], [ -1, -1, -1 ] ) {
        my $pd = Math::RiceMath::Knots::braid_closure(
            Math::RiceMath::Knots::BraidWord()->new( 2, $letters ) );
        my $image = Math::RiceMath::Knots::mirror($pd);
        is( diagram( Math::RiceMath::Knots::mirror($image) ), diagram($pd), 'mirror twice' );
        is( Math::RiceMath::Knots::seifert_circle_count($pd), 2, 'closed braid circles' );
        my ( $out, $extra ) = Math::RiceMath::Knots::remove_kinks($pd);
        is( Math::RiceMath::Knots::kink_count($out), 0, 'removal leaves no kink' );
        my ( $again, $circles ) = Math::RiceMath::Knots::remove_kinks($out);
        is( [ @{ diagram($again) }, $circles ], [ @{ diagram($out) }, 0 ], 'removal idempotent' );
    }
};

done_testing;
1;
