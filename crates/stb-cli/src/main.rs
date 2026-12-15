//! `stb-export`: the command-line front end of the track builder core.
//!
//! For now it only reports its version; the flat-oval export arrives with milestone M2.

fn main() {
    // Print the core version so CI can check the binary runs on every platform.
    println!("stb-export {}", stb_core::VERSION);
}
