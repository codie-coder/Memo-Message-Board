#![allow(non_snake_case)]
#![no_std]
use soroban_sdk::{contract, contracttype, contractimpl, log, Env, String, Symbol, symbol_short, Address};

// Structure to store individual message details
#[contracttype]
#[derive(Clone)]
pub struct Message {
    pub msg_id: u64,
    pub author: Address,
    pub content: String,
    pub timestamp: u64,
}

// Mapping message ID to Message struct
#[contracttype]
pub enum MessageBoard {
    Message(u64)
}

// Symbol for tracking total message count
const MSG_COUNT: Symbol = symbol_short!("MSG_CNT");

#[contract]
pub struct MemoMessageBoard;

#[contractimpl]
impl MemoMessageBoard {
    
    // Function to post a new message on the board
    pub fn post_message(env: Env, author: Address, content: String) -> u64 {
        // Verify the author
        author.require_auth();
        
        // Get current message count and increment
        let mut msg_count: u64 = env.storage().instance().get(&MSG_COUNT).unwrap_or(0);
        msg_count += 1;
        
        // Get current timestamp
        let timestamp = env.ledger().timestamp();
        
        // Create new message
        let new_message = Message {
            msg_id: msg_count,
            author: author.clone(),
            content: content.clone(),
            timestamp,
        };
        
        // Store the message
        env.storage().instance().set(&MessageBoard::Message(msg_count), &new_message);
        
        // Update message count
        env.storage().instance().set(&MSG_COUNT, &msg_count);
        
        // Extend storage TTL
        env.storage().instance().extend_ttl(5000, 5000);
        
        log!(&env, "Message posted with ID: {}", msg_count);
        
        msg_count
    }
    
    // Function to retrieve a specific message by ID
    pub fn get_message(env: Env, msg_id: u64) -> Message {
        let key = MessageBoard::Message(msg_id);
        
        env.storage().instance().get(&key).unwrap_or(Message {
            msg_id: 0,
            author: Address::from_string(&String::from_str(&env, "GAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAWHF")),
            content: String::from_str(&env, "Message_Not_Found"),
            timestamp: 0,
        })
    }
    
    // Function to get total number of messages posted
    pub fn get_message_count(env: Env) -> u64 {
        env.storage().instance().get(&MSG_COUNT).unwrap_or(0)
    }
    
    // Function to get the latest message
    pub fn get_latest_message(env: Env) -> Message {
        let msg_count: u64 = env.storage().instance().get(&MSG_COUNT).unwrap_or(0);
        
        if msg_count > 0 {
            Self::get_message(env, msg_count)
        } else {
            Message {
                msg_id: 0,
                author: Address::from_string(&String::from_str(&env, "GAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAWHF")),
                content: String::from_str(&env, "No_Messages_Yet"),
                timestamp: 0,
            }
        }
    }
}

#[cfg(test)]
mod test {
    use super::*;
    use soroban_sdk::Env;

    #[test]
    fn test_post_and_retrieve_message() {
        let env = Env::default();
        let contract_id = env.register_contract(None, MemoMessageBoard);
        let client = MemoMessageBoardClient::new(&env, &contract_id);
        
        let author = Address::generate(&env);
        let content = String::from_str(&env, "Hello, Stellar!");
        
        // Post a message
        let msg_id = client.post_message(&author, &content);
        assert_eq!(msg_id, 1);
        
        // Retrieve the message
        let message = client.get_message(&msg_id);
        assert_eq!(message.msg_id, 1);
        assert_eq!(message.content, content);
    }
}