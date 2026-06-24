// Stops Rust Analyzer complaining about missing configs
// See https://solana.stackexchange.com/questions/17777
#![allow(unexpected_cfgs)]
// Fix warning: use of deprecated method `anchor_lang::prelude::AccountInfo::<'a>::realloc`: Use AccountInfo::resize() instead
// See https://solana.stackexchange.com/questions/22979
#![allow(deprecated)]

use anchor_lang::prelude::*;
use arcium_anchor::prelude::*;

pub mod constants;
pub mod error;
pub mod handlers;
pub mod state;

use constants::*;
pub use error::ErrorCode;
pub use state::Charter;

declare_id!("2zPFJ2A1fccK19YWUBwsEpqvuaKsF65eamXqEdwixF21");

#[arcium_program]
pub mod self_referential_dao {
    use super::*;

    pub fn init_found_charter_comp_def(ctx: Context<FoundCharterCompDef>) -> Result<()> {
        handlers::found_charter::init_found_charter_comp_def(ctx)
    }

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
        handlers::found_charter::found_charter(
            ctx,
            computation_offset,
            id,
            descriptor,
            beta_numerator,
            beta_denominator,
            labelled,
            nonce,
        )
    }

    #[arcium_callback(encrypted_ix = "found_charter")]
    pub fn found_charter_callback(
        ctx: Context<FoundCharterCallback>,
        output: SignedComputationOutputs<FoundCharterOutput>,
    ) -> Result<()> {
        handlers::found_charter::found_charter_callback(ctx, output)
    }

    pub fn init_cast_ballot_comp_def(ctx: Context<InitCastBallotCompDef>) -> Result<()> {
        handlers::cast_ballot::init_cast_ballot_comp_def(ctx)
    }

    #[allow(unused_variables)]
    pub fn cast_ballot(
        ctx: Context<CastBallot>,
        computation_offset: u64,
        charter_id: u32,
        colour: [u8; 32],
        ballot_encryption_pubkey: [u8; 32],
        ballot_nonce: u128,
    ) -> Result<()> {
        handlers::cast_ballot::cast_ballot(
            ctx,
            computation_offset,
            charter_id,
            colour,
            ballot_encryption_pubkey,
            ballot_nonce,
        )
    }

    #[arcium_callback(encrypted_ix = "cast_ballot")]
    pub fn cast_ballot_callback(
        ctx: Context<CastBallotCallback>,
        output: SignedComputationOutputs<CastBallotOutput>,
    ) -> Result<()> {
        handlers::cast_ballot::cast_ballot_callback(ctx, output)
    }

    pub fn init_adjudicate_comp_def(ctx: Context<InitAdjudicateCompDef>) -> Result<()> {
        handlers::adjudicate::init_adjudicate_comp_def(ctx)
    }

    pub fn adjudicate(ctx: Context<Adjudicate>, computation_offset: u64, id: u32) -> Result<()> {
        handlers::adjudicate::adjudicate(ctx, computation_offset, id)
    }

    #[arcium_callback(encrypted_ix = "adjudicate")]
    pub fn adjudicate_callback(
        ctx: Context<AdjudicateCallback>,
        output: SignedComputationOutputs<AdjudicateOutput>,
    ) -> Result<()> {
        handlers::adjudicate::adjudicate_callback(ctx, output)
    }

    /// Self-amendment: install the pending verdict as the constitution's new
    /// phase and record whether that is a fixed point (self-constituting). This
    /// is a plaintext instruction; no MPC is queued.
    pub fn amend(ctx: Context<Amend>, id: u32) -> Result<()> {
        handlers::amend::amend(ctx, id)
    }

    // Account struct definitions - these need to be inside the arcium_program
    // module so they can access the generated SignerAccount type.

    #[init_computation_definition_accounts("found_charter", payer)]
    #[derive(Accounts)]
    pub struct FoundCharterCompDef<'info> {
        #[account(mut)]
        pub payer: Signer<'info>,

        #[account(
            mut,
            address = derive_mxe_pda!()
        )]
        pub mxe_account: Box<Account<'info, MXEAccount>>,

        #[account(mut)]
        /// CHECK: comp_def_account, checked by arcium program.
        /// Can't check it here as it's not initialized yet.
        pub comp_def_account: UncheckedAccount<'info>,

        #[account(mut)]
        /// CHECK: address_lookup_table, checked by arcium program
        pub address_lookup_table: UncheckedAccount<'info>,

        /// CHECK: lut_program, checked by arcium program
        pub lut_program: UncheckedAccount<'info>,

        pub arcium_program: Program<'info, Arcium>,

        pub system_program: Program<'info, System>,
    }

    #[callback_accounts("found_charter")]
    #[derive(Accounts)]
    pub struct FoundCharterCallback<'info> {
        pub arcium_program: Program<'info, Arcium>,

        #[account(
            address = derive_comp_def_pda!(COMP_DEF_OFFSET_FOUND_CHARTER)
        )]
        pub comp_def_account: Account<'info, ComputationDefinitionAccount>,

        #[account(address = derive_mxe_pda!())]
        pub mxe_account: Account<'info, MXEAccount>,

        /// CHECK: computation_account, passed to verify_output for BLS signature verification
        pub computation_account: UncheckedAccount<'info>,

        #[account(address = derive_cluster_pda!(mxe_account, ErrorCode::ClusterNotSet))]
        pub cluster_account: Account<'info, Cluster>,

        #[account(address = ::anchor_lang::solana_program::sysvar::instructions::ID)]
        /// CHECK: instructions_sysvar, checked by the account constraint
        pub instructions_sysvar: AccountInfo<'info>,

        /// CHECK: charter_account, checked by the callback account key passed in queue_computation
        #[account(mut)]
        pub charter_account: Account<'info, Charter>,
    }

    #[queue_computation_accounts("found_charter", payer)]
    #[derive(Accounts)]
    #[instruction(computation_offset: u64, id: u32)]
    pub struct FoundCharter<'info> {
        #[account(mut)]
        pub payer: Signer<'info>,

        #[account(
            init_if_needed,
            space = 9,
            payer = payer,
            seeds = [&SIGN_PDA_SEED],
            bump,
            address = derive_sign_pda!(),
        )]
        pub sign_pda_account: Account<'info, ArciumSignerAccount>,

        #[account(
            address = derive_mxe_pda!()
        )]
        pub mxe_account: Account<'info, MXEAccount>,

        #[account(
            mut,
            address = derive_mempool_pda!(mxe_account, ErrorCode::ClusterNotSet)
        )]
        /// CHECK: mempool_account, checked by the arcium program
        pub mempool_account: UncheckedAccount<'info>,

        #[account(
            mut,
            address = derive_execpool_pda!(mxe_account, ErrorCode::ClusterNotSet)
        )]
        /// CHECK: executing_pool, checked by the arcium program
        pub executing_pool: UncheckedAccount<'info>,

        #[account(
            mut,
            address = derive_comp_pda!(computation_offset, mxe_account, ErrorCode::ClusterNotSet)
        )]
        /// CHECK: computation_account, checked by the arcium program.
        pub computation_account: UncheckedAccount<'info>,

        #[account(
            address = derive_comp_def_pda!(COMP_DEF_OFFSET_FOUND_CHARTER)
        )]
        pub comp_def_account: Account<'info, ComputationDefinitionAccount>,

        #[account(
            mut,
            address = derive_cluster_pda!(mxe_account, ErrorCode::ClusterNotSet)
        )]
        pub cluster_account: Account<'info, Cluster>,

        #[account(
            mut,
            address = ARCIUM_FEE_POOL_ACCOUNT_ADDRESS,
        )]
        pub pool_account: Account<'info, FeePool>,

        #[account(
            mut,
            address = ARCIUM_CLOCK_ACCOUNT_ADDRESS,
        )]
        pub clock_account: Account<'info, ClockAccount>,

        pub system_program: Program<'info, System>,

        pub arcium_program: Program<'info, Arcium>,

        #[account(
            init,
            payer = payer,
            space = 8 + Charter::INIT_SPACE,
            seeds = [b"charter", payer.key().as_ref(), id.to_le_bytes().as_ref()],
            bump,
        )]
        pub charter_account: Account<'info, Charter>,
    }

    #[init_computation_definition_accounts("cast_ballot", payer)]
    #[derive(Accounts)]
    pub struct InitCastBallotCompDef<'info> {
        #[account(mut)]
        pub payer: Signer<'info>,

        #[account(
            mut,
            address = derive_mxe_pda!()
        )]
        pub mxe_account: Box<Account<'info, MXEAccount>>,

        #[account(mut)]
        /// CHECK: comp_def_account, checked by arcium program.
        /// Can't check it here as it's not initialized yet.
        pub comp_def_account: UncheckedAccount<'info>,

        #[account(mut)]
        /// CHECK: address_lookup_table, checked by arcium program
        pub address_lookup_table: UncheckedAccount<'info>,

        /// CHECK: lut_program, checked by arcium program
        pub lut_program: UncheckedAccount<'info>,

        pub arcium_program: Program<'info, Arcium>,

        pub system_program: Program<'info, System>,
    }

    #[queue_computation_accounts("cast_ballot", payer)]
    #[derive(Accounts)]
    #[instruction(computation_offset: u64, charter_id: u32)]
    pub struct CastBallot<'info> {
        #[account(mut)]
        pub payer: Signer<'info>,

        #[account(
            init_if_needed,
            space = 9,
            payer = payer,
            seeds = [&SIGN_PDA_SEED],
            bump,
            address = derive_sign_pda!(),
        )]
        pub sign_pda_account: Account<'info, ArciumSignerAccount>,

        #[account(
            address = derive_mxe_pda!()
        )]
        pub mxe_account: Box<Account<'info, MXEAccount>>,

        #[account(
            mut,
            address = derive_mempool_pda!(mxe_account, ErrorCode::ClusterNotSet)
        )]
        /// CHECK: mempool_account, checked by the arcium program
        pub mempool_account: UncheckedAccount<'info>,

        #[account(
            mut,
            address = derive_execpool_pda!(mxe_account, ErrorCode::ClusterNotSet)
        )]
        /// CHECK: executing_pool, checked by the arcium program
        pub executing_pool: UncheckedAccount<'info>,

        #[account(
            mut,
            address = derive_comp_pda!(computation_offset, mxe_account, ErrorCode::ClusterNotSet)
        )]
        /// CHECK: computation_account, checked by the arcium program.
        pub computation_account: UncheckedAccount<'info>,

        #[account(
            address = derive_comp_def_pda!(COMP_DEF_OFFSET_CAST_BALLOT)
        )]
        pub comp_def_account: Box<Account<'info, ComputationDefinitionAccount>>,

        #[account(
            mut,
            address = derive_cluster_pda!(mxe_account, ErrorCode::ClusterNotSet)
        )]
        pub cluster_account: Box<Account<'info, Cluster>>,

        #[account(
            mut,
            address = ARCIUM_FEE_POOL_ACCOUNT_ADDRESS,
        )]
        pub pool_account: Account<'info, FeePool>,

        #[account(
            mut,
            address = ARCIUM_CLOCK_ACCOUNT_ADDRESS,
        )]
        pub clock_account: Account<'info, ClockAccount>,

        pub system_program: Program<'info, System>,

        pub arcium_program: Program<'info, Arcium>,

        /// CHECK: Charter authority pubkey
        #[account(
            address = charter_account.authority,
        )]
        pub authority: UncheckedAccount<'info>,

        #[account(
            seeds = [b"charter", authority.key().as_ref(), charter_id.to_le_bytes().as_ref()],
            bump = charter_account.bump,
            has_one = authority
        )]
        pub charter_account: Account<'info, Charter>,
    }

    #[callback_accounts("cast_ballot")]
    #[derive(Accounts)]
    pub struct CastBallotCallback<'info> {
        pub arcium_program: Program<'info, Arcium>,

        #[account(
            address = derive_comp_def_pda!(COMP_DEF_OFFSET_CAST_BALLOT)
        )]
        pub comp_def_account: Account<'info, ComputationDefinitionAccount>,

        #[account(address = derive_mxe_pda!())]
        pub mxe_account: Account<'info, MXEAccount>,

        /// CHECK: computation_account, passed to verify_output for BLS signature verification
        pub computation_account: UncheckedAccount<'info>,

        #[account(address = derive_cluster_pda!(mxe_account, ErrorCode::ClusterNotSet))]
        pub cluster_account: Account<'info, Cluster>,

        #[account(address = ::anchor_lang::solana_program::sysvar::instructions::ID)]
        /// CHECK: instructions_sysvar, checked by the account constraint
        pub instructions_sysvar: AccountInfo<'info>,

        #[account(mut)]
        pub charter_account: Account<'info, Charter>,
    }

    #[init_computation_definition_accounts("adjudicate", payer)]
    #[derive(Accounts)]
    pub struct InitAdjudicateCompDef<'info> {
        #[account(mut)]
        pub payer: Signer<'info>,

        #[account(
            mut,
            address = derive_mxe_pda!()
        )]
        pub mxe_account: Box<Account<'info, MXEAccount>>,

        #[account(mut)]
        /// CHECK: comp_def_account, checked by arcium program.
        /// Can't check it here as it's not initialized yet.
        pub comp_def_account: UncheckedAccount<'info>,

        #[account(mut)]
        /// CHECK: address_lookup_table, checked by arcium program
        pub address_lookup_table: UncheckedAccount<'info>,

        /// CHECK: lut_program, checked by arcium program
        pub lut_program: UncheckedAccount<'info>,

        pub arcium_program: Program<'info, Arcium>,

        pub system_program: Program<'info, System>,
    }

    #[queue_computation_accounts("adjudicate", payer)]
    #[derive(Accounts)]
    #[instruction(computation_offset: u64, id: u32)]
    pub struct Adjudicate<'info> {
        #[account(mut)]
        pub payer: Signer<'info>,

        #[account(
            init_if_needed,
            space = 9,
            payer = payer,
            seeds = [&SIGN_PDA_SEED],
            bump,
            address = derive_sign_pda!(),
        )]
        pub sign_pda_account: Account<'info, ArciumSignerAccount>,

        #[account(
            address = derive_mxe_pda!()
        )]
        pub mxe_account: Account<'info, MXEAccount>,

        #[account(
            mut,
            address = derive_mempool_pda!(mxe_account, ErrorCode::ClusterNotSet)
        )]
        /// CHECK: mempool_account, checked by the arcium program
        pub mempool_account: UncheckedAccount<'info>,

        #[account(
            mut,
            address = derive_execpool_pda!(mxe_account, ErrorCode::ClusterNotSet)
        )]
        /// CHECK: executing_pool, checked by the arcium program
        pub executing_pool: UncheckedAccount<'info>,

        #[account(
            mut,
            address = derive_comp_pda!(computation_offset, mxe_account, ErrorCode::ClusterNotSet)
        )]
        /// CHECK: computation_account, checked by the arcium program.
        pub computation_account: UncheckedAccount<'info>,

        #[account(
            address = derive_comp_def_pda!(COMP_DEF_OFFSET_ADJUDICATE)
        )]
        pub comp_def_account: Account<'info, ComputationDefinitionAccount>,

        #[account(
            mut,
            address = derive_cluster_pda!(mxe_account, ErrorCode::ClusterNotSet)
        )]
        pub cluster_account: Account<'info, Cluster>,

        #[account(
            mut,
            address = ARCIUM_FEE_POOL_ACCOUNT_ADDRESS,
        )]
        pub pool_account: Account<'info, FeePool>,

        #[account(
            mut,
            address = ARCIUM_CLOCK_ACCOUNT_ADDRESS,
        )]
        pub clock_account: Account<'info, ClockAccount>,

        pub system_program: Program<'info, System>,

        pub arcium_program: Program<'info, Arcium>,

        #[account(
            mut,
            seeds = [b"charter", payer.key().as_ref(), id.to_le_bytes().as_ref()],
            bump = charter_account.bump
        )]
        pub charter_account: Account<'info, Charter>,
    }

    #[callback_accounts("adjudicate")]
    #[derive(Accounts)]
    pub struct AdjudicateCallback<'info> {
        pub arcium_program: Program<'info, Arcium>,

        #[account(
            address = derive_comp_def_pda!(COMP_DEF_OFFSET_ADJUDICATE)
        )]
        pub comp_def_account: Account<'info, ComputationDefinitionAccount>,

        #[account(address = derive_mxe_pda!())]
        pub mxe_account: Account<'info, MXEAccount>,

        /// CHECK: computation_account, passed to verify_output for BLS signature verification
        pub computation_account: UncheckedAccount<'info>,

        #[account(address = derive_cluster_pda!(mxe_account, ErrorCode::ClusterNotSet))]
        pub cluster_account: Account<'info, Cluster>,

        #[account(address = ::anchor_lang::solana_program::sysvar::instructions::ID)]
        /// CHECK: instructions_sysvar, checked by the account constraint
        pub instructions_sysvar: AccountInfo<'info>,

        #[account(mut)]
        pub charter_account: Account<'info, Charter>,
    }

    /// Self-amendment is a plaintext governance step: only the founder, only the
    /// charter account. No MPC, no Arcium accounts.
    #[derive(Accounts)]
    #[instruction(id: u32)]
    pub struct Amend<'info> {
        #[account(mut)]
        pub payer: Signer<'info>,

        #[account(
            mut,
            seeds = [b"charter", payer.key().as_ref(), id.to_le_bytes().as_ref()],
            bump = charter_account.bump,
        )]
        pub charter_account: Account<'info, Charter>,
    }
}

pub use crate::self_referential_dao::{
    Adjudicate, AdjudicateCallback, Amend, CastBallot, CastBallotCallback, FoundCharter,
    FoundCharterCallback, InitAdjudicateCompDef, InitCastBallotCompDef,
};
