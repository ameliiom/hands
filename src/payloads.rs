//! What crosses the network: the server tells each player's client which hotbar slots hold a
//! tool about to break, so the client blinks them. Registered (version "1", optional) in `register`.
use mod_api::{PayloadCodec, ToClient, VarInt};
use std::sync::OnceLock;

/// Server → client: bits 0 to 8, the hotbar slots whose tool is about to break.
#[derive(PayloadCodec, Clone, Debug, PartialEq)]
pub struct Worn {
    pub slots: VarInt,
}

pub static WORN: OnceLock<ToClient<Worn>> = OnceLock::new();
