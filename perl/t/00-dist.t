package main;

use strict;
use warnings;

use Test2::V0;
use Carp       qw(croak);
use File::Find ();
use File::Spec ();
use FindBin    ();
use lib "$FindBin::Bin/../lib";

my $perl_dir = File::Spec->catdir( $FindBin::Bin, File::Spec->updir );

my @files;
File::Find::find(
    {   no_chdir => 1,
        wanted   => sub {
            return if -d $_;
            my $rel = File::Spec->abs2rel( $_, $perl_dir );
            $rel =~ s{\\}{/}gxms;
            push @files, $rel;
        },
    },
    $perl_dir
);
@files = sort @files;

open my $mf, '<', File::Spec->catfile( $perl_dir, 'MANIFEST' ) or croak "MANIFEST: $!";
my @listed = sort grep {length} map {s/\s+\z//xmsr} <$mf>;
close $mf or croak "MANIFEST: $!";

is( \@listed, \@files, 'MANIFEST lists exactly the files of perl/' );
for my $name (@listed) {
    ok( -f File::Spec->catfile( $perl_dir, $name ), "MANIFEST line exists: $name" );
}

my $cargo = File::Spec->catfile( $perl_dir, File::Spec->updir, 'Cargo.toml' );
open my $cf, '<', $cargo or croak "Cargo.toml: $!";
my $cargo_version;
while ( my $line = <$cf> ) {
    if ( $line =~ m{\A version \s* = \s* "([^"]+)"}xms ) { $cargo_version = $1; last }
}
close $cf or croak "Cargo.toml: $!";

ok( lives { require Math::RiceMath::Knots }, 'module loads' );
is( $Math::RiceMath::Knots::VERSION, $cargo_version, 'VERSION equals Cargo.toml' );

done_testing;

1;
