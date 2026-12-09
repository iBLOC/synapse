---
title: ADK 2.0 Compatibility
---

# ADK 2.0 Compatibility

This page states exactly which parts of [ADK 2.0][adk2] Synapse supports,
which parts have been retired, and how to reproduce each claim.

[adk2]: https://adk.dev/2.0/

> **Scope note.** ADK 2.0 compatibility in Synapse has three separate
> families. They are in different states, so they are stated separately:
> the **workflow runtime** (Synapse's own implementation of the ADK 2.0
> execution model), the **A2A protocol surface** (interoperability with
> official ADK SDKs), and the **naming/registration surface** (using the
> official names for the official concepts).

## At a glance

| Family | State | Where |
|---|---|---|
| ADK 2.0 workflow runtime | **Supported** | `synapse::adk::workflow` |
| Official event / route / node names | **Supported** | `synapse::adk::workflow::{event, route, node}` |
| A2A v1.0 protocol surface | **Supported** | `synapse::a2a` |
| A2A extension negotiation | **Supported** | `synapse::a2a::extension` |
| Interop with official ADK SDKs | **Verified** — in-repo (real sockets) **and** cross-implementation, **both directions** (re-measured 2026-12-09) | `synapse::a2a`, `examples/a2a_sdk_probe.py`, `examples/adk_remote_probe.py`, `examples/a2a_interop_client.rs` |
| Legacy BSP graph engine (`compose::graph` family) | **Retired** | removed in `dc76107` (the P4a cut, landed 2026-11-27) |
| ADK 1.x multi-agent family (`adk::multiagent`) | **Retired** | removed in `dc76107` (the P4a cut) |

## The workflow runtime

`synapse::adk::workflow` is Synapse's implementation of the ADK 2.0
execution model: agents, tools, plain functions, human gates, dynamic
orchestrators and join barriers are all *nodes* in one graph, and the engine
routes between them explicitly.

```rust
use synapse::adk::workflow::prelude::*;
use serde_json::Value;
use std::sync::Arc;

let mut wf = Workflow::new("my-workflow");
wf.add_node(
    "router",
    Arc::new(RouterNode::new("router", |_ctx, _input| async move {
        Ok((Value::Null, vec!["BUG".to_string()]))
    })),
);
wf.add_node(
    "bug",
    Arc::new(FunctionNode::new("bug", |_ctx, _input| async move {
        Ok(Value::String("BUG".into()))
    })),
);
wf.route("router", vec![(Route::string("BUG"), "bug")]);

let outcome = wf.run(Value::Null).await?;
```

### What the runtime implements

| ADK 2.0 concept | Synapse | Notes |
|---|---|---|
| Graph with explicit edges | `Workflow` + `chain` / `link` / `route` | Edges are explicit; `entry()` declares the entry nodes |
| Node emits route values | `RouterNode` returns `Vec<String>` | The wire value is a string, like the official `[]string` |
| `Default` catch-all route | `Route::default_route()` | The sentinel never matches itself; the scheduler recognises it |
| Per-node `RetryConfig` | `RetryConfig` on `NodeConfig` | Not configured means no retry |
| Per-node `timeout` | `NodeConfig::timeout` | Applies to each attempt |
| `RequestInput` pause / resume | `HumanNode` + `NodeConfig::rerun_on_resume` | `interruptId` pairs the request with its answer |
| Dynamic node (`ctx.run_node`) | `DynamicNode` + `DynamicCtx::run_node` | Finished children are skipped on replay |
| Join / fan-in barrier | `JoinNode` | Merges upstream outputs |
| `isolationScope` | `IsolationMode::Branch` | One state scope per parallel branch |
| Injectable time / UUID providers | `Platform` | Makes events deterministic and replay-safe |
| A graph is an agent | `WorkflowAgent` | Implements the `Agent` trait, so it can be a node inside another workflow |

### The official names on the wire

The event shape uses the official field names, so an official consumer
reads it without a translation layer:

