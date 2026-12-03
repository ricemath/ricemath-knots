package Math::RiceMath::Knots;

use strict;
use warnings;

use Exporter 'import';

our $VERSION   = '0.1.0';
our @EXPORT_OK = ();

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

=head1 LICENSE

MIT OR Apache-2.0

=cut
