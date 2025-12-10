# Blockchain Protocol Specification

**Version:** 1.0.0
**Last Updated:** 2024
**Purpose:** Technical specification for interoperability between blockchain nodes

---

## Table of Contents

1. [Introduction](#1-introduction)
2. [Data Structures](#2-data-structures)
3. [Serialization Format](#3-serialization-format)
4. [Cryptographic Specifications](#4-cryptographic-specifications)
5. [Validation Rules](#5-validation-rules)
6. [Network Protocol](#6-network-protocol)
7. [Consensus Mechanism](#7-consensus-mechanism)
8. [Implementation Checklist](#8-implementation-checklist)

---

## 1. Introduction

This document defines the protocol specifications for a distributed blockchain network. All participating nodes MUST implement these specifications to ensure compatibility and successful communication.

### 1.1 Design Philosophy

- **UTXO Model**: Unspent Transaction Output model similar to Bitcoin
- **Account Addressing**: 20-byte addresses derived from public key hashes
- **Block Structure**: Linear chain with cryptographic linking
- **Consensus**: To be agreed upon by implementation teams

### 1.2 Terminology

- **UTXO**: Unspent Transaction Output
- **Coinbase Transaction**: First transaction in a block (mining reward)
- **Genesis Block**: First block in the blockchain (index = 0)
- **Mempool**: Pool of unconfirmed transactions awaiting inclusion in blocks

---

## 2. Data Structures

### 2.1 Transaction

A transaction represents a transfer of value from one or more inputs to one or more outputs.

#### Structure

```
Transaction {
    inputs: Vec<TxInput>,
    outputs: Vec<TxOutput>,
}
```

#### Fields

- **inputs**: Vector of transaction inputs (empty for coinbase transactions)
- **outputs**: Vector of transaction outputs (at least one required)

#### Constraints

- Regular transactions MUST have at least one input and one output
- Coinbase transactions MUST have zero inputs and at least one output
- Sum of output amounts MUST NOT exceed sum of input amounts
- All output amounts MUST be greater than zero

### 2.2 Transaction Input (TxInput)

References a previous transaction output and provides proof of ownership.

#### Structure

```
TxInput {
    previous_tx_id: [u8; 32],
    output_index: u32,
    signature: Signature,
    public_key: PublicKey,
}
```

#### Fields

- **previous_tx_id**: 32-byte hash of the transaction containing the output being spent
- **output_index**: Index of the output in the previous transaction (0-based)
- **signature**: Cryptographic signature proving ownership
- **public_key**: Public key corresponding to the recipient of the previous output

#### Validation

1. The previous transaction MUST exist in the UTXO set
2. The output index MUST be valid for that transaction
3. The hash of the public key MUST match the recipient address of the previous output
4. The signature MUST be valid for the transaction data

### 2.3 Transaction Output (TxOutput)

Represents a new UTXO that can be spent in future transactions.

#### Structure

```
TxOutput {
    amount: u64,
    recipient: [u8; 20],
}
```

#### Fields

- **amount**: Amount in smallest units (e.g., satoshis)
- **recipient**: 20-byte address of the recipient (hash of public key)

#### Constraints

- Amount MUST be greater than 0
- Amount MUST be representable in u64 (max: 18,446,744,073,709,551,615)

### 2.4 Block

A block contains a set of transactions and links to the previous block.

#### Structure

```
Block {
    hash: Hash,
    index: u32,
    prev_block_hash: Hash,
    timestamp: u128,
    transactions: Vec<Transaction>,
    author: PublicKey,
    signature: Signature,
}
```

#### Fields

- **hash**: 32-byte BLAKE3 hash of the block contents
- **index**: Block height (0 for genesis, increments by 1)
- **prev_block_hash**: Hash of the previous block (zero hash for genesis)
- **timestamp**: Unix timestamp in milliseconds (u128)
- **transactions**: Vector of transactions (at least one required)
- **author**: Public key of the block creator/miner
- **signature**: Block creator's signature

#### Constraints

- First transaction MUST be a coinbase transaction
- All other transactions MUST NOT be coinbase transactions
- No duplicate transactions within a block
- All transactions MUST be valid against the UTXO set
- Block hash MUST be correctly computed
- prev_block_hash MUST match the previous block's hash

### 2.5 Address Format

Addresses are 20-byte hashes derived from public keys.

#### Derivation

```
address = BLAKE3(public_key_bytes)[0..20]
```

#### Process

1. Serialize the public key to bytes
2. Compute BLAKE3 hash (32 bytes)
3. Take the first 20 bytes as the address

### 2.6 Blockchain

The main blockchain data structure that maintains the entire chain state.

#### Structure

```
Blockchain {
    id: String,
    utxo_set: UTXOSet,
    blocks: Vec<Block>,
    block_by_hash: HashMap<Hash, usize>,
}
```

#### Fields

- **id**: Unique identifier for this blockchain instance
- **utxo_set**: Current set of all unspent transaction outputs (UTXO set)
- **blocks**: Ordered vector of all blocks in the chain (genesis at index 0)
- **block_by_hash**: Index mapping from block hash to position in blocks vector

#### Purpose

- **utxo_set**: Provides O(1) lookup for transaction validation without scanning entire blockchain
- **blocks**: Maintains complete transaction history for auditing and reorganizations
- **block_by_hash**: Enables O(1) block lookup by hash for network queries

#### State Management

The blockchain maintains two complementary views of state:

1. **Current State** (`utxo_set`): 
   - Snapshot of all currently spendable outputs
   - Updated atomically when blocks are added
   - Used for transaction validation

2. **Historical State** (`blocks`):
   - Complete immutable history
   - Used for block queries and chain reorganization
   - Can reconstruct UTXO set from genesis

**Important**: The UTXO set MUST always be consistent with the blocks vector. This is guaranteed by the validate-then-apply pattern (see Section 5.4).

### 2.7 UTXO Reference (UtxoRef)

A reference that uniquely identifies a specific unspent transaction output.

#### Structure

```
UtxoRef {
    tx_hash: Hash,
    output_index: u32,
}
```

#### Fields

- **tx_hash**: 32-byte hash of the transaction containing the output
- **output_index**: Index of the output within that transaction (0-based)

#### Purpose

Used as a key in the UTXO set to uniquely identify outputs. Two UtxoRefs are equal if and only if both the transaction hash and output index match.

### 2.8 Unspent Transaction Output (Utxo)

Represents the value and ownership information of a spendable output.

#### Structure

```
Utxo {
    amount: u64,
    recipient: [u8; 20],
}
```

#### Fields

- **amount**: Value in smallest units (must be > 0)
- **recipient**: 20-byte address of the owner (hash of public key)

#### Purpose

Stores the essential information needed to validate whether an input can spend this output:
- The amount (to check sufficient funds)
- The recipient (to verify signature matches)

### 2.9 UTXO Set (UTXOSet)

A collection of all currently unspent transaction outputs in the blockchain.

#### Structure

```
UTXOSet {
    utxos: HashMap<UtxoRef, Utxo>,
}
```

#### Fields

- **utxos**: HashMap mapping UTXO references to UTXO data

#### Operations

The UTXO set supports the following operations:

1. **get(utxo_ref)**: O(1) lookup to check if UTXO exists and retrieve its data
2. **add(utxo_ref, utxo)**: Add a new UTXO (from transaction output)
3. **remove(utxo_ref)**: Remove a spent UTXO (from transaction input)
4. **get_balance(address)**: O(n) scan to sum all UTXOs for an address

#### State Transitions

When a transaction is applied:
1. All input UTXOs are removed from the set
2. All output UTXOs are added to the set

**Critical**: These operations MUST be atomic per transaction to prevent inconsistent state (see Section 5.4).

#### Size Considerations

The UTXO set size grows with:
- Number of unique addresses receiving funds
- Frequency of transactions creating change outputs
- Lack of UTXO consolidation

Implementations SHOULD consider:
- Database backend for large UTXO sets (millions of entries)
- Efficient serialization for persistence
- Caching strategies for frequently accessed UTXOs

---

## 3. Serialization Format

All data structures MUST be serialized in a deterministic, platform-independent manner for network transmission and hashing.

### 3.1 Endianness

**All multi-byte integers MUST use little-endian byte order.**

### 3.2 Transaction Serialization

#### Format

```
[num_inputs: u32]
[input_0]
[input_1]
...
[input_n]
[num_outputs: u32]
[output_0]
[output_1]
...
[output_m]
```

#### TxInput Serialization

```
[previous_tx_id: 32 bytes]
[output_index: 4 bytes (u32)]
[public_key_length: varies by crypto backend]
[public_key_bytes: varies]
```

**Note:** Signatures are NOT included in the serialization used for transaction hash computation, but ARE included when transmitting the full transaction over the network.

#### TxOutput Serialization

```
[amount: 8 bytes (u64)]
[recipient: 20 bytes]
```

#### Total Size Calculation

```
Transaction size = 4 + (num_inputs * input_size) + 4 + (num_outputs * 28)
```

### 3.3 Block Serialization

Block serialization format for transmission (to be defined by implementing teams):

```
[index: 4 bytes (u32)]
[prev_block_hash: 32 bytes]
[timestamp: 16 bytes (u128)]
[num_transactions: 4 bytes (u32)]
[transaction_0]
[transaction_1]
...
[transaction_n]
[author_public_key_length: varies]
[author_public_key: varies]
[signature_length: varies]
[signature: varies]
```

### 3.4 Hash Computation

#### Transaction Hash

The transaction hash is computed by hashing the following components in order (through hasher struct):

```
BLAKE3(
    num_inputs (u32) ||
    for each input:
        previous_tx_id (32 bytes) ||
        output_index (u32) ||
        public_key_bytes ||
    num_outputs (u32) ||
    for each output:
        amount (u64) ||
        recipient (20 bytes)
)
```

**Important:** Signatures are NOT included in transaction hash computation.

#### Block Hash

The block hash is computed by hashing:

```
BLAKE3(
    index (u32) ||
    prev_block_hash (32 bytes) ||
    timestamp (u128) ||
    num_transactions (u32) ||
    for each transaction:
        transaction_hash (32 bytes) ||
    author_public_key_bytes ||
    signature_bytes
)
```

#### Signature Hash (for Input Signing)

When signing a specific input at index `i`:

```
BLAKE3(
    num_inputs (u32) ||
    for each input at index j:
        previous_tx_id (32 bytes) ||
        output_index (u32) ||
        if j == i:
            public_key_bytes ||
    num_outputs (u32) ||
    for each output:
        amount (u64) ||
        recipient (20 bytes)
)
```

---

## 4. Cryptographic Specifications

### 4.1 Hash Function

**Algorithm:** BLAKE3

**Properties:**
- Output size: 256 bits (32 bytes)
- Collision resistant
- Pre-image resistant
- Deterministic

**Usage:**
- Transaction identifiers
- Block identifiers
- Address derivation
- Merkle tree construction (future)

### 4.2 Digital Signatures

Implementations MUST support at least one of the following signature schemes (i put examples of signatures i used, but we can decide together):

#### Option A: SECP256k1 (Bitcoin-compatible)

- **Algorithm:** ECDSA over secp256k1 curve
- **Public Key Format:** 65 bytes uncompressed (0x04 prefix + 32-byte x + 32-byte y) OR 33 bytes compressed
- **Private Key Size:** 32 bytes
- **Signature Format:** DER encoding (variable length, typically 70-72 bytes)
- **Library:** k256 + ecdsa (Rust), secp256k1 (C), or equivalent

#### Option B: ML-DSA (Post-Quantum)

- **Algorithm:** Dilithium5 (FIPS 204)
- **Public Key Size:** 2592 bytes
- **Private Key Size:** 4864 bytes (includes public key)
- **Signature Size:** 4627 bytes
- **Library:** pqcrypto-dilithium (Rust) or equivalent

#### Multi-Algorithm Support

If supporting multiple signature schemes:
- Each transaction input MUST indicate which algorithm was used
- Public keys and signatures MUST be tagged with algorithm identifiers
- All nodes MUST support verification of all enabled algorithms

**Recommendation:** Agree on a single signature scheme within your implementation group for simplicity.

### 4.3 Key Derivation

Address derivation from public key:

```
address = BLAKE3(public_key_bytes)[0..20]
```

This MUST be consistent across all implementations.

---

## 5. Validation Rules

All nodes MUST enforce these validation rules to maintain consensus.

### 5.1 Transaction Validation

A transaction is valid if and only if:

1. **Structure Validation:**
   - NOT empty (at least one output)
   - If coinbase: zero inputs, at least one output
   - If regular: at least one input, at least one output

2. **Output Validation:**
   - All output amounts > 0
   - Sum of outputs does not overflow u64

3. **Input Validation (non-coinbase only):**
   - All referenced UTXOs exist in the UTXO set (or created earlier in same block)
   - No duplicate inputs (double-spend within transaction or block)
   - For each input:
     - Previous transaction exists
     - Output index is valid
     - Public key hash matches UTXO recipient
     - Signature is valid

4. **Amount Validation:**
   - Sum of inputs >= Sum of outputs
   - Difference (fee) is non-negative

**Note:** When validating transactions within a block context, implementations MUST check both the main UTXO set AND the block-local created UTXOs to support transaction chaining.

### 5.2 Block Validation

A block is valid if and only if:

1. **Structure Validation:**
   - At least one transaction (coinbase)
   - First transaction is coinbase
   - All other transactions are NOT coinbase
   - No duplicate transactions in block (by transaction hash)

2. **Chain Validation:**
   - Index = previous block index + 1
   - prev_block_hash matches previous block's hash
   - Hash is correctly computed

3. **Transaction Validation:**
   - All transactions are individually valid
   - Validation considers block-local UTXO changes (see 5.4)
   - No double-spending within the block
   - Transactions may chain (tx2 can spend outputs of tx1)
   - Total coinbase reward <= block reward + sum of all transaction fees

4. **Temporal Validation:**
   - Timestamp is reasonable (within acceptable drift from current time)

5. **Signature Validation:**
   - Block signature is valid for the author's public key

**Implementation Note:** Use the validate-then-apply pattern described in section 5.4 to ensure atomicity.

### 5.3 Genesis Block Validation

The genesis block has special rules:

- index MUST be 0
- prev_block_hash MUST be zero (all zeros)
- May contain coinbase transaction(s) for initial distribution
- No regular transactions allowed

**Important:** All nodes MUST use the same genesis block. The genesis block hash serves as the network identifier.

### 5.4 UTXO Set Management

The UTXO set is a hashmap of unspent transaction outputs.

#### Validation Strategy (Validate-Then-Apply)

All implementations MUST follow this two-phase approach:

**Phase 1: Validation (No UTXO modifications)**
1. Track spent and created UTXOs within the block using temporary data structures:
   - `spent_utxos`: HashSet of UTXO references spent in this block
   - `created_utxos`: HashMap of UTXO references created in this block
2. For each transaction in order:
   - Validate all inputs exist (in main UTXO set OR created earlier in this block)
   - Check no UTXO is spent twice within the block
   - Validate signatures, amounts, and business rules
   - Track spent/created UTXOs for subsequent transaction validation
3. If ANY validation fails, reject the entire block

**Phase 2: Application (Atomic per block)**
1. Only after ALL transactions are validated, apply them to UTXO set:
   - For each transaction:
     - Remove spent UTXOs (inputs)
     - Add new UTXOs (outputs)
2. If application fails (should not happen after validation), the blockchain state is corrupted

#### Memory Optimization

Implementations SHOULD NOT clone the entire UTXO set for validation. Instead:
- Use the actual UTXO set for lookups (read-only)
- Track only block-local changes in temporary structures
- This reduces memory usage from O(n) to O(m) where:
  - n = total UTXOs in blockchain (potentially millions)
  - m = UTXOs affected in current block (typically < 1000)

#### Transaction Chaining

Transactions within the same block MAY spend outputs created by earlier transactions in that block. Validation logic MUST support this by:
1. Checking if a referenced UTXO exists in `created_utxos` before checking main UTXO set
2. Ensuring double-spend detection works across both sets

**Critical:** Block validation MUST be atomic - either all transactions are applied or none are. Partial application creates an inconsistent state.

---
(FOR FUTURE, NOT NOW)

## 6. Network Protocol

This section defines the peer-to-peer communication protocol. Implementation details may vary, but compatibility MUST be maintained.

### 6.1 Transport Layer

**Recommended:** TCP or WebSocket connections

**Port:** To be agreed upon (suggested: 8333 for mainnet, 18333 for testnet)

### 6.2 Message Format

All messages MUST follow this structure:

```
[message_type: 1 byte]
[payload_length: 4 bytes (u32)]
[payload: variable length]
```

#### Checksum (Optional but Recommended)

```
[message_type: 1 byte]
[payload_length: 4 bytes (u32)]
[checksum: 4 bytes (first 4 bytes of BLAKE3(payload))]
[payload: variable length]
```

### 6.3 Message Types

#### 0x01 - HELLO (Handshake)

Initiates connection between peers.

**Payload:**
```
[protocol_version: 4 bytes (u32)]
[genesis_hash: 32 bytes]
[peer_id: 16 bytes (UUID) or 32 bytes]
[current_height: 4 bytes (u32)]
[timestamp: 16 bytes (u128)]
```

**Response:** HELLO message from the other peer

**Validation:**
- Protocol versions MUST be compatible
- Genesis hash MUST match (ensures same network)
- Timestamp MUST be within acceptable range

#### 0x02 - GET_BLOCKS

Request blocks by height range.

**Payload:**
```
[start_height: 4 bytes (u32)]
[end_height: 4 bytes (u32)]
[max_blocks: 4 bytes (u32)]
```

**Response:** BLOCKS message

**Constraints:**
- end_height >= start_height
- max_blocks should be reasonable (suggested limit: 500)

#### 0x03 - BLOCKS

Response containing requested blocks.

**Payload:**
```
[num_blocks: 4 bytes (u32)]
[block_0_length: 4 bytes (u32)]
[block_0: variable]
[block_1_length: 4 bytes (u32)]
[block_1: variable]
...
```

#### 0x04 - NEW_BLOCK

Broadcast a newly mined block to peers.

**Payload:**
```
[block_length: 4 bytes (u32)]
[block: variable]
```

**Handling:**
- Validate block
- Add to blockchain if valid
- Rebroadcast to other peers (except sender)

#### 0x05 - NEW_TRANSACTION

Broadcast a new transaction to the mempool.

**Payload:**
```
[transaction_length: 4 bytes (u32)]
[transaction: variable]
```

**Handling:**
- Validate transaction
- Add to mempool if valid
- Rebroadcast to other peers (except sender)

#### 0x06 - GET_MEMPOOL

Request current mempool contents.

**Payload:** Empty

**Response:** MEMPOOL message

#### 0x07 - MEMPOOL

Response containing mempool transactions.

**Payload:**
```
[num_transactions: 4 bytes (u32)]
[tx_0_length: 4 bytes (u32)]
[tx_0: variable]
[tx_1_length: 4 bytes (u32)]
[tx_1: variable]
...
```

#### 0x08 - GET_PEERS

Request list of known peers.

**Payload:** Empty

**Response:** PEERS message

#### 0x09 - PEERS

Response containing peer addresses.

**Payload:**
```
[num_peers: 4 bytes (u32)]
for each peer:
    [ip_version: 1 byte (4 for IPv4, 6 for IPv6)]
    [ip_address: 4 or 16 bytes]
    [port: 2 bytes (u16)]
```

#### 0x0A - PING

Keepalive message.

**Payload:**
```
[timestamp: 16 bytes (u128)]
```

**Response:** PONG message with same timestamp

#### 0x0B - PONG

Response to PING.

**Payload:**
```
[timestamp: 16 bytes (u128)]
```

#### 0xFF - ERROR

Error message.

**Payload:**
```
[error_code: 1 byte]
[message_length: 2 bytes (u16)]
[message: UTF-8 string]
```

**Error Codes:**
- 0x01: Invalid message format
- 0x02: Unsupported protocol version
- 0x03: Invalid genesis hash
- 0x04: Invalid block
- 0x05: Invalid transaction
- 0x06: Rate limit exceeded

### 6.4 Connection Management

#### Initial Connection

1. Node A connects to Node B
2. Node A sends HELLO
3. Node B validates and responds with HELLO
4. Connection established
5. Nodes may exchange GET_PEERS, GET_BLOCKS, GET_MEMPOOL as needed

#### Peer Discovery

1. Node requests PEERS from known peers
2. Attempts connection to new peers
3. Maintains list of active peers

#### Connection Limits

- Recommended: 8-20 outbound connections
- Recommended: 125 max inbound connections
- Implement rate limiting to prevent spam

---

## 7. Consensus Mechanism

The consensus mechanism MUST be agreed upon by all participating nodes. This section provides options.

### 7.1 Option A: Proof of Work (PoW)

#### Block Structure Addition

Add `nonce` field to Block structure:

```
Block {
    ...
    nonce: u64,
}
```

#### Mining Process

1. Assemble block with transactions from mempool
2. Set nonce = 0
3. Calculate block hash
4. If hash meets difficulty target, block is valid
5. Otherwise, increment nonce and repeat

#### Difficulty Target

The block hash (as U256) MUST be less than or equal to the target:

```
block_hash <= target
```

**Target Calculation:**
```
target = MAX_U256 / difficulty
```

#### Difficulty Adjustment

Adjust difficulty every N blocks to maintain target block time:

```
new_difficulty = old_difficulty * (target_time / actual_time)
```

**Parameters to agree on:**
- Initial difficulty
- Target block time (e.g., 10 seconds, 60 seconds)
- Adjustment interval (e.g., every 10 blocks)

### 7.2 Option B: Proof of Authority (PoA)

#### Authority List

Maintain a list of authorized public keys that can create blocks.

#### Block Creation

- Only nodes with authorized keys can create blocks
- Round-robin or scheduled block production
- Block signature MUST be from an authorized key

#### Authority Management

- Initial authority list in genesis block
- Governance mechanism for adding/removing authorities (to be defined)

### 7.3 Option C: Simple Sequential (Development/Testing)

For initial testing, use simple sequential block creation:

- Any node can create a block
- No mining required
- Blocks are created on-demand when transactions are available
- Use longest chain rule for conflict resolution

**Note:** This is NOT suitable for production or adversarial environments.

### 7.4 Consensus Parameters

**Must be agreed upon:**
- Consensus algorithm (PoW, PoA, or other)
- Block reward amount (e.g., 50 coins)
- Reward halving schedule (if applicable)
- Maximum block size (number of transactions)
- Target block time
- Difficulty adjustment algorithm (for PoW)

---

## 8. Implementation Checklist

Use this checklist to ensure your implementation is compatible with the network.

### 8.1 Data Structures

- [ ] Transaction with inputs and outputs
- [ ] TxInput with previous_tx_id, output_index, signature, public_key
- [ ] TxOutput with amount and recipient
- [ ] Block with all required fields
- [ ] UTXO set (HashMap or database)

### 8.2 Serialization

- [ ] Transaction serialization (to_bytes)
- [ ] Transaction deserialization (from_bytes)
- [ ] Block serialization (to_bytes)
- [ ] Block deserialization (from_bytes)
- [ ] Little-endian byte order for all integers
- [ ] Deterministic serialization (same input -> same output)

### 8.3 Cryptography

- [ ] BLAKE3 hash function
- [ ] Digital signature algorithm (SECP256k1 or ML-DSA)
- [ ] Key generation
- [ ] Signature creation
- [ ] Signature verification
- [ ] Address derivation from public key

### 8.4 Validation

- [ ] Transaction validation logic
- [ ] Block validation logic
- [ ] Genesis block validation
- [ ] UTXO set management
- [ ] Double-spend prevention
- [ ] Amount overflow checks

### 8.5 Blockchain

- [ ] Blockchain storage (in-memory or persistent)
- [ ] Block addition with validation
- [ ] Chain reorganization (for fork resolution)
- [ ] Genesis block creation and loading

### 8.6 Networking

- [ ] TCP or WebSocket server
- [ ] TCP or WebSocket client
- [ ] Message serialization/deserialization
- [ ] Message handlers for all message types
- [ ] Peer connection management
- [ ] Peer discovery
- [ ] Block broadcasting
- [ ] Transaction broadcasting

### 8.7 Mempool

- [ ] Mempool data structure
- [ ] Add transaction to mempool
- [ ] Remove transaction from mempool
- [ ] Get transactions for block creation
- [ ] Validate transactions before adding

### 8.8 Consensus

- [ ] Consensus algorithm implementation
- [ ] Block creation/mining
- [ ] Difficulty adjustment (if PoW)
- [ ] Fork resolution (longest chain rule)

### 8.9 Testing

- [ ] Unit tests for all core functions
- [ ] Integration tests for block/transaction validation
- [ ] Network protocol tests
- [ ] Interoperability tests with other implementations
- [ ] Genesis block agreement test

---

## 9. Configuration Agreement

Before launching the network, all participants MUST agree on the following parameters:

### 9.1 Network Parameters

```
network_id = "rustchain-v1"
genesis_hash = <to be determined after genesis block creation>
protocol_version = 1
network_port = 8333  // or agreed alternative
```

### 9.2 Genesis Block

All nodes MUST use an identical genesis block. Recommend one team creates it and shares:

- Genesis block serialized bytes
- Genesis block hash
- Initial UTXO set (from genesis coinbase transactions)

### 9.3 Economic Parameters

```
initial_block_reward = 50  // coins per block
reward_halving_interval = 210000  // blocks (or None if no halving)
minimum_transaction_fee = 0  // or agreed minimum
max_transactions_per_block = 1000  // or agreed limit
```

### 9.4 Consensus Parameters

```
consensus_algorithm = "pow"  // or "poa" or "sequential"

// If PoW:
initial_difficulty = 4  // leading zero bytes
target_block_time = 10  // seconds
difficulty_adjustment_interval = 10  // blocks

// If PoA:
initial_authorities = [
    "0x1234...",  // public key hex
    "0x5678...",
    ...
]
```

### 9.5 Timing Parameters

```
max_timestamp_drift = 7200  // seconds (2 hours)
block_timestamp_validation = true
```

---

## 10. Testing and Validation

### 10.1 Pre-Launch Checklist

Before connecting to the network:

1. **Serialize/Deserialize Test:**
   - Create a transaction, serialize it, deserialize it, verify equality
   - Create a block, serialize it, deserialize it, verify equality

2. **Hash Compatibility Test:**
   - Share a known transaction/block
   - Verify all implementations compute the same hash

3. **Signature Compatibility Test:**
   - Share a signed transaction
   - Verify all implementations can verify the signature

4. **Genesis Block Agreement:**
   - All nodes must have identical genesis block hash
   - Verify UTXO set after genesis is identical

5. **Network Message Test:**
   - Send/receive each message type
   - Verify deserialization on both sides

### 10.2 Interoperability Test Cases

Create shared test vectors:

**Test Transaction 1:**
```
Inputs: [coinbase_output]
Outputs: [50 to address_A]
Expected hash: 0x...
```

**Test Block 1:**
```
Index: 1
Prev hash: <genesis_hash>
Transactions: [coinbase, test_tx_1]
Expected hash: 0x...
```

Share these test vectors and verify all implementations produce identical results.

---

## 11. Appendix

### 11.1 Example Genesis Block

To be created collaboratively and shared as:

- JSON representation
- Binary serialization
- Hash value

### 11.2 Reference Implementation

This specification is based on the rustcore implementation located at:
`/home/stephl0xff/links/corsi/rustchain/chain/rustcore`

### 11.3 Changelog

**Version 1.0.0 (2024)**
- Initial specification
- Defined data structures, serialization, validation rules
- Defined network protocol and message types
- Provided consensus options

### 11.4 Contact and Coordination

Recommend setting up:
- Shared Git repository for protocol specification updates
- Communication channel (Discord, Slack, etc.)
- Regular sync meetings during development

### 11.5 Known Issues and TODOs

Items requiring team agreement:
- [ ] Choose signature algorithm (SECP256k1 or ML-DSA or both)
- [ ] Choose consensus mechanism (PoW, PoA, or other)
- [ ] Define exact PoW parameters (if used)
- [ ] Create and share genesis block
- [ ] Agree on network port
- [ ] Set block reward and fee structure
- [ ] Define transaction fee calculation
- [ ] Implement and test complete serialization/deserialization
- [ ] Test interoperability between implementations

---

## 12. Quick Start Guide

### For New Implementers

1. **Read this specification thoroughly**
2. **Implement data structures** (Section 2)
3. **Implement serialization** (Section 3)
4. **Implement cryptography** (Section 4)
5. **Implement validation** (Section 5)
6. **Test with shared test vectors** (Section 10.2)
7. **Implement network protocol** (Section 6)
8. **Implement consensus** (Section 7)
9. **Connect to the network**

### For Testing Compatibility

```
Step 1: Hash Test
- Hash the same data
- Compare results

Step 2: Transaction Test
- Create same transaction
- Serialize it
- Compare bytes

Step 3: Block Test
- Create same block
- Serialize it
- Compare bytes

Step 4: Network Test
- Send HELLO message
- Verify handshake succeeds
```

---

**End of Specification**

This document is a living specification. Updates should be coordinated among all implementing teams.
