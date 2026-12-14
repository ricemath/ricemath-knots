package main;
use strict;
use warnings;
use Test2::V0;
use Carp         qw(croak);
use File::Find   ();
use File::Spec   ();
use File::Temp   qw(tempfile);
use FindBin      ();
use Pod::Checker ();
use lib "$FindBin::Bin/../lib";
use Math::RiceMath::Knots ();

sub read_text {
    my ($path) = @_;
    open my $fh, '<', $path or croak "$path: $!";
    my $text = do { local $/ = undef; <$fh> };
    close $fh or croak "$path: $!";
    return $text;
}

my $dist = File::Spec->catdir( $FindBin::Bin, '..' );
my $lib  = File::Spec->catdir( $dist,         'lib' );
my @modules;
File::Find::find(
    {   no_chdir => 1,
        wanted   => sub { push @modules, $_ if -f $_ && m{[.]pm\z}xms },
    },
    $lib
);

# Given all shipped modules, when POD is checked, then syntax and standard sections pass.
ok( scalar @modules, 'distribution contains modules' );
for my $file ( sort @modules ) {
    my $diagnostics = q{};
    open my $sink, '>', \$diagnostics or croak "POD diagnostics: $!";
    my $checker = Pod::Checker->new( -warnings => 2 );
    $checker->parse_from_file( $file, $sink );
    close $sink or croak "POD diagnostics: $!";
    is( $checker->num_errors,   0, "$file has no POD errors" )   or diag($diagnostics);
    is( $checker->num_warnings, 0, "$file has no POD warnings" ) or diag($diagnostics);
    my $text = read_text($file);
    next if $file eq File::Spec->catfile( $lib, 'Math', 'RiceMath', 'Knots.pm' );

    for my $section (qw(NAME SYNOPSIS DESCRIPTION AUTHOR LICENSE)) {
        my ($body) = $text =~ m{^=head1[ \t]+\Q$section\E[ \t]*\n(.*?)(?=^=head1\b|^=cut\b|\z)}xms;
        ok( defined $body && $body =~ m{\S}xms, "$file has nonempty $section" );
    }
}

my $main = read_text( File::Spec->catfile( $lib, 'Math', 'RiceMath', 'Knots.pm' ) );
my ($pod) = $main =~ m{^__END__\s*\n(.*)\z}xms;
$pod //= q{};
my @required = (
    qw(NAME VERSION SYNOPSIS DESCRIPTION INSTALLATION EXPORTS FUNCTIONS ERRORS),
    'NUMBER TYPES AND ACCURACY',
    'SEE ALSO', 'SUPPORT', 'AUTHOR', 'COPYRIGHT AND LICENSE'
);
my $section_end = qr{(?=^=head[12]\b|^=cut\b|\z)}xms;
my @headings    = $pod =~ m{^=head1\s+([^\n]+)}xmsg;

# Given the public API, when headings are read, then sections are ordered and exports covered.
is( \@headings, \@required, 'all required main sections in order' );
like( $pod, qr{https://justanyone[.]com}xms, 'author homepage is present' );
for my $name (@Math::RiceMath::Knots::EXPORT_OK) {
    my ($body) = $pod =~ m{^=head2[ \t]+\Q$name\E[ \t]*\n(.*?)$section_end}xms;
    ok( defined $body && $body =~ m{\S}xms, "nonempty documentation for $name" );
}

# Given the synopsis, when executed by Perl, then it succeeds and prints calculated results.
my ($synopsis) = $pod =~ m{^=head1\s+SYNOPSIS\s*\n(.*?)^=head1}xms;
$synopsis //= q{};
my @code = $synopsis =~ m{^([ \t]+[^\n]*\n)}xmsg;
ok( scalar @code, 'synopsis has a verbatim code block' );
my ( $script, $path ) = tempfile( SUFFIX => '.pl', UNLINK => 1 );
print {$script} @code or croak "write synopsis: $!";
close $script         or croak "close synopsis: $!";
open my $run, '-|', $^X, '-I', $lib, $path or croak "run synopsis: $!";
my $output = do { local $/ = undef; <$run> };
ok( close($run), 'synopsis exits successfully' );
like( $output, qr{\S}xms, 'synopsis prints results' );
my $version = $Math::RiceMath::Knots::VERSION;
unlike( $output,   qr{\A\s*\Q$version\E\s*\z}xms, 'synopsis does more than print VERSION' );
unlike( $synopsis, qr{\$VERSION|\$Math::RiceMath::Knots::VERSION}xms, 'synopsis uses functions' );

# Given the shipped Changes file, when read, then it records the current version.
$version =~ s{\Av}{}xms;
my $changes = read_text( File::Spec->catfile( $dist, 'Changes' ) );
like( $changes, qr{(?<![\d.])v?\Q$version\E(?![\d.])}xms, 'Changes has current version' );

done_testing;
1;
