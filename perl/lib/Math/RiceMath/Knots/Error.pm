package Math::RiceMath::Knots::Error;

use strict;
use warnings;

use overload
    q{""}    => \&stringify,
    fallback => 1;

our $VERSION = '0.1.0';

sub new {
    my ( $class, %arg ) = @_;
    return bless {%arg}, $class;
}

sub throw {
    my ( $class, %arg ) = @_;
    die $class->new(%arg);
}

sub kind    { return $_[0]->{kind} }
sub message { return $_[0]->{message} }
sub name    { return $_[0]->{name} }
sub reason  { return $_[0]->{reason} }

sub stringify { return $_[0]->{message} }

## no critic (Modules::ProhibitMultiplePackages) -- one subclass per Rust Error variant
package Math::RiceMath::Knots::Error::InvalidInput;
our @ISA = ('Math::RiceMath::Knots::Error');

sub throw {
    my ( $class, $name, $reason ) = @_;
    die $class->new(
        kind    => 'InvalidInput',
        name    => $name,
        reason  => $reason,
        message => "invalid input $name: $reason",
    );
}

package Math::RiceMath::Knots::Error::NoValue;
our @ISA = ('Math::RiceMath::Knots::Error');

sub throw {
    my ( $class, $reason ) = @_;
    die $class->new( kind => 'NoValue', reason => $reason, message => "no value: $reason" );
}

1;

__END__

=head1 NAME

Math::RiceMath::Knots::Error - error classes of the knots port

=head1 SYNOPSIS

    use Math::RiceMath::Knots::Error;
    Math::RiceMath::Knots::Error::InvalidInput->throw( 'pd', 'reason' );

=head1 DESCRIPTION

C<InvalidInput> has the fields C<name> and C<reason>; C<NoValue> has C<reason>.
Both stringify like the Rust C<Display> of the C<Error> type.

=head1 METHODS

=head2 new

Makes an error object from the fields.

=head2 throw

Dies with a new error object.

=head2 kind

The variant name.

=head2 message

The text of the error.

=head2 name

The argument name of an C<InvalidInput> error.

=head2 reason

What is wrong.

=head2 stringify

The text of the error.

=cut
