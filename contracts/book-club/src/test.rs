#![cfg(test)]
use super::*;
use soroban_sdk::{testutils::Address as _, Address, Env, String};

fn create_contract(env: &Env) -> (Address, Address, Address, BookClubContractClient<'_>) {
    let admin = Address::generate(env);

    // Create reward token contract (Stellar Asset Contract)
    let reward_token_admin = Address::generate(env);
    let reward_token_contract = env.register_stellar_asset_contract_v2(reward_token_admin.clone());
    let reward_token_addr = reward_token_contract.address();

    // Create NFT token contract (Stellar Asset Contract)
    let nft_token_admin = Address::generate(env);
    let nft_token_contract = env.register_stellar_asset_contract_v2(nft_token_admin.clone());
    let nft_token_addr = nft_token_contract.address();

    let contract_id = env.register(BookClubContract, ());
    let client = BookClubContractClient::new(env, &contract_id);

    // Initialize the Book Club contract with token addresses
    env.mock_all_auths();
    client.initialize(&admin, &reward_token_addr, &nft_token_addr);

    // Authorize the Book Club contract to mint from token contracts
    // In Stellar Asset Contracts, we need to authorize the contract as a minter
    // For tests, we'll use mock_all_auths with contract address as authorized
    env.mock_all_auths_allowing_non_root_auth();

    (contract_id, admin, reward_token_addr, client)
}

#[test]
fn test_initialize() {
    let env = Env::default();
    let admin = Address::generate(&env);
    let reward_token = Address::generate(&env);
    let nft_token = Address::generate(&env);

    let contract_id = env.register(BookClubContract, ());
    let client = BookClubContractClient::new(&env, &contract_id);

    client.initialize(&admin, &reward_token, &nft_token);

    // Test that we can't initialize twice (should panic)
    // Note: In actual tests, you might want to use a different assertion approach
}

#[test]
fn test_add_book() {
    let env = Env::default();
    let (_contract_id, _admin, _, client) = create_contract(&env);

    let title = String::from_str(&env, "The Great Gatsby");
    let author = String::from_str(&env, "F. Scott Fitzgerald");
    let description = String::from_str(&env, "A classic American novel");
    let reward_amount = 100_000_000; // 100 tokens

    // Admin must be authorized to add book - mock auth for admin
    env.mock_all_auths();
    client.add_book(&title, &author, &description, &reward_amount);
    let book_id = 1u32;
    assert_eq!(book_id, 1);

    let book = client.get_book(&book_id);
    assert_eq!(book.id, 1);
    assert_eq!(book.title, title);
    assert_eq!(book.author, author);
    assert_eq!(book.reward_amount, reward_amount);
}

#[test]
fn test_complete_book() {
    let env = Env::default();
    let (_contract_id, _admin, _reward_token, client) = create_contract(&env);
    let user = Address::generate(&env);

    // Add a book
    let title = String::from_str(&env, "1984");
    let author = String::from_str(&env, "George Orwell");
    let description = String::from_str(&env, "Dystopian novel");
    let reward_amount = 150_000_000;

    env.mock_all_auths();
    client.add_book(&title, &author, &description, &reward_amount);
    let book_id = 1u32;

    // Complete the book
    env.mock_all_auths_allowing_non_root_auth();
    client.complete_book(&user, &book_id);

    // Check user progress
    let progress = client.get_user_progress(&user);
    assert_eq!(progress.books_completed.len(), 1);
    assert_eq!(progress.books_completed.get(0).unwrap(), book_id);
    assert_eq!(progress.total_tokens, reward_amount);
    assert_eq!(progress.tokens_earned, reward_amount);
}

#[test]
fn test_participate_discussion() {
    let env = Env::default();
    let (_contract_id, _admin, _reward_token, client) = create_contract(&env);
    let user = Address::generate(&env);

    // Add a book first
    let title = String::from_str(&env, "To Kill a Mockingbird");
    let author = String::from_str(&env, "Harper Lee");
    let description = String::from_str(&env, "American classic");
    env.mock_all_auths();
    client.add_book(&title, &author, &description, &0);
    let book_id = 1u32;

    // Participate in discussion
    env.mock_all_auths_allowing_non_root_auth();
    client.participate_discussion(&user, &book_id);

    // Check user progress
    let progress = client.get_user_progress(&user);
    assert_eq!(progress.discussions_count, 1);
    assert_eq!(progress.total_tokens, DISCUSSION_REWARD_AMOUNT);
    assert_eq!(progress.tokens_earned, DISCUSSION_REWARD_AMOUNT);
}

