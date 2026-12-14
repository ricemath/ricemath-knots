package main;

use strict;
use warnings;

use Test2::V0;
use Carp       qw(croak);
use File::Find ();
use File::Spec ();
use FindBin    ();
use version     ();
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
@files = sort grep { !m{\A(?:META\.(?:yml|json)|MYMETA\.(?:yml|json)|Makefile|Makefile\.old|pm_to_blib|blib/.*)\z}xms } @files;

open my $mf, '<', File::Spec->catfile( $perl_dir, 'MANIFEST' ) or croak "MANIFEST: $!";
my @listed = sort grep { length && !m{\A(?:META\.(?:yml|json)|MYMETA\.(?:yml|json))\z}xms }
    map {s/\s+\z//xmsr} <$mf>;
close $mf or croak "MANIFEST: $!";

is( \@listed, \@files, 'MANIFEST lists exactly the files of perl/' );
for my $name (@listed) {
    ok( -f File::Spec->catfile( $perl_dir, $name ), "MANIFEST line exists: $name" );
}

my $cargo = File::Spec->catfile( $perl_dir, File::Spec->updir, 'Cargo.toml' );
ok( lives { require Math::RiceMath::Knots }, 'module loads' );
ok( version::is_strict($Math::RiceMath::Knots::VERSION), 'VERSION is strict' );
if ( -f $cargo ) {
    open my $cf, '<', $cargo or croak "Cargo.toml: $!";
    my $cargo_version;
    while ( my $line = <$cf> ) {
        if ( $line =~ m{\A version \s* = \s* "([^"]+)"}xms ) { $cargo_version = $1; last }
    }
    close $cf or croak "Cargo.toml: $!";
    is( $Math::RiceMath::Knots::VERSION =~ s{\Av}{}xmsr, $cargo_version, 'VERSION equals Cargo.toml' );
}

my $source_fixtures = File::Spec->catdir( $perl_dir, File::Spec->updir, 'tests', 'fixtures' );
if ( -d $source_fixtures ) {
    my $bundled = File::Spec->catdir( $perl_dir, 't', 'fixtures' );
    opendir my $dh, $bundled or croak "fixtures: $!";
    my @names = sort grep { -f File::Spec->catfile( $bundled, $_ ) } readdir $dh;
    closedir $dh or croak "fixtures: $!";
    ok( scalar @names, 'fixtures are bundled' );
    for my $name (@names) {
        my @pair = map {
            open my $fh, '<:raw', File::Spec->catfile( $_, $name ) or croak "$name: $!";
            my $bytes = do { local $/ = undef; <$fh> };
            close $fh or croak "$name: $!";
            $bytes;
        } $bundled, $source_fixtures;
        ok( $pair[0] eq $pair[1], "fixture $name equals tests/fixtures" );
    }
}

done_testing;

1;
