use anchor_lang::prelude::*;
use arcium_anchor::prelude::*;
use arcium_client::idl::arcium::types::CallbackAccount;

use crate::{
    error::ErrorCode,
    self_referential_dao::{
        Adjudicate, AdjudicateCallback, AdjudicateOutput, InitAdjudicateCompDef,
    },
    state::{AdjudicationEvent, Charter, Fate},
};

/// One-off job to create the computation definition for `adjudicate` in
/// encrypted-ixs/src/lib.rs. Must be called once before adjudicating.
pub fn init_adjudicate_comp_def(ctx: Context<InitAdjudicateCompDef>) -> Result<()> {
    init_comp_def(ctx.accounts, None, None)?;
    Ok(())
}

/// Adjudicates a charter: classifies its fate and produces a verdict.
///
/// Only the founder may adjudicate. MPC reveals the symmetry-broken branch (the
/// dominant colour) of the confidential aggregate. Which regime the charter is
/// in (Impossibility / Consensus / Fork) is decided on-chain in the callback,
/// from the charter's public constitution alone, so the operational classifier
/// matches `self_governance_trichotomy`: the regime is a property of `(act, F)`,
/// not of the realization.
///
/// # Arguments
/// * `id` - the charter id to adjudicate
pub fn adjudicate(ctx: Context<Adjudicate>, computation_offset: u64, id: u32) -> Result<()> {
    require!(
        ctx.accounts.payer.key() == ctx.accounts.charter_account.authority,
        ErrorCode::InvalidAuthority
    );

    msg!("Adjudicating charter with id {}", id);

    // Offset to the encrypted tally: discriminator + 1 bump byte. `try_from`
    // (not `as`) for the usize -> u32 narrowing; the value is 9 so it never fails.
    let tally_offset = u32::try_from(Charter::DISCRIMINATOR.len() + 1)
        .map_err(|_| ErrorCode::TallyOffsetOverflow)?;

    let computation_args = ArgBuilder::new()
        .plaintext_u128(ctx.accounts.charter_account.nonce)
        .account(
            ctx.accounts.charter_account.key(),
            tally_offset,
            32 * 3, // 3 encrypted per-colour counters, each a 32-byte ciphertext.
        )
        .build();

    ctx.accounts.sign_pda_account.bump = ctx.bumps.sign_pda_account;

    queue_computation(
        ctx.accounts,
        computation_offset,
        computation_args,
        vec![AdjudicateCallback::callback_ix(
            computation_offset,
            &ctx.accounts.mxe_account,
            &[CallbackAccount {
                pubkey: ctx.accounts.charter_account.key(),
                is_writable: true,
            }],
        )?],
        1,
        0,
    )?;
    Ok(())
}

pub fn adjudicate_callback(
    ctx: Context<AdjudicateCallback>,
    output: SignedComputationOutputs<AdjudicateOutput>,
) -> Result<()> {
    let AdjudicateOutput {
        field_0: dominant_colour,
    } = output.verify_output(
        &ctx.accounts.cluster_account,
        &ctx.accounts.computation_account,
    )?;

    // The fate is a public property of the constitution; the verdict combines it
    // with the revealed branch. Impossibility yields no verdict (`govObj = none`).
    let fate = Fate::classify(
        ctx.accounts.charter_account.constitution_kind,
        ctx.accounts.charter_account.beta,
    );
    let m_star = ctx.accounts.charter_account.beta.m_star();
    let id = ctx.accounts.charter_account.id;

    ctx.accounts.charter_account.pending_verdict = fate.verdict(dominant_colour);

    emit!(AdjudicationEvent {
        id,
        fate,
        dominant_colour,
        m_star,
    });

    Ok(())
}
