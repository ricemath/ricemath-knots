package Math::RiceMath::Knots;

use strict;
use warnings;

use Exporter 'import';

use Math::RiceMath::Knots::Error;
use Math::RiceMath::Knots::Braid;
use Math::RiceMath::Knots::Pd;

our $VERSION   = '0.1.0';
our @EXPORT_OK = qw(BraidWord PdCode Roles);

sub BraidWord { return 'Math::RiceMath::Knots::Braid' }
sub PdCode    { return 'Math::RiceMath::Knots::Pd::PdCode' }
sub Roles     { return 'Math::RiceMath::Knots::Pd::Roles' }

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

=head1 FUNCTIONS

=head2 BraidWord

The class name of the braid word type.

=head2 PdCode

The class name of the PD code type.

=head2 Roles

The class name of the crossing roles type.

=head1 LICENSE

MIT OR Apache-2.0

=cut
