use anchor_lang::prelude::*;
use arcium_anchor::prelude::*;
use arcium_client::idl::arcium::types::CallbackAccount;

use crate::{
    error::ErrorCode,
    self_referential_dao::{
        CastBallot, CastBallotCallback, CastBallotOutput, InitCastBallotCompDef,
    },
    state::{BallotEvent, Charter},
};

/// One-off job to create the computation definition for `cast_ballot` in
/// encrypted-ixs/src/lib.rs. Must be called once before any ballot is cast.
pub fn init_cast_ballot_comp_def(ctx: Context<InitCastBallotCompDef>) -> Result<()> {
    init_comp_def(ctx.accounts, None, None)?;
    Ok(())
}

/// Folds one confidential ballot into the charter's running aggregate.
///
/// The member submits an encrypted Potts colour. MPC adds it to the per-colour
/// order parameter without revealing the colour or the member: the result is
/// the orbit-projection aggregate, anonymous by construction (only the multiset
/// of ballots survives). The colour is encrypted, so it cannot be range-checked
/// on-chain; the client is trusted to encrypt a colour in `0..Q`, exactly as in
/// the upstream confidential-voting design.
///
/// # Arguments
/// * `charter_id` - the charter id (used for PDA derivation via the accounts)
/// * `colour` - the encrypted ballot colour
/// * `ballot_encryption_pubkey` - the member's x25519 public key
/// * `ballot_nonce` - cryptographic nonce for the ballot encryption
#[allow(unused_variables)]
pub fn cast_ballot(
    ctx: Context<CastBallot>,
    computation_offset: u64,
    charter_id: u32,
    colour: [u8; 32],
    ballot_encryption_pubkey: [u8; 32],
    ballot_nonce: u128,
) -> Result<()> {
    // Offset to the encrypted tally: discriminator + 1 bump byte. `try_from`
    // (not `as`) for the usize -> u32 narrowing; the value is 9 so it never fails.
    let tally_offset = u32::try_from(Charter::DISCRIMINATOR.len() + 1)
        .map_err(|_| ErrorCode::TallyOffsetOverflow)?;

    let computation_args = ArgBuilder::new()
        .x25519_pubkey(ballot_encryption_pubkey)
        .plaintext_u128(ballot_nonce)
        .encrypted_u8(colour)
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
        vec![CastBallotCallback::callback_ix(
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

pub fn cast_ballot_callback(
    ctx: Context<CastBallotCallback>,
    output: SignedComputationOutputs<CastBallotOutput>,
) -> Result<()> {
    let CastBallotOutput {
        field_0: ballot_result,
    } = output.verify_output(
        &ctx.accounts.cluster_account,
        &ctx.accounts.computation_account,
    )?;

    ctx.accounts.charter_account.tally = ballot_result.ciphertexts;
    ctx.accounts.charter_account.nonce = ballot_result.nonce;

    let clock = Clock::get()?;
    emit!(BallotEvent {
        timestamp: clock.unix_timestamp,
    });

    Ok(())
}
