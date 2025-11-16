use anchor_lang::prelude::*;
use anchor_spl::token::{self, Token,TokenAccount, Transfer};


declare_id!("DmNfLpZGoU9qyV8Evbf2HVyCdPVZ82m92M4Bjh8N1Boz");

#[program]
pub mod solana_pay_escrow {
    use super::*;

    // 1. INITIALIZE ESCROW WITH 30-DAY PROTECTION
    pub fn initialize_escrow(
        ctx: Context<InitializeEscrow>,
        amount: u64,
        expires_in: i64, // 30 days = 2,592,000 seconds
    ) -> Result<()> {
        let escrow = &mut ctx.accounts.escrow_account;
        let clock = Clock::get()?;
        
        // Initialize escrow with protection period
        escrow.buyer = ctx.accounts.buyer.key();
        escrow.merchant = ctx.accounts.merchant.key();
        escrow.amount = amount;
        escrow.created_at = clock.unix_timestamp;
        escrow.expires_at = clock.unix_timestamp + expires_in;
        escrow.state = EscrowState::Active;
        
        // Transfer tokens to escrow
        let cpi_accounts = Transfer {
            from: ctx.accounts.buyer_token_account.to_account_info(),
            to: ctx.accounts.escrow_token_account.to_account_info(),
            authority: ctx.accounts.buyer.to_account_info(),
        };
        
        let cpi_ctx = CpiContext::new(ctx.accounts.token_program.to_account_info(), cpi_accounts);
        token::transfer(cpi_ctx, amount)?;
        
        msg!("Escrow created with {} tokens", amount);
        msg!("30-day protection until: {}", escrow.expires_at);
        
        Ok(())
    }

    // 2. RELEASE TO MERCHANT (after successful transaction)
    pub fn release_to_merchant(ctx: Context<ReleaseFunds>) -> Result<()> {
        let escrow = &mut ctx.accounts.escrow_account;
        
        require!(escrow.state == EscrowState::Active, EscrowError::InvalidState);
        
        // Get amount and authority info before transferring
        let amount = escrow.amount;
        let authority_info = escrow.to_account_info();
        
        // Transfer from escrow to merchant
        let cpi_accounts = Transfer {
            from: ctx.accounts.escrow_token_account.to_account_info(),
            to: ctx.accounts.merchant_token_account.to_account_info(),
            authority: authority_info,
        };
        
        let cpi_ctx = CpiContext::new(ctx.accounts.token_program.to_account_info(), cpi_accounts);
        token::transfer(cpi_ctx, amount)?;
        
        escrow.state = EscrowState::Completed;
        msg!("Funds released to merchant");
        
        Ok(())
    }

    // 3. REFUND TO BUYER (dispute or expiry)
    pub fn refund_to_buyer(ctx: Context<RefundFunds>) -> Result<()> {
        let escrow = &mut ctx.accounts.escrow_account;
        
        require!(escrow.state == EscrowState::Active, EscrowError::InvalidState);
        
        // Get amount and authority info before transferring
        let amount = escrow.amount;
        let authority_info = escrow.to_account_info();
        
        // Transfer back to buyer
        let cpi_accounts = Transfer {
            from: ctx.accounts.escrow_token_account.to_account_info(),
            to: ctx.accounts.buyer_token_account.to_account_info(),
            authority: authority_info,
        };
        
        let cpi_ctx = CpiContext::new(ctx.accounts.token_program.to_account_info(), cpi_accounts);
        token::transfer(cpi_ctx, amount)?;
        
        escrow.state = EscrowState::Cancelled;
        msg!("Funds refunded to buyer");
        
        Ok(())
    }

    // 4. INITIATE DISPUTE
    pub fn initiate_dispute(ctx: Context<InitiateDispute>, reason: String) -> Result<()> {
        let escrow = &mut ctx.accounts.escrow_account;
        let dispute = &mut ctx.accounts.dispute;
        
        escrow.state = EscrowState::Disputed;
        
        // Clone the reason before moving it
        msg!("Dispute initiated: {}", reason);
        
        dispute.reason = reason;
        dispute.created_at = Clock::get()?.unix_timestamp;
        
        Ok(())
    }

