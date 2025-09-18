
# ⚡ Solana Favorites Program

This repository demonstrates a **Solana smart contract** built with **Anchor** that allows users to store and manage their **favorite number, color, and hobbies** on-chain. It’s a simple yet practical example of how to work with **Accounts, PDAs, and Anchor programs**.

---

## 📌 Features

* Store user preferences: number, color, and hobbies
* Uses **Anchor framework** for Solana program development
* Supports **PDA (Program Derived Address)** for user-specific storage
* On-chain validation and storage with **account size management**
* Modular, readable, and production-ready code structure

---

## ⚙️ Installation

1. **Clone repository**

```bash
git clone https://github.com/vipunsanjana/Solana-Favorites-Program-Rust.git
cd Solana-Favorites-Program-Rust
```

2. **Install dependencies**

Make sure you have **Rust**, **Solana CLI**, and **Anchor** installed:

```bash
# Install Rust
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# Install Solana CLI
sh -c "$(curl -sSfL https://release.solana.com/stable/install)"

# Install Anchor
cargo install --git https://github.com/coral-xyz/anchor avm --locked
```

3. **Build the program**

```bash
anchor build
```

---

## 🚀 Usage

### Deploy to Localnet

```bash
anchor deploy
```

### Set Favorites

Use the Anchor test CLI or integration tests to call the `set_favorites` instruction:

```bash
anchor test
```

Or via a client script (JavaScript/TypeScript) interacting with your program using **@project-serum/anchor**.

---

### Example: TypeScript Client

```typescript
import * as anchor from "@project-serum/anchor";

const program = anchor.workspace.Favorites;
const user = anchor.web3.Keypair.generate();

await program.methods.setFavorites(42, "Blue", ["Reading", "Gaming"])
  .accounts({
    user: user.publicKey,
    favorites: favoritesPDA,
    systemProgram: anchor.web3.SystemProgram.programId,
  })
  .rpc();
```

---

## 🛠️ Tech Stack

* Rust + Anchor ⚡
* Solana Blockchain ⛓️
* TypeScript / JavaScript client integration
* PDAs for user-specific account storage

---

## 👨‍💻 Author

**Vipun Sanjana**
*Software Engineer | AI & ML | Fullstack DevOps*

---
