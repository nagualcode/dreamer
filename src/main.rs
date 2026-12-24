//! Dreamer on its own, without a host.
use dreamer::Plugin;

fn main() {
    truce_standalone::run::<Plugin>();
}
