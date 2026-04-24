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