# Runtime

A minimal experimental async runtime written in Rust, designed to
explore the internal mechanics of asynchronous execution without relying
on external frameworks like Tokio.

This project focuses on understanding how async systems work under the
hood, including future polling, custom wakers, executor loops, and
event-driven scheduling.

The goal is educational clarity and architectural exploration rather
than production readiness.

------------------------------------------------------------------------

## Overview

Rust async code relies on a runtime to drive futures to completion.
While mature runtimes abstract away the complexity, this project
implements core runtime components manually to demonstrate:

-   How futures are polled
-   How execution is scheduled
-   How tasks suspend and resume
-   How wakers notify the executor
-   How event loops integrate with async execution

The runtime intentionally remains small and explicit to make the
execution model easier to understand.

------------------------------------------------------------------------

## Architecture

The runtime follows a simplified Executor + Reactor design.

               Future
                 │
                 ▼
          +---------------+
          |   Executor    |
          | (poll driver) |
          +-------+-------+
                  │
                  ▼
          +---------------+
          |    Reactor    |
          |  Event Loop   |
          +-------+-------+
                  │
                  ▼
               OS Events

### Executor

The executor is responsible for driving asynchronous computation
forward.

Core responsibilities:

-   Poll futures until completion
-   Manage execution loop
-   Handle wake notifications
-   Re-schedule work when required

The executor continuously polls futures and reacts based on their state.

------------------------------------------------------------------------

### Reactor (Event Loop)

The reactor handles waiting for external events.

Responsibilities:

-   Block efficiently while waiting
-   Detect readiness signals
-   Trigger wakeups when work becomes available

This separation allows execution and waiting to remain independent.

------------------------------------------------------------------------

### Custom Waker

A manual waker implementation demonstrates how async tasks signal
readiness.

Key concepts:

-   Futures return `Poll::Pending` when unable to progress
-   Wakers notify the executor when progress can resume
-   Executor schedules the future again for polling

This is a core mechanism behind Rust's async model.

------------------------------------------------------------------------

## Execution Model

The runtime uses cooperative scheduling:

1.  A future is submitted to the executor.
2.  The executor polls the future.
3.  If the future returns:

### `Poll::Pending`

-   The future yields control.
-   A waker is registered.

### `Poll::Ready`

-   Execution completes.

4.  When an external event occurs, the waker re-schedules execution.

Conceptually:

    loop {
        poll_future()

        if pending:
            wait_for_event()

        if woken:
            poll_again()
    }

------------------------------------------------------------------------

## Project Structure

    runtime/
    │
    ├── src/
    │   ├── main.rs
    │   ├── executor.rs
    │   ├── reactor.rs
    │   ├── waker.rs
    │
    ├── Cargo.toml
    └── Makefile

------------------------------------------------------------------------

## Concepts Demonstrated

-   Rust async internals
-   Future polling lifecycle
-   Custom executor implementation
-   Waker mechanics
-   Event-driven runtime architecture
-   Cooperative multitasking

------------------------------------------------------------------------

## Design Philosophy

This runtime prioritizes:

-   Explicit behavior over abstraction
-   Simplicity over completeness
-   Learning over performance

The implementation intentionally avoids complex features to keep the
execution model transparent.

------------------------------------------------------------------------

## Limitations

This project is experimental and not intended for production use.

Current limitations include:

-   Single-threaded execution
-   Minimal scheduling strategy
-   Limited IO abstractions
-   No advanced task management

------------------------------------------------------------------------

## Learning Value

Understanding this runtime provides insight into:

-   How `.await` works internally
-   How async suspension/resumption occurs
-   Executor design patterns
-   Reactor-based architectures
-   Event-driven systems programming

------------------------------------------------------------------------

## License

Add your preferred license (MIT recommended).
