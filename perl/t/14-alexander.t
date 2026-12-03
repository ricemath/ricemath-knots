package main;

use strict;
use warnings;

use Test2::V0;
use FindBin ();
use lib "$FindBin::Bin/../lib", "$FindBin::Bin/lib";
use Fixture;
use Math::RiceMath::Knots::Alexander;
use Math::RiceMath::Knots::Braid;
use Math::RiceMath::Knots::Braids;
use Math::RiceMath::Knots::Pd;

my $Pd = 'Math::RiceMath::Knots::Pd::PdCode';
my $Br = 'Math::RiceMath::Knots::Braid';
my $Al = 'Math::RiceMath::Knots::Alexander';
my $Bs = 'Math::RiceMath::Knots::Braids';

sub laurent {
    my ($p) = @_;
    return $p->is_zero ? [] : [ $p->low_exponent, @{ $p->coefficients } ];
}

sub closure {
    my ($b) = @_;
    my $pd = $Bs->can('braid_closure')->($b);
    return [ $pd->crossing_count, map { ( @{ $pd->crossings->[$_] }, $pd->sign($_) ) } 0 .. $pd->crossing_count - 1 ];
}

my %RUN = (
    alexander_polynomial => sub { laurent( $Al->can('alexander_polynomial')->( $Pd->new( Fixture::crossings( $_[0]{pd} ) ) ) ) },
    conway_polynomial    => sub { laurent( $Al->can('conway_polynomial')->( $Pd->new( Fixture::crossings( $_[0]{pd} ) ) ) ) },
    knot_determinant     => sub { [ $Al->can('knot_determinant')->( $Pd->new( Fixture::crossings( $_[0]{pd} ) ) ) ] },
    arf_invariant        => sub { [ $Al->can('arf_invariant')->( $Pd->new( Fixture::crossings( $_[0]{pd} ) ) ) ] },
    braid_closure        => sub { closure( $Br->new( Fixture::braid( $_[0]{braid}, 0 ) ) ) },
    exponent_sum         => sub { [ $Bs->can('exponent_sum')->( $Br->new( Fixture::braid( $_[0]{braid}, 0 ) ) ) ] },
);

sub replay {
    my ( $file, @names ) = @_;
    my $rows = Fixture::read_file("$FindBin::Bin/../../$file");
    my $n    = 0;
    for my $row ( grep { exists $RUN{ $_->{function} } } @{$rows} ) {
        my $got   = eval { $RUN{ $row->{function} }->($row) };
        my $err   = $got ? undef : $@;
        my $label = "$row->{function} $row->{case}";
        if ( defined $row->{error} ) {
            ok( Fixture::error_ok( $row->{error}, $err ), $label ) or diag("got $err");
        }
        else {
            ok( $got && Fixture::exact_ok( $got, $row->{o} ), $label ) or diag("got @{[$err // '']}");
        }
        $n++;
    }
    return $n;
}

my $replayed = replay('tests/fixtures/exact.tsv') + replay('tests/data/arf.tsv');
ok( $replayed > 300, "replayed $replayed fixture rows" );

subtest 'edge inputs' => sub {
    my $trefoil = $Pd->new( [ [ 4, 2, 5, 1 ], [ 2, 6, 3, 5 ], [ 6, 4, 1, 3 ] ] );
    is( laurent( $Al->can('alexander_polynomial')->( $Pd->unknot ) ), [ 0, 1 ], 'unknot polynomial' );
    is( laurent( $Al->can('alexander_polynomial')->($trefoil) ),      [ -1, 1, -1, 1 ], 'trefoil' );
    is( $Al->can('knot_determinant')->($trefoil), 3, 'trefoil determinant' );
    is( $Al->can('arf_invariant')->($trefoil),    1, 'trefoil Arf' );
    my $hopf = $Pd->new( [ [ 3, 2, 4, 1 ], [ 2, 3, 1, 4 ] ] );
    my $e = eval { $Al->can('knot_determinant')->($hopf); 1 } ? undef : $@;
    is( [ $e->kind, $e->name ], [ 'InvalidInput', 'pd' ], 'link refused' );
    is( $Bs->can('exponent_sum')->( $Br->new( 3, [ 1, -2, -2 ] ) ), -1, 'exponent sum' );
    $e = eval { $Bs->can('braid_closure')->( $Br->new( 3, [1] ) ); 1 } ? undef : $@;
    is( $e->name, 'b', 'untouched strand' );
};

done_testing;
