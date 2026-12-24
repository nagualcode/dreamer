//! D-Town on its own, without a host.
use d_town::Plugin;

fn main() {
    truce_standalone::run::<Plugin>();
}
