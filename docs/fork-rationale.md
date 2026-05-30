# Voltage Tonic LND Fork Rationale

This repository is a BlockSpaces fork of `voltage-tonic-lnd`, the Rust `tonic` gRPC client used to talk to LND. We forked it because ARCC needs LND capabilities and connection behavior that were not available, or not usable for our deployment shape, in the upstream crate at the time.

The fork is not intended to become a broad custom Lightning SDK. Its job is to support the ARCC watch-only / remote signer architecture with a small number of explicit changes.

## Why We Forked

ARCC is moving toward a deployment model where a financial institution can run or control its own Bitcoin/Lightning infrastructure while ARCC connects to it through constrained credentials. In that model, ARCC needs to support:

- watch-only LND wallet initialization and unlock flows;
- wallet unlocker RPC access from Rust;
- custom LND TLS behavior for self-signed LND certificates;
- reliable gRPC transport behavior against LND over HTTP/2;
- a dependency that can be patched quickly while ARCC proxy/watch-only work is still evolving.

The upstream crate had the core LND/Taproot Assets clients, but it did not expose the wallet unlocker service in the way ARCC needed, and the default `tonic`/`rustls` TLS path was painful for LND nodes that use self-signed certificates.

## Fork-Specific Changes

### WalletUnlocker RPC Support

The fork adds `walletunlockerrpc` support so ARCC can call LND wallet initialization and unlock endpoints from Rust.

Key pieces:

- `vendor/walletunlocker.proto` is included with the vendored proto files.
- `build.rs` compiles `walletunlocker.proto`.
- `Cargo.toml` adds the `walletunlockerrpc` feature and includes it in the `lightning` feature set.
- `src/client.rs` exposes `WalletUnlockerClient` and helper accessors.
- `src/error.rs` converts `tonic::Status` into the crate error type.
- `examples/unlock.rs` exists as a usage/reference example.

This matters for watch-only wallet setup because the wallet unlocker API is where LND exposes `InitWallet`, `UnlockWallet`, seed generation, channel backup restore, and watch-only account material.

### Watch-Only Serialization Support

The build script adds serde derives to wallet unlocker and watch-only related generated types. That makes it easier for ARCC tooling to pass around watch-only initialization payloads, account metadata, and channel backup structures without hand-written conversion glue.

The relevant generated types include:

- `InitWalletRequest`
- `UnlockWalletRequest`
- `WatchOnly`
- `WatchOnlyAccount`
- channel backup types such as `ChanBackupSnapshot`, `MultiChanBackup`, and `ChannelBackups`

### Custom LND TLS Connector

The fork adds a custom TLS connector in `src/client.rs` to work around LND certificate behavior.

LND often uses self-signed certificates. With newer `rustls`, LND-style certificates can fail validation in ways that are not solved cleanly by just passing a CA certificate into `tonic`. The fork currently uses a custom `ServerCertVerifier` and connector path so the crate can still establish gRPC connections to known LND nodes.

Important caveat: this is intentionally scoped to controlled ARCC/LND connections. It should not be treated as a generic safe TLS policy for arbitrary internet endpoints.

### HTTP/2 gRPC Transport Tuning

There are local changes in `src/client.rs` that tune the HTTP/2 transport:

- ALPN is set to `h2` for gRPC.
- HTTP/2 keepalive is enabled.
- adaptive HTTP/2 windows are enabled.
- initial connection and stream window sizes are increased.

These changes are intended to avoid gRPC transport issues such as frame/window sizing errors when connecting through the custom TLS connector.

## How ARCC Uses This Fork

The fork is part of the ARCC proxy/watch-only path.

At a high level:

1. A lender or institution runs/controls LND infrastructure.
2. ARCC connects using constrained macaroon/cert material stored on the organization record.
3. ARCC uses the LND RPC clients for wallet, Lightning, and contract-related flows.
4. Watch-only and remote signer work depends on being able to initialize/connect to LND in a way the upstream crate did not fully cover.

This fork is therefore infrastructure glue for the larger ARCC deployment model, not a product feature by itself.

## Security Notes

The custom TLS verifier is the sharpest edge in this fork. It accepts the LND server certificate during connection setup to make LND self-signed certificate flows work. That is acceptable only when all of the following are true:

- the endpoint is configured by BlockSpaces or the institution;
- the endpoint is not user-supplied arbitrary internet input;
- the macaroon permissions are scoped to the minimum required operations;
- secrets are stored outside the repo and rotated when exposed;
- production deployments have network-level controls around the LND endpoint.

Future hardening should prefer certificate pinning or explicit CA handling over broadly accepting certificates.

## Testing Checklist

Before updating ARCC to a new revision of this fork, test:

- `cargo test`
- `cargo build --all-features`
- connect to a local or sandbox LND node with macaroon and TLS material;
- call `GetInfo` through the normal Lightning client;
- call wallet unlocker methods in a controlled local/sandbox setup;
- initialize or inspect a watch-only wallet flow if the change touches wallet unlocker types;
- run the ARCC proxy/watch-only integration path that depends on this crate.

For transport changes, also test through the same network path ARCC will use in demo/prod, because TLS and HTTP/2 issues often only show up with the real endpoint shape.

## Future Cleanup

Once the ARCC proxy/watch-only path stabilizes, decide whether to:

- upstream the wallet unlocker feature work;
- replace the permissive custom TLS verifier with certificate pinning;
- split LND connection policy out of this crate and into ARCC-specific connection code;
- document a compatibility matrix for LND version, Taproot Assets version, and ARCC version;
- add focused examples for watch-only init and remote signer usage.

Until then, preserve this fork as the known-working LND client dependency for ARCC watch-only/proxy development.
