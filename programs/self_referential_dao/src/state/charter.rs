use anchor_lang::prelude::*;

use crate::state::governance::{BetaPressure, ConstitutionKind, Phase};

/// A self-referential DAO charter.
///
/// The on-chain representation of a `DAORep (act, F)` together with the phase it
/// has currently realized and its running self-amendment state. Its denotation
/// is the aggregation type `Aggregation act F` (the universal anonymous lift of
/// local choices to one global verdict); this account is one running instance.
/// Nothing here is a ballot-as-bytes the verdict reads directly: the verdict is
/// the orbit-projection aggregate of the confidential tally.
#[account]
#[derive(InitSpace)]
pub struct Charter {
    /// PDA bump seed.
    pub bump: u8,
    /// Encrypted per-colour occupation: the realized order parameter, three
    /// 32-byte ciphertexts. MUST remain the first field after `bump` so the MPC
    /// `account(...)` argument reads it at offset `discriminator + 1`.
    pub tally: [[u8; 32]; 3],
    /// Cryptographic nonce for the encrypted tally.
    pub nonce: u128,
    /// Unique identifier for this charter.
    pub id: u32,
    /// The founder; only they may adjudicate and amend.
    pub authority: Pubkey,
    /// Coordination pressure `beta` (the single public constitutional knob).
    pub beta: BetaPressure,
    /// Whether the constitution is anonymous (admits aggregation) or labelled
    /// (non-orbit-constant, hence impossible).
    pub constitution_kind: ConstitutionKind,
    /// The phase the charter has currently settled into. Founded disordered.
    pub phase: Phase,
    /// The verdict produced by the latest adjudication, awaiting amendment.
    /// `None` once consumed by `amend`, and whenever the last adjudication was
    /// impossible. This is the bridge from `adjudicate` to `amend`.
    pub pending_verdict: Option<Phase>,
    /// Governance epoch: the number of amendments applied.
    pub epoch: u64,
    /// Whether the last amendment was a fixed point (self-constituting): the
    /// verdict reproduced the prior phase, so governing the constitution
    /// returned it (`IsSelfConstituting`).
    pub self_constituting: bool,
    /// Human-readable charter question / descriptor (max 96 characters).
    #[max_len(96)]
    pub descriptor: String,
}
