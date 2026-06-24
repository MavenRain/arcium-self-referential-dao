use anchor_lang::prelude::*;

use crate::state::governance::{Fate, OrderParameter, Phase};

/// Emitted when a ballot is folded into the confidential aggregate.
#[event]
pub struct BallotEvent {
    pub timestamp: i64,
}

/// Emitted when a charter is adjudicated: the fate it lands in and the verdict
/// the anonymous aggregate produced. `dominant_colour` is the revealed
/// symmetry-broken branch and is meaningful only for `Fate::Fork`; `m_star` is
/// the equilibrium order-parameter magnitude `(beta - 1)/beta`.
#[event]
pub struct AdjudicationEvent {
    pub id: u32,
    pub fate: Fate,
    pub dominant_colour: u8,
    pub m_star: OrderParameter,
}

/// Emitted when a charter amends itself: the new epoch, the phase the
/// constitution now realizes, and whether that amendment was a fixed point
/// (self-constituting, i.e. governing the constitution returned it).
#[event]
pub struct AmendmentEvent {
    pub id: u32,
    pub epoch: u64,
    pub self_constituting: bool,
    pub phase: Phase,
}
