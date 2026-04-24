# Project Title

License Manager – A Soroban Smart Contract for Software License Activation on Stellar

## Project Vision

This project provides a **smart contract solution for software license activation** on the Stellar blockchain. It demonstrates:
- How to write a Soroban smart contract in Rust
- How to manage persistent storage (license types and user licenses)
- How to handle user authentication in smart contracts
- How to deploy and interact with contracts on Stellar Testnet

The goal is to provide a reliable, transparent license management system that leverages blockchain technology for verifiable software licensing.

---

## Description

A Soroban smart contract that enables software license activation on Stellar Testnet. License types can be created by an admin, and users can purchase and verify licenses in a decentralized manner.

---

## Features

### 1. Admin License Management
- Admin can create multiple license types
- Each license type has: software name, price, and duration (in days)
- On-chain tracking of all license types

### 2. User License Purchase
- Users can purchase licenses they are authorized for
- Each user license stores an expiration timestamp
- Purchase history stored permanently on blockchain

### 3. License Verification
- Anyone can verify if a user has a valid license
- Returns boolean indicating license validity
- Transparent and verifiable on-chain

### 4. Query Functions
- Get license type details (software name, price, duration)
- Get user license expiration timestamp
- Efficient lookup using Map data structures

---

## Contract Interface

### Functions

- **`init(admin: Address)`** - Initialize the contract with an admin address
- **`create_license(license_id: u64, software_name: String, price: u64, duration_days: u64)`** - Admin creates a license type
- **`purchase_license(license_id: u64, user: Address, expiration: u64)`** - User purchases a license
- **`verify_license(license_id: u64, user: Address)`** - Returns bool indicating if user has valid license
- **`get_license(license_id)`** - Returns (software_name, price, duration_days)
- **`get_user_license(license_id, user)`** - Returns expiration timestamp

### Storage

- **`licenses: Map<u64, (String, u64, u64)>`** - Maps license_id to (software_name, price, duration_days)
- **`user_licenses: Map<(u64, Address), u64>`** - Maps (license_id, user) to expiration timestamp

---

## Contract

- **Network**: Stellar Testnet
- **Contract ID**: [CCHCMQI3WKC76KQZ42HSBTGID3GHGFBZWQGNQZ6KVSSWPDH4N7XQX56K](https://stellar.expert/explorer/testnet/tx/f53e256c9b01ef56bbd730cef295eaddac868f34a5456eb52e92b82a26fde763)

![screenshot](https://i.ibb.co/wrQGBVw5/image.png)

---

## Future Scopes

### 1. Payment Integration
- Integrate with Stellar tokens (XLM, custom tokens) for license purchases
- Add payment validation before license activation

### 2. Admin Dashboard
- Build a frontend interface for admin to manage license types
- Add analytics and reporting features

### 3. License Transfer
- Allow users to transfer their licenses to other addresses
- Add ownership tracking and transfer validation

### 4. Time-based Licensing
- Support for subscription-based models
- Automatic expiration and renewal mechanisms

### 5. Frontend dApp
- Build a web interface using React or plain HTML/JS for easier user interaction
- Display license status and purchase history

### 6. Batch Operations
- Support bulk license creation and management
- Efficient batch verification for multiple users

---

## Profile

- **Name:** yihangikw640
