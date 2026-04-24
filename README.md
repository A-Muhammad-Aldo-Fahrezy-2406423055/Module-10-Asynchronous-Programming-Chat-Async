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

![Experiment 2.2 - Server](assets/images/Experiment%202.1%3A%20Modifying%20port%20server.png)

## Screenshot - Client when only server port is changed (connection refused):

![Experiment 2.2 - Client error](assets/images/Experiment%202.1%3A%20Modifying%20port%20on%20server%20only%20client-1.png)

## Screenshot - Server when only server port is changed:

![Experiment 2.2 - Server only change](assets/images/Experiment%202.1%3A%20Modifying%20port%20on%20server%20only.png)

## Screenshot - Client 1 after both sides updated:

![Experiment 2.2 - Client 1](assets/images/Experiment%202.1%3A%20Modifying%20port%20client-1.png)

## Screenshot - Client 2 after both sides updated:

![Experiment 2.2 - Client 2](assets/images/Experiment%202.1%3A%20Modifying%20port%20client-2.png)

## Screenshot - Server after both sides updated:

![Experiment 2.2 - Client 2](assets/images/Experiment%202.1%3A%20Modifying%20port%20server.png)

---

## Explanation:

Since WebSocket is a connection-based protocol, **both the server and client must use the same port**. The server defines the port in `TcpListener::bind(...)`, while the client defines it in the WebSocket URI passed to `ClientBuilder::from_uri(...)`. Changing only the server side causes a `ConnectionRefused` error on the client because the client is still trying to connect to the old port `2000`. Once both are updated to `8080`, the chat works properly again.