| Official field | Synapse field |
|---|---|
| `id` | `Event::id` |
| `timestamp` | `Event::timestamp` |
| `invocationId` | `Event::invocation_id` |
| `author` | `Event::author` |
| `actions` | `Event::actions` |
| `nodeInfo` | `Event::node_info` |
| `output` | `Event::output` |
| `routes` | `Event::routes` |
| `isolationScope` | `Event::isolation_scope` |
| `requestedInput` | `Event::requested_input` |

`NodeInfo` carries exactly the official three (`path`, `messageAsOutput`,
`outputFor`), and `RequestInput` exactly the official four (`interruptId`,
`message`, `responseSchema`, `payload`). The old names (`node_info`,
`requested_input`, `isolation_scope`) do not come back.

> **Where the authority lives.** The official vocabulary snapshot is
> maintained in the parent repository as a script artifact
> (`fixtures/adk2/adk2_official_vocab.json`, taken from `google/adk-go`
> main), and the parent repository's gate
> `scripts/check-adk2-official-names.mjs` judges the Rust source against it.
> The Rust-side half of that same check lives in
> `src/adk/workflow/official_tests.rs`.

### Deliberate differences

Stated honestly, because "compatible" does not mean "identical":

- **Collaboration modes** (`chat` / `task` / `single_turn`) are not
  copied. The official `task` mode is disabled in ADK 2.0 graph workflows
  anyway, and Synapse's lobe model is stronger for our use case.
- **The `platform` provider carrier is explicit**, not context-carried:
  the official mechanism passes the provider through `ctx`, Rust has no
  `ctx` here, so the same behaviour is reached through an explicit
  `Platform` value.
- **`Route` is an enum here**, an interface in Go. The member names are
  verbatim official (`StringRoute` / `IntRoute` / `BoolRoute` /
  `MultiRoute` / `Default`), and the observable behaviour matches.
- **A resume continues the same run** rather than starting a new one that
  rebuilds its state from session history. This cut only makes the
  `interruptId` a real key: a mismatched id is an error, not a silent
  continuation.

## The A2A protocol surface

Synapse speaks A2A v1.0 through the official Rust SDK
(`a2a-lf` / `a2a-server-lf` / `a2a-client-lf`), not a hand-rolled
JSON-RPC stack. The server side is `synapse::a2a::server`, the client side
is `synapse::a2a::client`.

### Extension negotiation

The A2A v1.0 specification names the request header `A2A-Extensions`;
earlier drafts — and Google's ADK — used `X-A2A-Extensions`. Synapse
**accepts both** and answers both, because the difference is a naming
artifact and a server that only knows one spelling rejects half the
clients.

Negotiation is reported, not assumed: the response metadata carries the
extensions that were activated (`activatedExtensions`) and the ones that
could not be honoured (`unsupportedExtensions`).

### Terminal states

Task completion follows the official rule: a task reaches a terminal state
only through a `Task` or a `StatusUpdate` carrying one. An `ArtifactUpdate`
is *content* — the answer usually arrives that way — and the task is still
open afterwards. The server therefore sends a terminal status after the
artifacts, so that an official client (which reads a non-terminal stream
as a truncated one) sees the interaction finish.

## Interop with the official ADK SDKs

Both directions are exercised by runnable probes under `examples/`:

| Direction | Probe | Needs |
|---|---|---|
| Official `a2a-sdk` client → Synapse server | `examples/a2a_sdk_probe.py` | `pip install "google-adk[a2a]"` |
| Official ADK `RemoteA2aAgent` → Synapse server | `examples/adk_remote_probe.py` | `pip install "google-adk[a2a]"`, no model key |
| Synapse client → official ADK server | `examples/a2a_interop_client.rs` | an ADK server on the other end |
| Official ADK server → Synapse client | `examples/adk_interop_agent/` | `pip install "google-adk[a2a]"` |

```bash
# terminal 1 -- Synapse as the A2A server
cargo run --example a2a_interop_server -- 9099

# terminal 2 -- ADK's own client against it
pip install "google-adk[a2a]"
python examples/adk_remote_probe.py
```