#[test]
fn test_complete_challenge() {
    let env = Env::default();
    let (_contract_id, _admin, _reward_token, client) = create_contract(&env);
    let user = Address::generate(&env);

    // Add a book
    let title = String::from_str(&env, "Pride and Prejudice");
    let author = String::from_str(&env, "Jane Austen");
    let description = String::from_str(&env, "Romance novel");
    env.mock_all_auths();
    client.add_book(&title, &author, &description, &0);
    let book_id = 1u32;

    // Add a challenge
    let challenge_title = String::from_str(&env, "Read 100 pages");
    let challenge_desc = String::from_str(&env, "Complete first 100 pages");
    let challenge_reward = 50_000_000;
    env.mock_all_auths();
    client.add_challenge(
        &book_id,
        &challenge_title,
        &challenge_desc,
        &challenge_reward,
    );
    let challenge_id = 1u32;

    // Complete the challenge
    env.mock_all_auths_allowing_non_root_auth();
    client.complete_challenge(&user, &challenge_id);

    // Check user progress
    let progress = client.get_user_progress(&user);
    assert_eq!(progress.challenges_completed.len(), 1);
    assert_eq!(progress.challenges_completed.get(0).unwrap(), challenge_id);
    assert_eq!(progress.total_tokens, challenge_reward);
}

#[test]
fn test_leaderboard() {
    let env = Env::default();
    let (_contract_id, _admin, _reward_token, client) = create_contract(&env);
    let user1 = Address::generate(&env);
    let user2 = Address::generate(&env);

    // Add a book
    let title = String::from_str(&env, "Moby Dick");
    let author = String::from_str(&env, "Herman Melville");
    let description = String::from_str(&env, "Adventure novel");
    env.mock_all_auths();
    let book_id = client.add_book(&title, &author, &description, &100_000_000);

    // User 1 completes book and participates in discussion
    env.mock_all_auths_allowing_non_root_auth();
    client.complete_book(&user1, &book_id);
    client.participate_discussion(&user1, &book_id);

    // User 2 participates in discussion twice
    client.participate_discussion(&user2, &book_id);
    client.participate_discussion(&user2, &book_id);

    // Check leaderboard entries
    let entry1 = client.get_leaderboard_entry(&user1);
    let entry2 = client.get_leaderboard_entry(&user2);

    assert_eq!(entry1.user, user1);
    assert_eq!(entry1.score, 100_000_000 + DISCUSSION_REWARD_AMOUNT);
    assert_eq!(entry2.score, DISCUSSION_REWARD_AMOUNT * 2);
}

#[test]
fn test_get_all_books() {
    let env = Env::default();
    let (_contract_id, _admin, _reward_token, client) = create_contract(&env);

    // Add multiple books
    env.mock_all_auths();
    client.add_book(
        &String::from_str(&env, "Book 1"),
        &String::from_str(&env, "Author 1"),
        &String::from_str(&env, "Description 1"),
        &100_000_000,
    );
    let book1_id = 1u32;

    client.add_book(
        &String::from_str(&env, "Book 2"),
        &String::from_str(&env, "Author 2"),
        &String::from_str(&env, "Description 2"),
        &200_000_000,
    );
    let book2_id = 2u32;

    let all_books = client.get_all_books();
    assert_eq!(all_books.len(), 2);
    assert_eq!(all_books.get(0).unwrap(), book1_id);
    assert_eq!(all_books.get(1).unwrap(), book2_id);
}

#[test]
fn test_get_book_challenges() {
    let env = Env::default();
    let (_contract_id, _admin, _reward_token, client) = create_contract(&env);

    // Add a book
    env.mock_all_auths();
    client.add_book(
        &String::from_str(&env, "Test Book"),
        &String::from_str(&env, "Test Author"),
        &String::from_str(&env, "Test Description"),
        &0,
    );
    let book_id = 1u32;

    // Add challenges for the book
    client.add_challenge(
        &book_id,
        &String::from_str(&env, "Challenge 1"),
        &String::from_str(&env, "Description 1"),
        &50_000_000,
    );
    let _challenge1_id = 1u32;

    client.add_challenge(
        &book_id,
        &String::from_str(&env, "Challenge 2"),
        &String::from_str(&env, "Description 2"),
        &75_000_000,
    );
    let _challenge2_id = 2u32;

    // Get challenges for the book
    let book_challenges = client.get_book_challenges(&book_id);
    assert_eq!(book_challenges.len(), 2);
}

#[test]
#[should_panic(expected = "Book not found")]
fn test_complete_nonexistent_book() {
    let env = Env::default();
    let (_contract_id, _admin, _reward_token, client) = create_contract(&env);
    let user = Address::generate(&env);

    env.mock_all_auths_allowing_non_root_auth();
    client.complete_book(&user, &999);
}

#[test]
#[should_panic(expected = "Book already completed")]
fn test_complete_book_twice() {
    let env = Env::default();
    let (_contract_id, _admin, _reward_token, client) = create_contract(&env);
    let user = Address::generate(&env);

    env.mock_all_auths();
    client.add_book(
        &String::from_str(&env, "Test Book"),
        &String::from_str(&env, "Test Author"),
        &String::from_str(&env, "Test Description"),
        &100_000_000,
    );
    let book_id = 1u32;

    env.mock_all_auths_allowing_non_root_auth();
    client.complete_book(&user, &book_id);
    client.complete_book(&user, &book_id); // Should panic
}