    // 5. YIELD GENERATION - SIMULATED
    pub fn simulate_yield(ctx: Context<SimulateYield>, yield_amount: u64) -> Result<()> {
        let escrow = &mut ctx.accounts.escrow_account;
        
        escrow.yield_earned += yield_amount;
        msg!("Yield earned: {} tokens", yield_amount);
        msg!("Total yield: {} tokens", escrow.yield_earned);
        
        Ok(())
    }
}

// ACCOUNT STRUCTURES
#[derive(Accounts)]
pub struct InitializeEscrow<'info> {
    #[account(mut)]
    pub buyer: Signer<'info>,
    
    /// CHECK: Merchant wallet
    pub merchant: AccountInfo<'info>,
    
    #[account(
        init,
        payer = buyer,
        space = 8 + EscrowAccount::INIT_SPACE,
        seeds = [b"escrow", buyer.key().as_ref(), merchant.key().as_ref()],
        bump
    )]
    pub escrow_account: Account<'info, EscrowAccount>,
    
    #[account(mut)]
    pub buyer_token_account: Account<'info, TokenAccount>,
    
    #[account(mut)]
    pub escrow_token_account: Account<'info, TokenAccount>,
    
    pub token_program: Program<'info, Token>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct ReleaseFunds<'info> {
    #[account(mut)]
    pub merchant: Signer<'info>,
    
    #[account(
        mut,
        has_one = merchant,
        seeds = [b"escrow", escrow_account.buyer.as_ref(), merchant.key().as_ref()],
        bump
    )]
    pub escrow_account: Account<'info, EscrowAccount>,
    
    #[account(mut)]
    pub escrow_token_account: Account<'info, TokenAccount>,
    
    #[account(mut)]
    pub merchant_token_account: Account<'info, TokenAccount>,
    
    pub token_program: Program<'info, Token>,
}

#[derive(Accounts)]
pub struct RefundFunds<'info> {
    #[account(mut)]
    pub buyer: Signer<'info>,
    
    #[account(
        mut,
        has_one = buyer,
        seeds = [b"escrow", buyer.key().as_ref(), escrow_account.merchant.as_ref()],
        bump
    )]
    pub escrow_account: Account<'info, EscrowAccount>,
    
    #[account(mut)]
    pub escrow_token_account: Account<'info, TokenAccount>,
    
    #[account(mut)]
    pub buyer_token_account: Account<'info, TokenAccount>,
    
    pub token_program: Program<'info, Token>,
}

#[derive(Accounts)]
pub struct InitiateDispute<'info> {
    #[account(mut)]
    pub buyer: Signer<'info>,
    
    #[account(
        mut,
        has_one = buyer,
        seeds = [b"escrow", buyer.key().as_ref(), escrow_account.merchant.as_ref()],
        bump
    )]
    pub escrow_account: Account<'info, EscrowAccount>,
    
    #[account(
        init,
        payer = buyer,
        space = 8 + Dispute::INIT_SPACE,
        seeds = [b"dispute", escrow_account.key().as_ref()],
        bump
    )]
    pub dispute: Account<'info, Dispute>,
    
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct SimulateYield<'info> {
    #[account(mut)]
    pub authority: Signer<'info>,
    
    #[account(
        mut,
        seeds = [b"escrow", escrow_account.buyer.as_ref(), escrow_account.merchant.as_ref()],
        bump
    )]
    pub escrow_account: Account<'info, EscrowAccount>,
}

// DATA STRUCTURES
#[account]
#[derive(InitSpace)]
pub struct EscrowAccount {
    pub buyer: Pubkey,
    pub merchant: Pubkey,
    pub amount: u64,
    pub created_at: i64,
    pub expires_at: i64, // 30-day protection
    pub state: EscrowState,
    pub yield_earned: u64, // Track yield from lending protocols
}

#[account]
#[derive(InitSpace)]
pub struct Dispute {
    pub escrow_account: Pubkey,
    #[max_len(100)]
    pub reason: String,
    pub created_at: i64,
}

#[derive(AnchorSerialize, AnchorDeserialize, Clone, PartialEq, Eq, InitSpace)]
pub enum EscrowState {
    Active,
    Disputed,
    Completed,
    Cancelled,
}

// ERROR HANDLING
#[error_code]
pub enum EscrowError {
    #[msg("Escrow is not active")]
    InvalidState,
    #[msg("Escrow has expired")]
    Expired,
    #[msg("Unauthorized access")]
    Unauthorized,
}
