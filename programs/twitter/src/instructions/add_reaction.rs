//-------------------------------------------------------------------------------
///
/// TASK: Implement the add reaction functionality for the Twitter program
/// 
/// Requirements:
/// - Initialize a new reaction account with proper PDA seeds
/// - Increment the appropriate counter (likes or dislikes) on the tweet
/// - Set reaction fields: type, author, parent tweet, and bump
/// - Handle both Like and Dislike reaction types
/// 
///-------------------------------------------------------------------------------

use anchor_lang::prelude::*;
use crate::states::*;

pub fn add_reaction(ctx: Context<AddReactionContext>, reaction: ReactionType) -> Result<()> {
    // TODO: Implement add reaction functionality

    let tweet_reaction_acc = &mut ctx.accounts.tweet_reaction;

    let tweet_reaction_author = &mut ctx.accounts.reaction_author;

    tweet_reaction_acc.reaction_author = tweet_reaction_author.key();

    let tweet_acc = &mut ctx.accounts.tweet;

    tweet_reaction_acc.parent_tweet = tweet_acc.key();

    tweet_reaction_acc.bump = ctx.bumps.tweet_reaction;

    match reaction {

        ReactionType::Like => {

            tweet_acc.likes += 1;

        },

        ReactionType::Dislike => {

            tweet_acc.dislikes += 1;

        }
    }

    tweet_reaction_acc.reaction = reaction;

    Ok(())
}

#[derive(Accounts)]
pub struct AddReactionContext<'info> {
    // TODO: Add required account constraints
    #[account(mut)]
    pub reaction_author: Signer<'info>,
    #[account(init,
    payer = reaction_author,
    space = 8 + 32 + 32 + 1 + 1,
    seeds = [TWEET_REACTION_SEED.as_bytes(), reaction_author.key().as_ref(), tweet.key().as_ref()],
    bump)
    ]
    pub tweet_reaction: Account<'info, Reaction>,
    #[account(mut)]
    pub tweet: Account<'info, Tweet>,
    pub system_program: Program<'info, System>,
}