> **How the interop claim is evidenced.** The Rust side is covered by
> offline tests in `tests/a2a_task_lifecycle.rs` (task lifecycle over a
> real socket), `tests/a2a_extension_negotiation.rs` (extension headers
> over the wire), `tests/a2a_client_reply.rs` (where the answer comes
> from), and `tests/adk2_compat_surface.rs` (the ADK 2.0 workflow runtime
> reachable over the A2A wire). The Python probes are the cross-
> implementation leg: they talk to the server with Google's own client,
> so the reading comes from a different implementation than the one under
> test. They need `google-adk` installed and are therefore not part of
> the offline CI gate.
>
> **Status of the Python leg — measured 2026-12-09.** Both probes were
> re-run against a live `a2a_interop_server`, with `google-adk` 2.16.0
> and `a2a-sdk` 1.4.1. Google's own client resolved the v1.0 card, took
> the default client path, and read the persisted task back as
> `COMPLETED` with the answer `SYNAPSE_REPLIED_OK`; the negative
> control (the `A2A-Version` header removed) was rejected with
> `VersionNotSupportedError`. ADK's `RemoteA2aAgent` read
> `LIVE_ROUND_OK True` with no error — while its in-process pre-fix peer
> still produced `A2A response stream ended before task t-pre-fix reached
> a terminal state.` ⇒ ⇒ the terminal event is the only variable. The
> other direction (Synapse as the client, an official ADK server as the
> peer) was measured too: `PEER_REPLY ADK_OFFLINE_OK INTEROP PROBE` and
> `STREAM_REPLY ADK_OFFLINE_OK INTEROP PROBE`, key-free.
> They still need `google-adk` installed, so that leg stays **outside**
> the offline CI gate — a hand-run reading, not a pipeline one.

## The retired families

Two older families were removed, because they had zero consumers across
the workspace and keeping them meant two ways to answer the same
question:

| Retired family | Replaced by |
|---|---|
| `compose::graph` (the BSP graph engine), `compose::tool_node`, `compose::chain`, `compose::node`, `compose::state`, `compose::checkpoint` | `synapse::adk::workflow` |
| `adk::multiagent` (`AgentTool`, `RouterSupervisor`, `HandoffSupervisor`, `HybridSupervisor`) and `GraphReActAgent` | `synapse::adk::workflow` (`AgentNode`, `WorkflowAgent`) |

`compose` still exists — it kept the **streaming kernel** (`Context`,
`StreamReader`, `StreamWriter`), which the provider, tool, transport and
LLM layers all use. Only the graph engine left.

`Workflow` now has exactly one meaning in the crate. The old BSP engine
exported a type with the same name and a different one, and that ambiguity
is gone.

## Reproducing the claims

```bash
# the ADK 2.0 compatibility surface (offline)
cargo test --offline --test adk2_compat_surface

# the workflow runtime's own suite
cargo test --offline --lib adk::workflow

# the A2A surface
cargo test --offline --test a2a_task_lifecycle
cargo test --offline --test a2a_extension_negotiation
cargo test --offline --test a2a_client_reply

# the runnable example (no key, no network)
cargo run --example adk2_workflow
```

## What is not supported yet

Stated so that "ADK 2.0 compatible" is not read as more than it is:

- **Rewriting the endpoint's own flow layer onto this runtime** is a
  separate effort in a different repository. Synapse provides the
  runtime; the endpoint still has its own flow layer.
- **Passing ADK 2.0 event streams across framework boundaries.** The
  official event shape is implemented, but across frameworks only the
  final artefact is exchanged — an event stream needs a dialect layer
  that does not exist yet.
- **Collaboration modes** (`chat` / `task` / `single_turn`), as above.
- **Running an external ADK agent as a lobe.** The protocol surface for
  it exists and both directions are now measured (2026-12-09: an official
  ADK server answered `ADK_OFFLINE_OK` to Synapse's own client), but
  there is no lobe registration entry point for it yet.
