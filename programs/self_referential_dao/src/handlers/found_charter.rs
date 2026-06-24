use anchor_lang::prelude::*;
use arcium_anchor::prelude::*;
use arcium_client::idl::arcium::types::CallbackAccount;

use crate::{
    error::ErrorCode,
    self_referential_dao::{
        FoundCharter, FoundCharterCallback, FoundCharterCompDef, FoundCharterOutput,
    },
    state::{
        governance::{BetaPressure, ConstitutionKind, Phase},
        Charter,
    },
};

/// One-off job to create the computation definition for `found_charter` in
/// encrypted-ixs/src/lib.rs. Must be called once before founding any charter.
pub fn init_found_charter_comp_def(ctx: Context<FoundCharterCompDef>) -> Result<()> {
    init_comp_def(ctx.accounts, None, None)?;
    Ok(())
}

/// Founds a self-referential DAO charter (a `DAORep (act, F)`).
///
/// The constitution is fixed at founding by two public knobs: the coordination
/// pressure `beta = beta_numerator / beta_denominator`, and whether it is
/// `labelled` (colour-discriminating, hence non-anonymous and impossible) or
/// anonymous. The charter is founded in the disordered phase with an encrypted
/// all-zero order parameter, initialized through MPC.
///
/// # Arguments
/// * `id` - unique identifier for this charter
/// * `descriptor` - the human-readable charter question
/// * `beta_numerator` / `beta_denominator` - the coordination pressure (den > 0)
/// * `labelled` - true to found a non-anonymous (impossible) constitution
/// * `nonce` - cryptographic nonce for the encrypted order parameter
// The argument list mirrors the Anchor instruction signature (one param per
// constitutional field), so the count is inherent, not a refactor smell.
#[allow(clippy::too_many_arguments)]
pub fn found_charter(
    ctx: Context<FoundCharter>,
    computation_offset: u64,
    id: u32,
    descriptor: String,
    beta_numerator: u64,
    beta_denominator: u64,
    labelled: bool,
    nonce: u128,
) -> Result<()> {
    msg!("Founding a new charter");

    let beta = BetaPressure::from((beta_numerator, beta_denominator));
    require!(beta.is_well_formed(), ErrorCode::InvalidBeta);

    let constitution_kind = if labelled {
        ConstitutionKind::Labelled
    } else {
        ConstitutionKind::Anonymous
    };

    // Construct the charter once, in the disordered (uniform) reference phase,
    // and install it as a single value (no field-by-field mutation).
    ctx.accounts.charter_account.set_inner(Charter {
        bump: ctx.bumps.charter_account,
        tally: [[0; 32]; 3],
        nonce,
        id,
        authority: ctx.accounts.payer.key(),
        beta,
        constitution_kind,
        phase: Phase::Disordered,
        pending_verdict: None,
        epoch: 0,
        self_constituting: false,
        descriptor,
    });

    let computation_args = ArgBuilder::new().plaintext_u128(nonce).build();

    ctx.accounts.sign_pda_account.bump = ctx.bumps.sign_pda_account;

    // Initialize the encrypted per-colour order parameter through MPC.
    queue_computation(
        ctx.accounts,
        computation_offset,
        computation_args,
        vec![FoundCharterCallback::callback_ix(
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

pub fn found_charter_callback(
    ctx: Context<FoundCharterCallback>,
    output: SignedComputationOutputs<FoundCharterOutput>,
) -> Result<()> {
    let FoundCharterOutput {
        field_0: computation_result,
    } = output.verify_output(
        &ctx.accounts.cluster_account,
        &ctx.accounts.computation_account,
    )?;

    ctx.accounts.charter_account.tally = computation_result.ciphertexts;
    ctx.accounts.charter_account.nonce = computation_result.nonce;

    Ok(())
}
