# 🦀 Rusty Shortener

A blazing fast, in-memory URL shortener API built with **Rust**, **Axum**, and **Tokio**. 

This project demonstrates the use of asynchronous programming in Rust and safe shared-state management without an external database.

## 🚀 Features

- **Shorten URLs**: Converts long URLs into 6-character alphanumeric codes.
- **Instant Redirects**: Low-latency redirection to the original URL.
- **In-Memory Storage**: Uses `Arc<RwLock<HashMap>>` for thread-safe, high-performance data access.
- **Modern Stack**: Built on Axum 0.7.

## 🛠️ Tech Stack

- **Language**: Rust
- **Framework**: [Axum](https://github.com/tokio-rs/axum) (Web Framework)
- **Runtime**: [Tokio](https://tokio.rs/) (Async Runtime)
- **Serialization**: Serde & Serde JSON
- **Utilities**: Rand (for ID generation)

## 📦 Getting Started

### Prerequisites

- Ensure you have [Rust and Cargo](https://rustup.rs/) installed.

### Installation

1. Clone the repository:
   ```bash
   git clone [https://github.com/USERNAME/rusty-shortener.git](https://github.com/USERNAME/rusty-shortener.git)
   cd rusty-shortener

    Run the server:
    Bash

    cargo run

The server will start at http://localhost:3000.
📖 API Usage
1. Shorten a URL

Endpoint: POST /

Request:
Bash

curl -X POST http://localhost:3000/ \
   -H "Content-Type: application/json" \
   -d '{"url": "[https://www.youtube.com/watch?v=dQw4w9WgXcQ](https://www.youtube.com/watch?v=dQw4w9WgXcQ)"}'

Response:
JSON

{
  "short_url": "http://localhost:3000/aX9z1b"
}

2. Redirect to Original URL

Endpoint: GET /{id}

Open the generated short URL in your browser, or use curl:
Bash

# This will show the redirect headers
curl -I http://localhost:3000/aX9z1b

🧠 How It Works (Concurrency)

Since this project runs without an external database (like SQL or Redis), it stores state in RAM. To ensure safety across multiple async threads, the state is defined as:
Rust

    type Db = Arc<RwLock<HashMap<String, String>>>;

HashMap: Stores the Key-Value pairs.

RwLock: Allows multiple readers at the same time but only one writer, optimizing for a high-read environment (like a URL shortener).

Arc: Allows the database instance to be safely shared across multiple threads/requests.

📝 Note

Because the data is stored in-memory, all shortened URLs will be reset if the server is restarted.