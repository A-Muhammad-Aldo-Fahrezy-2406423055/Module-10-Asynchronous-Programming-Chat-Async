# Experiment 2.1: Original code, and how it run

## How to run:

First, start the server in one terminal:
```bash
cargo run --bin server
```

Then, open separate terminals and run a client in each:
```bash
cargo run --bin client
```

---

## Screenshot - Server:

![Experiment 2.1 - Server](assets/images/Experiment%202.1%3A%20Original%20code%20server.png)

**Screenshot - Client 1:**

![Experiment 2.1 - Client 1](assets/images/Experiment%202.1%3A%20Original%20code%20client-1.png)

**Screenshot - Client 2:**

![Experiment 2.1 - Client 2](assets/images/Experiment%202.1%3A%20Original%20code%20client-2.png)

---

## What happens:

The server starts and listens on port `2000`. As seen in the server screenshot, when clients connect, the server prints `New connection from 127.0.0.1:52041` and `New connection from 127.0.0.1:52043`, confirming each connection with its IP and port.

When a message is typed in one client and sent, the server receives it and **broadcasts** it to all connected clients through a `tokio::sync::broadcast` channel. As seen in the screenshots:
- Client 1 typed `"Halo, ini terminal 1"` and received back `"127.0.0.1:52043: Halo terminal 1, ini terminal 2"` from Client 2.
- Client 2 typed `"Halo terminal 1, ini terminal 2"` and received back `"127.0.0.1:52041: Halo, ini terminal 1"` from Client 1.

The communication is fully asynchronous: the server handles each client connection in a separate `tokio::spawn` task, so multiple clients can send and receive messages concurrently without blocking each other. Each client sees messages sent by all other clients, demonstrating the broadcast nature of the channel.

# Experiment 2.2: Modifying port

## What was changed:

Two files needed to be modified to change the port from `2000` to `8080`:

- **`src/bin/server.rs`**: Changed `TcpListener::bind("127.0.0.1:2000")` to `TcpListener::bind("127.0.0.1:8080")`
- **`src/bin/client.rs`**: Changed `Uri::from_static("ws://127.0.0.1:2000")` to `Uri::from_static("ws://127.0.0.1:8080")`

Both sides use the **WebSocket protocol** (`ws://`), as defined in the client via `ClientBuilder::from_uri` and on the server via `ServerBuilder`. The protocol is the same on both sides meaning that only the port number in the URI and bind address needed to be updated. If only one side is changed, the client will fail to connect with a `ConnectionRefused` error, as shown in the screenshots below.

---

## Screenshot - Server on port 8080:

![Experiment 2.2 - Server](assets/images/Experiment%202.2%3A%20Modifying%20port%20server.png)

## Screenshot - Client when only server port is changed (connection refused):

![Experiment 2.2 - Client error](assets/images/Experiment%202.2%3A%20Modifying%20port%20on%20server%20only%20client-1.png)

## Screenshot - Server when only server port is changed:

![Experiment 2.2 - Server only change](assets/images/Experiment%202.2%3A%20Modifying%20port%20on%20server%20only.png)

## Screenshot - Client 1 after both sides updated:

![Experiment 2.2 - Client 1](assets/images/Experiment%202.2%3A%20Modifying%20port%20client-1.png)

## Screenshot - Client 2 after both sides updated:

![Experiment 2.2 - Client 2](assets/images/Experiment%202.2%3A%20Modifying%20port%20client-2.png)

## Screenshot - Server after both sides updated:

![Experiment 2.2 - Client 2](assets/images/Experiment%202.2%3A%20Modifying%20port%20server.png)

---

## Explanation:

Since WebSocket is a connection-based protocol, **both the server and client must use the same port**. The server defines the port in `TcpListener::bind(...)`, while the client defines it in the WebSocket URI passed to `ClientBuilder::from_uri(...)`. Changing only the server side causes a `ConnectionRefused` error on the client because the client is still trying to connect to the old port `2000`. Once both are updated to `8080`, the chat works properly again.

# Experiment 2.3: Small changes, add IP and Port

## What was changed:

Two modifications were made to `src/bin/server.rs`:

1. A **welcome message** is sent to each client immediately upon connection:
```rust
ws_stream
    .send(Message::text("Welcome to chat. Type a message!"))
    .await?;
```

2. The broadcast message now includes the **sender's IP and Port**, so every other client knows who sent the message. This is already handled by the `(SocketAddr, String)` tuple in the broadcast channel from Experiment 2.2, which formats the message as `"{sender_addr}: {text}"` before sending to other clients.

---

## Screenshot - Server:

![Experiment 2.3 - Server](assets/images/Experiment%202.3%3A%20Small%20changes%2C%20add%20IP%20and%20Port%20(server).png)

## Screenshot - Client 1:

![Experiment 2.3 - Client 1](assets/images/Experiment%202.3%3A%20Small%20changes%2C%20add%20IP%20and%20Port%20(client%201).png)

## Screenshot - Client 2:

![Experiment 2.3 - Client 2](assets/images/Experiment%202.3%3A%20Small%20changes%2C%20add%20IP%20and%20Port%20(client%202).png)

---

## Explanation:

The welcome message `"Welcome to chat. Type a message!"` is sent directly from the server to a newly connected client before entering the broadcast loop. This makes the chat more informative — the client immediately knows it has successfully connected and is ready to send messages.

The sender's IP and port (e.g., `127.0.0.1:52609`) is included in every broadcast message received by other clients, as seen in the screenshots. This is important because without a username system, the IP and port is the only way to identify who sent a message. The server logs also show `From client 127.0.0.1:52609: hellaw` and `From client 127.0.0.1:52610: hiii!`, confirming that both the server and clients correctly track and display the sender's identity.

## Why the changes were made in `handle_connection` on the server side:

The welcome message was placed at the very start of `handle_connection`, right before the `loop`, because that is the earliest point where we have access to the client's `ws_stream` to send a message to. It fires exactly once per connection, which is the correct behavior for a welcome message.

The sender IP and port information was added on the server side rather than the client side because the server is the central authority that knows the `SocketAddr` of every connected client. Clients do not know each other's addresses — they only communicate through the server. By embedding the sender's address into the broadcast message at the server level inside `handle_connection`, we ensure that all recipients consistently receive properly labeled messages regardless of which client sent them. Doing this on the client side would be unreliable since a client could only know its own address, not others'.