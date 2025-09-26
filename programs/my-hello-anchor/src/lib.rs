use anchor_lang::prelude::*;

declare_id!("6ceuPtqw1r22uSJNatjz9v1eknybkGqMbRxDdLxxti9V");

#[allow(unexpected_cfgs)]
#[allow(deprecated)]
#[program]
pub mod my_hello_anchor {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        msg!("Greetings from: {:?}", ctx.program_id);
        Ok(())
    }
}

#[derive(Accounts)]
pub struct Initialize {}
