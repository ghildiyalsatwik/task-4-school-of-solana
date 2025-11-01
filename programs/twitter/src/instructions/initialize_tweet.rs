//-------------------------------------------------------------------------------
///
/// TASK: Implement the initialize tweet functionality for the Twitter program
/// 
/// Requirements:
/// - Validate that topic and content don't exceed maximum lengths
/// - Initialize a new tweet account with proper PDA seeds
/// - Set tweet fields: topic, content, author, likes, dislikes, and bump
/// - Initialize counters (likes and dislikes) to zero
/// - Use topic in PDA seeds for tweet identification
/// 
///-------------------------------------------------------------------------------

use anchor_lang::prelude::*;

use crate::errors::TwitterError;
use crate::states::*;

pub fn initialize_tweet(
    ctx: Context<InitializeTweet>,
    topic: String,
    content: String,
) -> Result<()> {
    // TODO: Implement initialize tweet functionality

    if topic.len() > TOPIC_LENGTH {

        return Result::Err(TwitterError::TopicTooLong.into());
    }

    if content.len() > CONTENT_LENGTH {

        return Result::Err(TwitterError::ContentTooLong.into());
    }

    let tweet_acc = &mut ctx.accounts.tweet;

    tweet_acc.topic = topic;

    tweet_acc.content = content;

    let tweet_authority = &mut ctx.accounts.tweet_authority;

    tweet_acc.tweet_author = tweet_authority.key();

    tweet_acc.likes = 0;

    tweet_acc.dislikes = 0;

    tweet_acc.bump = ctx.bumps.tweet;

    Ok(())
}

#[derive(Accounts)]
#[instruction(topic: String)]
pub struct InitializeTweet<'info> {
    // TODO: Add required account constraints
    #[account(mut)]
    pub tweet_authority: Signer<'info>,
    #[account(
        init,
        payer = tweet_authority,
        space = CONTENT_LENGTH + TOPIC_LENGTH + 8 + 32 + 8 + 8 + 1,
        seeds = [topic.as_bytes(),  TWEET_SEED.as_bytes(), tweet_authority.key().as_ref()],
        bump
    )]
    pub tweet: Account<'info, Tweet>,
    pub system_program: Program<'info, System>,
}