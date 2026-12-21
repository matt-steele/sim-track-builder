//! Sim feedback channels (STBG-19): the engine-free half of what the Formula Libre runtime
//! feeds back into the world while cars drive. Material parameters say how each surface
//! behaves ([`material`]); track-space layers hold rubber and wear on the road ([`layer`]);
//! the wind field gives air speed anywhere ([`wind`]); and the channel interface ties them
//! together so the Godot side only converts types ([`channel`]).

pub mod channel;
pub mod layer;
pub mod material;
pub mod session;
pub mod set;
pub mod wind;
