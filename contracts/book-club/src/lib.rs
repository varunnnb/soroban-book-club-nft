#![no_std]
use soroban_sdk::{
    contract, contractimpl, contracttype, symbol_short, vec, Address, Env, IntoVal,
    Map as SorobanMap, String, Symbol, Vec,
};

// ============= Data Structures =============

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Book {
    pub id: u32,
    pub title: String,
    pub author: String,
    pub description: String,
    pub reward_amount: i128,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Challenge {
    pub id: u32,
    pub book_id: u32,
    pub title: String,
    pub description: String,
    pub reward_amount: i128,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct UserProgress {
    pub user: Address,
    pub books_completed: Vec<u32>,
    pub discussions_count: u32,
    pub challenges_completed: Vec<u32>,
    pub total_tokens: i128,
    pub tokens_earned: i128,
    pub tokens_redeemed: i128,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LeaderboardEntry {
    pub user: Address,
    pub score: i128,
    pub rank: u32,
}

// Storage Keys
const BOOKS_KEY: Symbol = symbol_short!("BOOKS");
const CHALLENGES_KEY: Symbol = symbol_short!("CHALLENG"); // Shortened from CHALLENGES
const USER_PROGRESS_KEY: Symbol = symbol_short!("USER_PROG");
const LEADERBOARD_KEY: Symbol = symbol_short!("LEADER");
const REWARD_TOKEN_KEY: Symbol = symbol_short!("RWDTKN");
const NFT_TOKEN_KEY: Symbol = symbol_short!("NFTTKN");
const ADMIN_KEY: Symbol = symbol_short!("ADMIN");
const BOOK_COUNTER_KEY: Symbol = symbol_short!("BOOKCNT");
const CHALLENGE_COUNTER_KEY: Symbol = symbol_short!("CHALCNT");
const BOOK_IDS_KEY: Symbol = symbol_short!("BOOKIDS");
const CHALLENGE_IDS_KEY: Symbol = symbol_short!("CHALIDS");
const DISCUSSION_REWARD_AMOUNT: i128 = 10_000_000; // 10 tokens with 7 decimals

#[contract]
pub struct BookClubContract;

#[contractimpl]
impl BookClubContract {
    // ============= Initialization =============

    /// Initialize the contract with reward token and NFT token addresses
    pub fn initialize(env: Env, admin: Address, reward_token: Address, nft_token: Address) {
        if env.storage().instance().has(&ADMIN_KEY) {
            panic!("Contract already initialized");
        }

        env.storage().instance().set(&ADMIN_KEY, &admin);
        env.storage()
            .instance()
            .set(&REWARD_TOKEN_KEY, &reward_token);
        env.storage().instance().set(&NFT_TOKEN_KEY, &nft_token);
        env.storage().instance().set(&BOOK_COUNTER_KEY, &0u32);
        env.storage().instance().set(&CHALLENGE_COUNTER_KEY, &0u32);

        // Initialize storage maps
        let books: SorobanMap<u32, Book> = SorobanMap::new(&env);
        let challenges: SorobanMap<u32, Challenge> = SorobanMap::new(&env);
        let user_progress: SorobanMap<Address, UserProgress> = SorobanMap::new(&env);
        let leaderboard: SorobanMap<Address, i128> = SorobanMap::new(&env);

        let book_ids: Vec<u32> = Vec::new(&env);
        let challenge_ids: Vec<u32> = Vec::new(&env);

        env.storage().instance().set(&BOOKS_KEY, &books);
        env.storage().instance().set(&CHALLENGES_KEY, &challenges);
        env.storage()
            .instance()
            .set(&USER_PROGRESS_KEY, &user_progress);
        env.storage().instance().set(&LEADERBOARD_KEY, &leaderboard);
        env.storage().instance().set(&BOOK_IDS_KEY, &book_ids);
        env.storage()
            .instance()
            .set(&CHALLENGE_IDS_KEY, &challenge_ids);
    }

    // ============= Admin Functions =============

    /// Add a new book (Admin only)
    pub fn add_book(
        env: Env,
        title: String,
        author: String,
        description: String,
        reward_amount: i128,
    ) -> u32 {
        Self::_check_admin(&env);

        let mut book_counter: u32 = env.storage().instance().get(&BOOK_COUNTER_KEY).unwrap_or(0);
        book_counter += 1;

        let book = Book {
            id: book_counter,
            title: title.clone(),
            author: author.clone(),
            description: description.clone(),
            reward_amount,
        };

        let mut books: SorobanMap<u32, Book> = env.storage().instance().get(&BOOKS_KEY).unwrap();
        books.set(book_counter, book.clone());
        env.storage().instance().set(&BOOKS_KEY, &books);
        env.storage()
            .instance()
            .set(&BOOK_COUNTER_KEY, &book_counter);

        // Add to book IDs list
        let mut book_ids: Vec<u32> = env
            .storage()
            .instance()
            .get(&BOOK_IDS_KEY)
            .unwrap_or_else(|| Vec::new(&env));
        book_ids.push_back(book_counter);
        env.storage().instance().set(&BOOK_IDS_KEY, &book_ids);

        book_counter
    }

    /// Add a reading challenge (Admin only)
    pub fn add_challenge(
        env: Env,
        book_id: u32,
        title: String,
        description: String,
        reward_amount: i128,
    ) -> u32 {
        Self::_check_admin(&env);

        // Verify book exists
        let books: SorobanMap<u32, Book> = env.storage().instance().get(&BOOKS_KEY).unwrap();
        if !books.contains_key(book_id) {
            panic!("Book not found");
        }

        let mut challenge_counter: u32 = env
            .storage()
            .instance()
            .get(&CHALLENGE_COUNTER_KEY)
            .unwrap_or(0);
        challenge_counter += 1;

        let challenge = Challenge {
            id: challenge_counter,
            book_id,
            title: title.clone(),
            description: description.clone(),
            reward_amount,
        };

        let mut challenges: SorobanMap<u32, Challenge> =
            env.storage().instance().get(&CHALLENGES_KEY).unwrap();
        challenges.set(challenge_counter, challenge.clone());
        env.storage().instance().set(&CHALLENGES_KEY, &challenges);
        env.storage()
            .instance()
            .set(&CHALLENGE_COUNTER_KEY, &challenge_counter);

        // Add to challenge IDs list
        let mut challenge_ids: Vec<u32> = env
            .storage()
            .instance()
            .get(&CHALLENGE_IDS_KEY)
            .unwrap_or_else(|| Vec::new(&env));
        challenge_ids.push_back(challenge_counter);
        env.storage()
            .instance()
            .set(&CHALLENGE_IDS_KEY, &challenge_ids);

        challenge_counter
    }

    // ============= User Functions =============

    /// Complete a book and mint an NFT
    pub fn complete_book(env: Env, user: Address, book_id: u32) {
        user.require_auth();

        // Verify book exists
        let books: SorobanMap<u32, Book> = env.storage().instance().get(&BOOKS_KEY).unwrap();
        let book = books
            .get(book_id)
            .unwrap_or_else(|| panic!("Book not found"));

        // Get or create user progress
        let mut user_progress: SorobanMap<Address, UserProgress> =
            env.storage().instance().get(&USER_PROGRESS_KEY).unwrap();

        let mut progress = user_progress.get(user.clone()).unwrap_or(UserProgress {
            user: user.clone(),
            books_completed: Vec::new(&env),
            discussions_count: 0,
            challenges_completed: Vec::new(&env),
            total_tokens: 0,
            tokens_earned: 0,
            tokens_redeemed: 0,
        });

        // Check if book already completed
        if progress.books_completed.contains(book_id) {
            panic!("Book already completed");
        }

        // Add book to completed list
        progress.books_completed.push_back(book_id);
        progress.total_tokens += book.reward_amount;
        progress.tokens_earned += book.reward_amount;

        // Mint NFT for the book
        let nft_token: Address = env.storage().instance().get(&NFT_TOKEN_KEY).unwrap();

        // Mint NFT token using invoke_contract (1 token = 1 NFT in this implementation)
        // In a full implementation, you'd use a proper NFT standard with metadata URIs
        // Note: The contract needs to be authorized to mint from the NFT token contract
        // TODO: In production, ensure token contracts are properly deployed and authorized
        let args = vec![&env, user.clone().into_val(&env), 1i128.into_val(&env)];
        env.invoke_contract::<()>(&nft_token, &symbol_short!("mint"), args);

        // Update user progress
        user_progress.set(user.clone(), progress.clone());
        env.storage()
            .instance()
            .set(&USER_PROGRESS_KEY, &user_progress);

        // Update leaderboard
        Self::_update_leaderboard(&env, &user, &progress);

        // Mint reward tokens
        // Note: The contract needs to be authorized to mint from the reward token contract
        let reward_token: Address = env.storage().instance().get(&REWARD_TOKEN_KEY).unwrap();
        let args = vec![
            &env,
            user.clone().into_val(&env),
            book.reward_amount.into_val(&env),
        ];
        env.invoke_contract::<()>(&reward_token, &symbol_short!("mint"), args);
    }

    /// Participate in a discussion and earn 10 tokens
    pub fn participate_discussion(env: Env, user: Address, book_id: u32) {
        user.require_auth();

        // Verify book exists
        let books: SorobanMap<u32, Book> = env.storage().instance().get(&BOOKS_KEY).unwrap();
        if !books.contains_key(book_id) {
            panic!("Book not found");
        }

        // Get or create user progress
        let mut user_progress: SorobanMap<Address, UserProgress> =
            env.storage().instance().get(&USER_PROGRESS_KEY).unwrap();

        let mut progress = user_progress.get(user.clone()).unwrap_or(UserProgress {
            user: user.clone(),
            books_completed: Vec::new(&env),
            discussions_count: 0,
            challenges_completed: Vec::new(&env),
            total_tokens: 0,
            tokens_earned: 0,
            tokens_redeemed: 0,
        });

        // Increment discussion count
        progress.discussions_count += 1;
        progress.total_tokens += DISCUSSION_REWARD_AMOUNT;
        progress.tokens_earned += DISCUSSION_REWARD_AMOUNT;

        // Update user progress
        user_progress.set(user.clone(), progress.clone());
        env.storage()
            .instance()
            .set(&USER_PROGRESS_KEY, &user_progress);

        // Update leaderboard
        Self::_update_leaderboard(&env, &user, &progress);

        // Mint reward tokens
        // Note: The contract needs to be authorized to mint from the reward token contract
        let reward_token: Address = env.storage().instance().get(&REWARD_TOKEN_KEY).unwrap();
        let args = vec![
            &env,
            user.clone().into_val(&env),
            DISCUSSION_REWARD_AMOUNT.into_val(&env),
        ];
        env.invoke_contract::<()>(&reward_token, &symbol_short!("mint"), args);
    }

    /// Complete a reading challenge
    pub fn complete_challenge(env: Env, user: Address, challenge_id: u32) {
        user.require_auth();

        // Verify challenge exists
        let challenges: SorobanMap<u32, Challenge> =
            env.storage().instance().get(&CHALLENGES_KEY).unwrap();
        let challenge = challenges
            .get(challenge_id)
            .unwrap_or_else(|| panic!("Challenge not found"));

        // Get or create user progress
        let mut user_progress: SorobanMap<Address, UserProgress> =
            env.storage().instance().get(&USER_PROGRESS_KEY).unwrap();

        let mut progress = user_progress.get(user.clone()).unwrap_or(UserProgress {
            user: user.clone(),
            books_completed: Vec::new(&env),
            discussions_count: 0,
            challenges_completed: Vec::new(&env),
            total_tokens: 0,
            tokens_earned: 0,
            tokens_redeemed: 0,
        });

        // Check if challenge already completed
        if progress.challenges_completed.contains(challenge_id) {
            panic!("Challenge already completed");
        }

        // Add challenge to completed list
        progress.challenges_completed.push_back(challenge_id);
        progress.total_tokens += challenge.reward_amount;
        progress.tokens_earned += challenge.reward_amount;

        // Update user progress
        user_progress.set(user.clone(), progress.clone());
        env.storage()
            .instance()
            .set(&USER_PROGRESS_KEY, &user_progress);

        // Update leaderboard
        Self::_update_leaderboard(&env, &user, &progress);

        // Mint reward tokens
        // Note: The contract needs to be authorized to mint from the reward token contract
        let reward_token: Address = env.storage().instance().get(&REWARD_TOKEN_KEY).unwrap();
        let args = vec![
            &env,
            user.clone().into_val(&env),
            challenge.reward_amount.into_val(&env),
        ];
        env.invoke_contract::<()>(&reward_token, &symbol_short!("mint"), args);
    }

    // ============= View Functions =============

    /// Get user progress
    pub fn get_user_progress(env: Env, user: Address) -> UserProgress {
        let user_progress: SorobanMap<Address, UserProgress> =
            env.storage().instance().get(&USER_PROGRESS_KEY).unwrap();

        let user_clone = user.clone();
        user_progress
            .get(user_clone.clone())
            .unwrap_or(UserProgress {
                user: user_clone,
                books_completed: Vec::new(&env),
                discussions_count: 0,
                challenges_completed: Vec::new(&env),
                total_tokens: 0,
                tokens_earned: 0,
                tokens_redeemed: 0,
            })
    }

    /// Get book information
    pub fn get_book(env: Env, book_id: u32) -> Book {
        let books: SorobanMap<u32, Book> = env.storage().instance().get(&BOOKS_KEY).unwrap();
        books
            .get(book_id)
            .unwrap_or_else(|| panic!("Book not found"))
    }

    /// Get challenge information
    pub fn get_challenge(env: Env, challenge_id: u32) -> Challenge {
        let challenges: SorobanMap<u32, Challenge> =
            env.storage().instance().get(&CHALLENGES_KEY).unwrap();
        challenges
            .get(challenge_id)
            .unwrap_or_else(|| panic!("Challenge not found"))
    }

    /// Get leaderboard entry for a user
    pub fn get_leaderboard_entry(env: Env, user: Address) -> LeaderboardEntry {
        let leaderboard: SorobanMap<Address, i128> =
            env.storage().instance().get(&LEADERBOARD_KEY).unwrap();

        let score = leaderboard.get(user.clone()).unwrap_or(0);

        // Calculate rank (simplified - in production, you'd want to sort all entries)
        // Note: user_progress is loaded but not used in rank calculation (simplified version)
        let _user_progress: SorobanMap<Address, UserProgress> =
            env.storage().instance().get(&USER_PROGRESS_KEY).unwrap();

        let rank = 1u32;
        // Note: In a real implementation, you'd want to maintain a sorted leaderboard
        // This is a simplified version that just returns the score
        // For full leaderboard functionality, you'd need to iterate and count users with higher scores

        LeaderboardEntry { user, score, rank }
    }

    /// Get all books (returns a vector of book IDs)
    pub fn get_all_books(env: Env) -> Vec<u32> {
        env.storage()
            .instance()
            .get(&BOOK_IDS_KEY)
            .unwrap_or_else(|| Vec::new(&env))
    }

    /// Get all challenges for a book
    pub fn get_book_challenges(env: Env, book_id: u32) -> Vec<u32> {
        let challenges: SorobanMap<u32, Challenge> = env
            .storage()
            .instance()
            .get(&CHALLENGES_KEY)
            .unwrap_or_else(|| SorobanMap::new(&env));

        let challenge_ids: Vec<u32> = env
            .storage()
            .instance()
            .get(&CHALLENGE_IDS_KEY)
            .unwrap_or_else(|| Vec::new(&env));

        let mut result = Vec::new(&env);
        for i in 0..challenge_ids.len() {
            let challenge_id = challenge_ids.get(i).unwrap();
            if let Some(challenge) = challenges.get(challenge_id) {
                if challenge.book_id == book_id {
                    result.push_back(challenge_id);
                }
            }
        }
        result
    }

    // ============= Internal Helper Functions =============

    fn _check_admin(env: &Env) {
        let admin: Address = env.storage().instance().get(&ADMIN_KEY).unwrap();
        admin.require_auth();
    }

    fn _update_leaderboard(env: &Env, user: &Address, progress: &UserProgress) {
        let mut leaderboard: SorobanMap<Address, i128> =
            env.storage().instance().get(&LEADERBOARD_KEY).unwrap();

        // Update score based on total tokens earned
        leaderboard.set(user.clone(), progress.total_tokens);
        env.storage().instance().set(&LEADERBOARD_KEY, &leaderboard);
    }
}

mod test;
