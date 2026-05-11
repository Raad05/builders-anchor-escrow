use anchor_lang::prelude::*;

declare_id!("HEXPgcvQLSCAKnoDVFrAiqo1GXqisHqcuRNxGv4fnyS8");

#[program]
pub mod builders_anchor_escrow {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        msg!("Greetings from: {:?}", ctx.program_id);
        Ok(())
    }
}

#[derive(Accounts)]
pub struct Initialize {}
