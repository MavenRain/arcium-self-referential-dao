use anchor_lang::prelude::*;

#[error_code]
pub enum ErrorCode {
    #[msg("Invalid authority")]
    InvalidAuthority,
    #[msg("The computation was aborted")]
    AbortedComputation,
    #[msg("Cluster not set")]
    ClusterNotSet,
    #[msg("Coordination pressure beta must have a nonzero denominator")]
    InvalidBeta,
    #[msg("No pending verdict to amend; adjudicate the charter first")]
    NoPendingVerdict,
    #[msg("Charter tally account offset does not fit in u32")]
    TallyOffsetOverflow,
}
