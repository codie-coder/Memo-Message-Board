# Memo Message Board

## Project Title
**Memo Message Board** - A Decentralized Message Board on Stellar Network

## Project Description
The Memo Message Board is a decentralized application built on the Stellar blockchain using Soroban smart contracts. It enables users to post messages that are permanently stored on-chain, creating a transparent and immutable message board. Each message is timestamped and linked to the author's address, ensuring authenticity and traceability. This project demonstrates the power of blockchain technology in creating censorship-resistant communication platforms.

## Project Vision
Our vision is to create a decentralized communication platform where:
- **Freedom of Expression**: Users can post messages without central authority control or censorship
- **Transparency**: All messages are publicly accessible and verifiable on the blockchain
- **Immutability**: Once posted, messages cannot be altered or deleted, ensuring data integrity
- **Decentralization**: No single entity controls the message board, making it resilient to shutdown attempts
- **Global Accessibility**: Anyone with internet access can participate, regardless of geographic location

We envision this as a foundation for building more complex decentralized social media platforms, community forums, and public announcement systems on the Stellar network.

## Key Features

### 1. **Post Messages**
- Users can post messages with their authenticated address
- Each message is assigned a unique ID for easy retrieval
- Messages are timestamped automatically using blockchain ledger time
- Author authentication ensures message authenticity

### 2. **Retrieve Messages**
- Fetch any message by its unique ID
- View the complete message details including content, author, and timestamp
- Access the latest message posted on the board
- Check total message count on the platform

### 3. **Immutable Storage**
- All messages are stored permanently on the Stellar blockchain
- Content cannot be modified or deleted once posted
- Complete audit trail of all communications

### 4. **Author Verification**
- Each message is cryptographically linked to the author's address
- Authentication required before posting ensures accountability
- Transparent authorship prevents impersonation

## Future Scope

### Short-term Enhancements
- **Message Filtering**: Add tags or categories to organize messages
- **User Profiles**: Allow users to create profiles with display names and bio
- **Message Reactions**: Implement like/upvote functionality for messages
- **Reply System**: Enable threaded conversations and replies to messages

### Medium-term Development
- **Search Functionality**: Implement full-text search across all messages
- **Message Moderation**: Community-driven moderation through voting mechanisms
- **Rich Media Support**: Allow embedding images, links, and formatted text
- **Private Messaging**: Add encrypted peer-to-peer messaging capabilities
- **Notification System**: Alert users about replies or mentions

### Long-term Vision
- **Decentralized Governance**: DAO structure for platform decisions
- **Token Integration**: Reward system for quality content contributors
- **Cross-chain Compatibility**: Bridge to other blockchain networks
- **Mobile Applications**: Native iOS and Android apps
- **Content Monetization**: Allow creators to earn from their content
- **Advanced Analytics**: Insights dashboard for trending topics and user engagement
- **Spam Prevention**: AI-powered content filtering and reputation systems
- **Multilingual Support**: Automatic translation and language detection

### Technical Improvements
- **Gas Optimization**: Reduce transaction costs for posting messages
- **Scalability Solutions**: Implement layer-2 solutions for higher throughput
- **Enhanced Security**: Regular audits and bug bounty programs
- **API Development**: RESTful API for third-party integrations
- **Decentralized Storage**: Integrate with IPFS for larger content storage

---

## Installation & Deployment

### Prerequisites
- Rust and Cargo installed
- Soroban CLI installed
- Stellar account with test tokens (for testnet deployment)

### Build the Contract
```bash
cargo build --target wasm32-unknown-unknown --release
```

### Deploy to Stellar Network
```bash
soroban contract deploy \
  --wasm target/wasm32-unknown-unknown/release/memo_message_board.wasm \
  --source <YOUR_SECRET_KEY> \
  --network testnet
```

### Interact with the Contract
```bash
# Post a message
soroban contract invoke \
  --id <CONTRACT_ID> \
  --source <YOUR_SECRET_KEY> \
  --network testnet \
  -- post_message \
  --author <YOUR_ADDRESS> \
  --content "Hello, Stellar!"

# Get message by ID
soroban contract invoke \
  --id <CONTRACT_ID> \
  --network testnet \
  -- get_message \
  --msg_id 1

# Get total message count
soroban contract invoke \
  --id <CONTRACT_ID> \
  --network testnet \
  -- get_message_count

# Get latest message
soroban contract invoke \
  --id <CONTRACT_ID> \
  --network testnet \
  -- get_latest_message
```

---

## Contract Functions

| Function | Parameters | Returns | Description |
|----------|-----------|---------|-------------|
| `post_message` | `author: Address, content: String` | `u64` | Posts a new message and returns its ID |
| `get_message` | `msg_id: u64` | `Message` | Retrieves a specific message by ID |
| `get_message_count` | None | `u64` | Returns total number of messages |
| `get_latest_message` | None | `Message` | Returns the most recent message posted |

---

## Contributing
We welcome contributions! Please feel free to submit pull requests, report bugs, or suggest new features.

## License
This project is open-source and available under the MIT License.

## Contact
Contract_id:CDN35DSDF4ORLAILH3YUIFYMYE7W7BSSBWYIJZIEUCLF44KI2OE6H4XY
![alt text](image-1.png)

**Built with ❤️ on Stellar using Soroban**