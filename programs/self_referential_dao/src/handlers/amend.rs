use anchor_lang::prelude::*;

use crate::{error::ErrorCode, self_referential_dao::Amend, state::AmendmentEvent};

/// Amends a charter by installing its pending verdict as the constitution's new
/// phase. This is the self-reference operation: `Gov L = orbitProjection ⋙
/// L.functor` read back as a local rule, the on-chain `⟦amend⟧ = Gov`. No MPC is
/// needed; the verdict was already produced by `adjudicate`.
///
/// The amendment is a fixed point (self-constituting) when the new phase equals
/// the prior phase: governing the constitution returned it (`IsSelfConstituting`).
/// A consensus verdict (disordered) installed on a disordered charter is such a
/// fixed point; a fork verdict (ordered) moves the phase, so it is not a fixed
/// point of the prior constitution (mirroring `nonzero_phase_not_fixpoint`).
///
/// # Arguments
/// * `id` - the charter id to amend (also derives the charter PDA)
pub fn amend(ctx: Context<Amend>, id: u32) -> Result<()> {
    require!(
        ctx.accounts.payer.key() == ctx.accounts.charter_account.authority,
        ErrorCode::InvalidAuthority
    );

    // Consume the pending verdict; its absence means there is nothing to amend
    // (no adjudication since the last amendment, or an impossible charter).
    let verdict = ctx
        .accounts
        .charter_account
        .pending_verdict
        .ok_or(ErrorCode::NoPendingVerdict)?;

    // `Gov L` for the constant constitution is the verdict phase itself.
    let new_phase = verdict;
    let self_constituting = new_phase == ctx.accounts.charter_account.phase;
    let new_epoch = ctx.accounts.charter_account.epoch.saturating_add(1);

    ctx.accounts.charter_account.phase = new_phase;
    ctx.accounts.charter_account.epoch = new_epoch;
    ctx.accounts.charter_account.self_constituting = self_constituting;
    ctx.accounts.charter_account.pending_verdict = None;

    emit!(AmendmentEvent {
        id,
        epoch: new_epoch,
        self_constituting,
        phase: new_phase,
    });

    Ok(())
}
