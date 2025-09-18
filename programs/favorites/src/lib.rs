use anchor_lang::prelude::*;

declare_id!("AgP8i4cte5t7t9MqnGrfceHaciNUjfdKPGCkhpvRCjTY");

pub const ANCHOR_DISCRIMINATOR_SIZE: usize = 8;

// Maximum lengths for strings and vectors
pub const MAX_COLOR_LEN: usize = 50;     // max length for color string
pub const MAX_HOBBIES: usize = 5;        // max number of hobbies
pub const MAX_HOBBY_LEN: usize = 50;     // max length per hobby string

// Total account size
pub const FAVORITES_ACCOUNT_SIZE: usize =
    8 +                                      // number: u64
    4 + MAX_COLOR_LEN +                       // color: String (4 bytes length prefix + max bytes)
    4 + (MAX_HOBBIES * (4 + MAX_HOBBY_LEN)); // hobbies: Vec<String> (4 bytes length prefix + max bytes per string)

#[program]
pub mod favorites {
    use super::*;

    pub fn set_favorites(
        context: Context<SetFavorites>,
        number: u64,
        color: String,
        hobbies: Vec<String>,
    ) -> Result<()> {
        let user_public_key = context.accounts.user.key();

        msg!(
            "User {}'s favorite number is {}, favorite color is {}, and hobbies are {:?}",
            user_public_key,
            number,
            color,
            hobbies
        );

        // Save the favorites data
        context.accounts.favorites.set_inner(Favorites {
            number,
            color,
            hobbies,
        });

        Ok(())
    }
}

#[account]
pub struct Favorites {
    pub number: u64,

    pub color: String,

    pub hobbies: Vec<String>,
}

#[derive(Accounts)]
pub struct SetFavorites<'info> {
    #[account(mut)]
    pub user: Signer<'info>,

    #[account(
        init_if_needed,
        payer = user,
        space = ANCHOR_DISCRIMINATOR_SIZE + FAVORITES_ACCOUNT_SIZE,
        seeds = [b"favorites", user.key().as_ref()],
        bump
    )]
    pub favorites: Account<'info, Favorites>,

    pub system_program: Program<'info, System>,
}
