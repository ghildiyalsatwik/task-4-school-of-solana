//-------------------------------------------------------------------------------
///
/// TASK: Implement the add comment functionality for the Twitter program
/// 
/// Requirements:
/// - Validate that comment content doesn't exceed maximum length
/// - Initialize a new comment account with proper PDA seeds
/// - Set comment fields: content, author, parent tweet, and bump
/// - Use content hash in PDA seeds for unique comment identification
/// 
///-------------------------------------------------------------------------------

use anchor_lang::prelude::*;
use anchor_lang::solana_program::hash::hash;

use crate::errors::TwitterError;
use crate::states::*;

pub fn add_comment(ctx: Context<AddCommentContext>, comment_content: String) -> Result<()> {
    // TODO: Implement add comment functionality

    if comment_content.len() > COMMENT_LENGTH {

        return Result::Err(TwitterError::CommentTooLong.into());
    }

    let comment_acc = &mut ctx.accounts.comment;

    let tweet_acc = &mut ctx.accounts.tweet;

    let comment_author = &mut ctx.accounts.comment_author;

    comment_acc.comment_author = comment_author.key();

    comment_acc.parent_tweet = tweet_acc.key();

    comment_acc.content = comment_content;

    comment_acc.bump = ctx.bumps.comment;

    Ok(())
}

#[derive(Accounts)]
#[instruction(comment_content: String)]
pub struct AddCommentContext<'info> {
    // TODO: Add required account constraints
    #[account(mut)]
    pub comment_author: Signer<'info>,
    #[account(init,
    payer = comment_author,
    space = 1 + 4 + COMMENT_LENGTH + 32 + 32 + 8,
    seeds = [COMMENT_SEED.as_bytes(), comment_author.key().as_ref(),
    &comment_content_seed(&comment_content), tweet.key().as_ref()],
    bump)]
    pub comment: Account<'info, Comment>,
    pub tweet: Account<'info, Tweet>,
    pub system_program: Program<'info, System>,
}

fn comment_content_seed(content: &String) -> [u8; 32] {

    hash(content.as_bytes()).to_bytes()
}