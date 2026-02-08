use anchor_lang::prelude::*;

#[error_code]
pub enum VestingError {
    #[msg("Custom error message")]
    CustomError,

    #[msg("Unauthorized")]
    Unauthorized,

    #[msg("Wait a lil more")]
    TimePending,

    #[msg("sry nothing to claim")]
    NothingToClaim,

    #[msg("Invalid Vault")]
    InvalidVault


}


