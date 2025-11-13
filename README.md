# Peer-to-Peer Marketplace for Freelance Services

## Project Title
**Stellar Freelance Marketplace Smart Contract**

## Project Description
A decentralized peer-to-peer marketplace built on the Stellar blockchain using Soroban smart contracts. This platform enables clients to hire freelancers for services with built-in escrow functionality, ensuring secure and transparent transactions. Payments are held in escrow until the work is completed and approved by the client, protecting both parties in the transaction.

The smart contract utilizes Stellar tokens for payment processing and provides a trustless environment where:
- Clients can create jobs with predefined payment amounts
- Freelancers can mark jobs as completed
- Clients can release payment from escrow upon satisfaction with the work
- All transactions are recorded immutably on the blockchain

## Project Vision
Our vision is to revolutionize the freelance economy by creating a transparent, secure, and decentralized marketplace that eliminates intermediaries, reduces transaction fees, and ensures fair payment practices. By leveraging Stellar's fast and low-cost blockchain infrastructure combined with Soroban's smart contract capabilities, we aim to:

- **Empower Freelancers**: Provide instant access to global opportunities without geographical barriers
- **Protect Clients**: Ensure work quality through escrow-based payment releases
- **Build Trust**: Create a transparent system where all parties can verify transaction history
- **Reduce Costs**: Minimize platform fees compared to traditional freelance marketplaces
- **Enable Financial Inclusion**: Allow anyone with internet access to participate in the global freelance economy

## Key Features

### 1. **Job Creation with Escrow**
- Clients can create jobs by specifying the freelancer, job description, and payment amount
- Payment is held in escrow automatically when a job is created
- Requires client authentication to ensure security

### 2. **Work Completion Verification**
- Freelancers can mark jobs as completed once work is finished
- Only the assigned freelancer can update the completion status
- Prevents unauthorized status changes and ensures accountability

### 3. **Secure Payment Release**
- Clients review completed work and release payment from escrow
- Payment is only released after job completion is verified
- Protects both parties from fraud and disputes

### 4. **Transparent Job Tracking**
- All job details are stored on-chain and publicly verifiable
- Anyone can query job status, payment amount, and completion status
- Creates an immutable record of all marketplace activities

### 5. **Built-in Security**
- Authentication requirements for all critical operations
- Role-based access control (clients vs. freelancers)
- State validation to prevent double payments or unauthorized actions

## Future Scope

### Phase 1: Enhanced Features
- **Dispute Resolution System**: Implement multi-signature arbitration for contested jobs
- **Rating & Review System**: Allow clients and freelancers to rate each other
- **Milestone-based Payments**: Support partial payments for long-term projects
- **Multi-token Support**: Enable payments in various Stellar tokens and assets

### Phase 2: Platform Expansion
- **Job Categories & Tags**: Organize services by industry and skill type
- **Search & Discovery**: Advanced filtering and recommendation algorithms
- **Profile Management**: Comprehensive portfolios for freelancers
- **Messaging System**: Secure on-chain or off-chain communication between parties

### Phase 3: Advanced Functionality
- **DAO Governance**: Community-driven platform decisions and fee structures
- **Staking Mechanism**: Reputation staking for freelancers to build trust
- **Insurance Pool**: Optional insurance for high-value projects
- **Cross-chain Integration**: Bridge to other blockchain networks
- **AI-powered Matching**: Smart algorithms to connect clients with ideal freelancers

### Phase 4: Ecosystem Development
- **Mobile Application**: Native iOS and Android apps
- **API for Developers**: Allow third-party integrations
- **Analytics Dashboard**: Comprehensive metrics for users and administrators
- **Skill Verification**: Integration with credential verification services
- **Automated Tax Reporting**: Tools for freelancers to manage income reporting

---

## Technical Stack
- **Blockchain**: Stellar
- **Smart Contract Platform**: Soroban
- **Language**: Rust
- **SDK**: soroban-sdk

## Smart Contract Functions

| Function | Description | Access |
|----------|-------------|--------|
| `create_job` | Creates a new job with escrow payment | Client only |
| `complete_job` | Marks job as completed | Freelancer only |
| `release_payment` | Releases payment from escrow | Client only |
| `view_job` | Views job details by ID | Public |

## Getting Started

### Prerequisites
- Rust toolchain
- Soroban CLI
- Stellar account with testnet/mainnet tokens

### Installation
```bash
# Clone the repository
git clone <repository-url>

# Build the contract
soroban contract build

# Deploy to Stellar testnet
soroban contract deploy \
  --wasm target/wasm32-unknown-unknown/release/freelance_marketplace.wasm \
  --network testnet
```

### Usage Example
```bash
# Create a job
soroban contract invoke \
  --id <CONTRACT_ID> \
  --network testnet \
  -- create_job \
  --client <CLIENT_ADDRESS> \
  --freelancer <FREELANCER_ADDRESS> \
  --description "Website Development" \
  --amount 1000

# Complete job
soroban contract invoke \
  --id <CONTRACT_ID> \
  --network testnet \
  -- complete_job \
  --job_id 1 \
  --freelancer <FREELANCER_ADDRESS>

# Release payment
soroban contract invoke \
  --id <CONTRACT_ID> \
  --network testnet \
  -- release_payment \
  --job_id 1 \
  --client <CLIENT_ADDRESS>
```

## License
This project is open-source and available under the MIT License.

## Contributing
Contributions are welcome! Please feel free to submit pull requests or open issues for bugs and feature requests.

---

**Built with ❤️ on Stellar**

![alt text](image.png)